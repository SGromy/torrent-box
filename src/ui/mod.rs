mod add;
mod peer_details;
mod playback;
mod remote_panel;
pub use remote_panel::RemoteView;
mod theme;
mod torrents;

use eframe::egui::{self, Color32, RichText};
use std::path::{Path, PathBuf};
use theme::*;
use torrent_box::{
    dlna::Renderer,
    library,
    torrent::{self, TorrentRow},
};
use torrents::StatusShort;

pub use theme::install;

/// Below this content width the inspector becomes a sheet.
const WIDE: f32 = 1100.0;
const FILTER_ID: &str = "filter";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Filter {
    #[default]
    Downloads,
    Sharing,
    Videos,
}

/// Inspector tabs.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Details,
    Files,
    Advanced,
}

#[derive(Default)]
pub struct Workspace {
    remote_panel: remote_panel::RemotePanel,
    filter: Filter,
    selected: Option<usize>,
    file: Option<usize>,
    show_add: bool,
    confirm_remove: Option<usize>,
    /// Opens the removal sheet directly on its irreversible step.
    confirm_erase: bool,
    magnet: String,
    magnet_error: Option<String>,
    show_key: bool,
    /// Right panel when wide, sheet otherwise; set from the width on the first frame.
    inspector_open: bool,
    tab: Tab,
    filter_text: String,
    /// Selected folder video (`library::Entry::id`); feeds the TV block in step 4.
    selected_video: Option<usize>,
    /// Set by the keyboard: the selected line scrolls into view on the next frame.
    scroll_to_selected: bool,
    /// The launch view is decided once, on the first non-empty snapshot.
    view_chosen: bool,
    last_wide: Option<bool>,
    /// Button that opened the current sheet; it gets the focus back when the sheet closes.
    opener: Option<egui::Id>,
    /// Width of the toolbar button group on the previous frame (right-aligned, Tab order left to right).
    toolbar_width: f32,
}

#[derive(Clone)]
pub struct CastingView<'a> {
    pub title: &'a str,
    pub renderer: &'a str,
    /// `None` until the reader reports its state.
    pub paused: Option<bool>,
    pub torrent_id: usize,
}

pub struct View<'a> {
    pub rows: &'a [TorrentRow],
    pub local_videos: &'a [torrent_box::library::Entry],
    pub library_message: &'a str,
    pub devices: &'a [Renderer],
    pub devices_message: &'a str,
    pub devices_error: bool,
    pub selected_device: Option<&'a str>,
    pub casting: Option<CastingView<'a>>,
    pub busy: bool,
    pub adding: bool,
    pub picking: bool,
    pub scanning: bool,
    pub ready: bool,
    pub message: &'a str,
    pub error: bool,
    /// The TorrentBox folder: default destination and folder videos.
    pub downloads: &'a Path,
    /// Where new torrents are saved.
    pub destination: &'a Path,
    /// Original `.torrent` files, erased with their torrent.
    pub sources: &'a torrent_box::sources::Sources,
    /// Where other peers connect; `None` while the session opens.
    pub listen_port: Option<u16>,
    pub upnp: bool,
    pub preview: bool,
    pub remote: Option<RemoteView<'a>>,
}

pub enum Action {
    Quit,
    StartRemote(std::net::Ipv4Addr, bool),
    StopRemote,
    PickTorrent,
    PickDestination,
    ResetDestination,
    SetUpnp(bool),
    AddMagnet(String),
    OpenFolder(PathBuf),
    Scan,
    ChooseDevice(String),
    Toggle(usize, bool),
    /// Removes from the list; `true` also erases the files and the original `.torrent`.
    Forget(usize, bool),
    Play(usize, usize),
    PausePlayback,
    ResumePlayback,
    StopPlayback,
    /// "Réessayer" of the session error state; wired in `main.rs` in step 6.
    RetrySession,
}

impl Filter {
    fn matches(self, row: &TorrentRow) -> bool {
        match self {
            Self::Downloads => !row.finished,
            Self::Sharing => row.finished,
            Self::Videos => false,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Downloads => "Téléchargements",
            Self::Sharing => "Partage",
            Self::Videos => "Vidéos du dossier",
        }
    }
}

impl Workspace {
    pub fn show_downloads(&mut self) {
        self.filter = Filter::Downloads;
        self.view_chosen = true;
        self.show_add = false;
    }

    pub fn showing_videos(&self) -> bool {
        self.filter == Filter::Videos
    }

    fn reconcile_selection(&mut self, rows: &[TorrentRow]) {
        if !rows
            .iter()
            .any(|row| Some(row.id) == self.selected && self.filter.matches(row))
        {
            self.select(
                rows.iter()
                    .find(|row| self.filter.matches(row))
                    .map(|row| row.id),
            );
        }
        let files = rows
            .iter()
            .find(|row| Some(row.id) == self.selected)
            .map(|row| row.files.as_slice())
            .unwrap_or_default();
        if !files.iter().any(|file| Some(file.index) == self.file) {
            self.file = files.first().map(|file| file.index);
        }
    }

    fn select(&mut self, id: Option<usize>) {
        if self.selected != id {
            self.selected = id;
            self.file = None;
            self.show_key = false;
        }
    }

    fn navigate(&mut self, filter: Filter, rows: &[TorrentRow]) {
        self.filter = filter;
        self.view_chosen = true;
        self.reconcile_selection(rows);
    }

    /// Partage when the first non-empty snapshot holds a finished torrent.
    fn choose_default_view(&mut self, rows: &[TorrentRow]) {
        if self.view_chosen || rows.is_empty() {
            return;
        }
        self.view_chosen = true;
        if rows.iter().any(|row| row.finished) {
            self.filter = Filter::Sharing;
        }
    }

    /// Current view and text filter; the sidebar counts stay unfiltered.
    fn visible(&self, row: &TorrentRow) -> bool {
        self.filter.matches(row)
            && (self.filter_text.is_empty()
                || row
                    .name
                    .to_lowercase()
                    .contains(&self.filter_text.to_lowercase()))
    }

    fn selected_row<'a>(&self, view: &View<'a>) -> Option<&'a TorrentRow> {
        view.rows.iter().find(|row| Some(row.id) == self.selected)
    }

    /// The selected file (or folder video) when nothing blocks playing it.
    fn play_target(&self, view: &View<'_>) -> Option<(usize, usize)> {
        if self.filter == Filter::Videos {
            let entry = view
                .local_videos
                .iter()
                .find(|entry| Some(entry.id) == self.selected_video)?;
            return playback::play_block(view)
                .is_none()
                .then_some((library::LOCAL_TORRENT_ID, entry.id));
        }
        let row = self.selected_row(view)?;
        let file = row
            .files
            .iter()
            .find(|file| Some(file.index) == self.file)?;
        playback::play_block(view)
            .is_none()
            .then_some((row.id, file.index))
    }

    pub fn show(&mut self, ctx: &egui::Context, view: View<'_>) -> Vec<Action> {
        self.choose_default_view(view.rows);
        self.reconcile_selection(view.rows);
        let mut actions = Vec::new();
        let wide = ctx.content_rect().width() >= WIDE;
        if self.last_wide != Some(wide) {
            // The panel is open by default; the sheet never opens on its own.
            self.inspector_open = wide;
            self.last_wide = Some(wide);
        }
        let had_sheet = self.sheet_open(wide);
        self.paste_magnet(ctx, &view, wide);
        self.shortcuts(ctx, &view, wide, &mut actions);
        self.toolbar(ctx, &view, wide, &mut actions);
        self.status_bar(ctx, &view);
        self.navigation(ctx, &view);
        if wide && self.inspector_open {
            let panel = egui::SidePanel::right("inspector")
                .exact_width(320.0)
                .resizable(false)
                .frame(egui::Frame::new().fill(SURFACE).inner_margin(16))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("inspector_scroll")
                        .show(ui, |ui| self.inspector(ui, &view, &mut actions));
                });
            let rect = panel.response.rect.translate(egui::vec2(0.5, 0.0));
            hairline(ctx, rect.left_top(), rect.left_bottom());
        }
        self.central(ctx, &view, &mut actions);
        if !wide && self.inspector_open {
            let width = 520.0_f32.min(ctx.content_rect().width() - 80.0);
            let modal = sheet(ctx, "inspector", width, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("inspector_sheet")
                    .max_height(sheet_body_height(ctx))
                    .show(ui, |ui| {
                        // The inspector keeps the panel's spacing inside the sheet.
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        self.inspector(ui, &view, &mut actions);
                    });
                bottom_row(ui, |ui| {
                    if ui.add(secondary("Fermer")).clicked() {
                        self.inspector_open = false;
                    }
                });
            });
            if modal.should_close() {
                self.inspector_open = false;
            }
        }
        if self.show_add {
            let width = 520.0_f32.min(ctx.content_rect().width() - 80.0);
            let modal = sheet(ctx, "add_torrent", width, |ui| {
                self.add_panel(ui, &view, &mut actions);
            });
            if modal.should_close() {
                self.show_add = false;
            }
        }
        self.remove_dialog(ctx, &view, &mut actions);
        if let Some(remote) = &view.remote {
            self.remote_panel.show(ctx, remote, &mut actions);
        }
        if had_sheet
            && !self.sheet_open(wide)
            && let Some(opener) = self.opener.take()
        {
            ctx.memory_mut(|memory| memory.request_focus(opener));
        }
        drop_overlay(ctx);
        actions
    }

    /// A `Modal` is up: shortcuts and the pasted magnet are ignored.
    pub(super) fn sheet_open(&self, wide: bool) -> bool {
        self.show_add
            || self.confirm_remove.is_some()
            || self.remote_panel.open
            || (!wide && self.inspector_open)
    }

    #[cfg(feature = "ui-capture")]
    pub fn preview_scene(&mut self, scene: &str) {
        self.filter = if matches!(
            scene,
            "sharing"
                | "small"
                | "no-device"
                | "long"
                | "peerid"
                | "remove"
                | "inspector-sheet"
                | "casting"
        ) {
            Filter::Sharing
        } else {
            Filter::Downloads
        };
        self.view_chosen = true;
        if scene == "inspector-sheet" {
            // show() only resets the inspector when the width mode changes: pretend the
            // narrow mode was already seen so the sheet stays open.
            self.inspector_open = true;
            self.last_wide = Some(false);
        }
        self.show_add = scene == "add";
        self.confirm_remove = (scene == "remove").then_some(1);
        self.tab = if scene == "peerid" {
            Tab::Advanced
        } else {
            Tab::Details
        };
    }

    /// Keyboard shortcuts of §4, ignored while a field or a sheet has the keyboard.
    fn shortcuts(
        &mut self,
        ctx: &egui::Context,
        view: &View<'_>,
        wide: bool,
        actions: &mut Vec<Action>,
    ) {
        use egui::{Key, Modifiers};
        // Only the filter field types outside a sheet; a focused button or line keeps the shortcuts.
        let typing = ctx.memory(|memory| memory.has_focus(egui::Id::new(FILTER_ID)));
        if !view.ready || self.sheet_open(wide) || typing {
            return;
        }
        let pressed = |modifiers: Modifiers, key: Key| {
            ctx.input_mut(|input| input.consume_key(modifiers, key))
        };
        if pressed(Modifiers::CTRL, Key::O) {
            self.show_add = true;
        }
        if pressed(Modifiers::CTRL, Key::I) {
            self.inspector_open = !self.inspector_open;
        }
        if pressed(Modifiers::CTRL, Key::F) {
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::new(FILTER_ID)));
        }
        for (key, filter) in [
            (Key::Num1, Filter::Downloads),
            (Key::Num2, Filter::Sharing),
            (Key::Num3, Filter::Videos),
        ] {
            if pressed(Modifiers::CTRL, key) {
                self.navigate(filter, view.rows);
            }
        }
        let videos = self.filter == Filter::Videos;
        let ids: Vec<usize> = if videos {
            view.local_videos.iter().map(|entry| entry.id).collect()
        } else {
            view.rows
                .iter()
                .filter(|row| self.visible(row))
                .map(|row| row.id)
                .collect()
        };
        if let Some(last) = ids.len().checked_sub(1) {
            let current_id = if videos {
                self.selected_video
            } else {
                self.selected
            };
            let current = ids.iter().position(|id| Some(*id) == current_id);
            let target = if pressed(Modifiers::NONE, Key::ArrowUp) {
                Some(current.map_or(0, |index| index.saturating_sub(1)))
            } else if pressed(Modifiers::NONE, Key::ArrowDown) {
                Some(current.map_or(0, |index| (index + 1).min(last)))
            } else if pressed(Modifiers::NONE, Key::Home) {
                Some(0)
            } else if pressed(Modifiers::NONE, Key::End) {
                Some(last)
            } else {
                None
            };
            if let Some(index) = target {
                if videos {
                    self.selected_video = Some(ids[index]);
                } else {
                    self.select(Some(ids[index]));
                }
                self.scroll_to_selected = true;
            }
        }
        // A focused widget owns Space and Enter (egui clicks it with them).
        let focused = ctx.memory(|memory| memory.focused().is_some());
        let selected = self.selected_row(view);
        if !focused
            && pressed(Modifiers::NONE, Key::Space)
            && !view.busy
            && let Some(row) = selected.filter(|row| row.can_pause())
        {
            actions.push(Action::Toggle(row.id, row.paused()));
        }
        if !focused && pressed(Modifiers::NONE, Key::Enter) {
            match self.play_target(view) {
                Some((id, file)) if self.filter != Filter::Downloads => {
                    actions.push(Action::Play(id, file));
                }
                _ => self.inspector_open = true,
            }
        }
        if selected.is_some() && !view.busy {
            if pressed(Modifiers::SHIFT, Key::Delete) {
                self.confirm_remove = self.selected;
                self.confirm_erase = true;
            } else if pressed(Modifiers::NONE, Key::Delete)
                || pressed(Modifiers::NONE, Key::Backspace)
            {
                self.confirm_remove = self.selected;
                self.confirm_erase = false;
            }
        }
        if pressed(Modifiers::NONE, Key::F5) && !view.scanning {
            actions.push(Action::Scan);
        }
    }

    fn toolbar(
        &mut self,
        ctx: &egui::Context,
        view: &View<'_>,
        wide: bool,
        actions: &mut Vec<Action>,
    ) {
        let panel = egui::TopBottomPanel::top("toolbar")
            .exact_height(52.0)
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    icon(ui, Icon::Download, 24.0, Color32::WHITE, ACCENT);
                    if ctx.content_rect().width() >= 900.0 {
                        ui.label(semibold("Torrent Box", 15.0));
                    }
                    // Left to right so Tab visits the buttons in reading order; the group is
                    // pushed right with its width measured on the previous frame.
                    ui.add_space((ui.available_width() - self.toolbar_width).max(0.0));
                    let group = ui.horizontal(|ui| self.toolbar_buttons(ui, view, wide, actions));
                    let width = group.response.rect.width();
                    if (width - self.toolbar_width).abs() > 0.5 {
                        self.toolbar_width = width;
                        ctx.request_repaint();
                    }
                });
            });
        let rect = panel.response.rect.translate(egui::vec2(0.0, -0.5));
        hairline(ctx, rect.left_bottom(), rect.right_bottom());
    }

    /// Left to right: "Ajouter un torrent" first, "Réglages" last (rightmost).
    fn toolbar_buttons(
        &mut self,
        ui: &mut egui::Ui,
        view: &View<'_>,
        wide: bool,
        actions: &mut Vec<Action>,
    ) {
        let selected = self.selected_row(view);
        let add = ui
            .push_id("add", |ui| {
                ui.add_enabled_ui(view.ready, |ui| primary(ui, "Ajouter un torrent"))
                    .inner
            })
            .inner
            .on_hover_text("Ctrl+O · ou collez un lien magnet (Ctrl+V)")
            .on_disabled_hover_text("Ouverture de la session…");
        if add.clicked() {
            self.show_add = true;
            self.opener = Some(add.id);
        }
        ui.add_space(8.0);
        let no_selection = "Sélectionnez un torrent dans la liste.";
        if !wide && self.filter != Filter::Downloads {
            let has_selection = if self.filter == Filter::Videos {
                self.selected_video.is_some()
            } else {
                selected.is_some()
            };
            let reason = if self.filter == Filter::Videos {
                "Sélectionnez une vidéo dans la liste."
            } else {
                no_selection
            };
            if ui
                .add_enabled_ui(has_selection, |ui| secondary_button(ui, "Lire sur la TV"))
                .inner
                .on_hover_text("Lire le fichier sélectionné sur la TV (Entrée)")
                .on_disabled_hover_text(reason)
                .clicked()
            {
                match self.play_target(view) {
                    Some((id, file)) => actions.push(Action::Play(id, file)),
                    None => self.inspector_open = true,
                }
            }
        }
        let label = if selected.is_some_and(TorrentRow::paused) {
            "Reprendre"
        } else {
            "Suspendre"
        };
        let can_pause = !view.busy && selected.is_some_and(TorrentRow::can_pause);
        let reason = if selected.is_none() {
            no_selection
        } else if view.busy {
            BUSY_REASON
        } else {
            "Impossible pendant la vérification."
        };
        if ui
            .add_enabled_ui(can_pause, |ui| secondary_button(ui, label))
            .inner
            .on_hover_text("Suspendre ou reprendre (Espace)")
            .on_disabled_hover_text(reason)
            .clicked()
            && let Some(row) = selected
        {
            actions.push(Action::Toggle(row.id, row.paused()));
        }
        let reason = if selected.is_none() {
            no_selection
        } else {
            BUSY_REASON
        };
        let remove = ui
            .push_id("remove", |ui| {
                ui.add_enabled_ui(selected.is_some() && !view.busy, |ui| {
                    secondary_button(ui, "Retirer…")
                })
                .inner
            })
            .inner
            .on_hover_text("Retirer le torrent sélectionné (Suppr)")
            .on_disabled_hover_text(reason);
        if remove.clicked() {
            self.confirm_remove = self.selected;
            self.confirm_erase = false;
            self.opener = Some(remove.id);
        }
        ui.add_space(8.0);
        let open = self.inspector_open;
        let infos = egui::Button::selectable(open, "Infos")
            .frame(true)
            .frame_when_inactive(true)
            .corner_radius(6)
            .min_size(egui::vec2(0.0, 36.0));
        let infos = ui
            .push_id("infos", |ui| ui.add(infos))
            .inner
            .on_hover_text("Afficher les détails (Ctrl+I)");
        if open {
            // Non-colour marker of the open state, like the inspector tabs.
            let rect = infos.rect;
            ui.painter().hline(
                rect.x_range().shrink(6.0),
                rect.bottom() - 2.0,
                egui::Stroke::new(2.0, ACCENT),
            );
        }
        if infos.clicked() {
            self.inspector_open = !open;
            self.opener = Some(infos.id);
        }
        egui::containers::menu::MenuButton::from_button(secondary("Réglages"))
            .ui(ui, |ui| self.settings_menu(ui, view, actions));
    }

    fn settings_menu(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        ui.set_max_width(320.0);
        if ui.button("Ouvrir le dossier TorrentBox").clicked() {
            actions.push(Action::OpenFolder(view.downloads.to_owned()));
            ui.close();
        }
        ui.separator();
        sharing_settings(ui, view, actions);
        ui.separator();
        if view.remote.is_some() && ui.button("Télécommande Android…").clicked() {
            self.remote_panel.open = true;
            ui.close();
        }
        ui.separator();
        ui.add(
            egui::Label::new(
                RichText::new(
                    "La croix garde Torrent Box en arrière-plan. Rouvrez-le avec l’icône près de l’horloge.",
                )
                .size(13.0)
                .color(MUTED),
            )
            .wrap(),
        );
        if ui.button("Quitter Torrent Box").clicked() {
            actions.push(Action::Quit);
            ui.close();
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context, view: &View<'_>) {
        let panel = egui::TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::symmetric(16, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (summary, color) = sharing_summary(view);
                    status_dot(ui, color);
                    caption(ui, summary);
                    ui.add_space(8.0);
                    // The right block is laid out first so a long message is truncated, not it.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        caption(ui, speeds(view.rows));
                        if let Some(casting) = &view.casting {
                            ui.add_space(8.0);
                            if casting_pill(ui, casting).clicked() {
                                self.inspector_open = true;
                            }
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            if view.busy || view.adding {
                                ui.add(egui::Spinner::new().size(14.0));
                            }
                            if view.preview {
                                caption(ui, "Aperçu ·");
                            }
                            let color = if view.error { ERROR } else { MUTED };
                            let text = RichText::new(view.message).size(13.0).color(color);
                            ui.add(egui::Label::new(text).truncate())
                                .on_hover_text(view.message);
                        });
                    });
                });
            });
        let rect = panel.response.rect.translate(egui::vec2(0.0, 0.5));
        hairline(ctx, rect.left_top(), rect.right_top());
    }

    fn navigation(&mut self, ctx: &egui::Context, view: &View<'_>) {
        egui::SidePanel::left("navigation")
            .exact_width(200.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(4, 12)),
            )
            .show(ctx, |ui| {
                // Rows first, then "Télécommande" pinned at the bottom: Tab order top to bottom.
                // One 32 px row plus the 8 px item spacing above it.
                let pinned = if view.remote.is_some() { 40.0 } else { 0.0 };
                egui::ScrollArea::vertical()
                    .id_salt("navigation_scroll")
                    .max_height(ui.available_height() - pinned)
                    .show(ui, |ui| self.nav_rows(ui, view));
                if let Some(remote) = &view.remote {
                    let (color, state) = if remote.running {
                        (ACCENT, "active")
                    } else if remote.starting {
                        (WARNING, "démarre…")
                    } else {
                        (OUTLINE, "inactive")
                    };
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                        let row = nav_row(ui, "Télécommande", state, false, Some(color));
                        if row.clicked() {
                            self.remote_panel.open = true;
                            self.opener = Some(row.id);
                        }
                    });
                }
            });
    }

    fn nav_rows(&mut self, ui: &mut egui::Ui, view: &View<'_>) {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            section_label(ui, "Bibliothèque");
        });
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space(4.0);
        for filter in [Filter::Downloads, Filter::Sharing, Filter::Videos] {
            let count = if filter == Filter::Videos {
                view.local_videos.len()
            } else {
                view.rows.iter().filter(|row| filter.matches(row)).count()
            };
            let selected = self.filter == filter;
            if nav_row(ui, filter.title(), &count.to_string(), selected, None).clicked() {
                self.navigate(filter, view.rows);
            }
        }
    }

    fn central(&mut self, ctx: &egui::Context, view: &View<'_>, actions: &mut Vec<Action>) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACKGROUND).inner_margin(0))
            .show(ctx, |ui| {
                self.view_header(ui, view, actions);
                let margin = egui::Margin {
                    left: 16,
                    right: 16,
                    top: 0,
                    bottom: 16,
                };
                egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                    let height = ui.available_height();
                    egui::ScrollArea::vertical()
                        .id_salt("list_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .fill(SURFACE)
                                .corner_radius(8)
                                .show(ui, |ui| {
                                    ui.set_min_size(egui::vec2(ui.available_width(), height));
                                    if self.filter == Filter::Videos {
                                        self.folder_videos(ui, view, actions);
                                    } else {
                                        self.list(ui, view, actions);
                                    }
                                });
                        });
                });
            });
    }

    /// 44 px: title on the left, filter field (or folder button in Videos) on the right;
    /// in Videos the folder path and `library_message` sit under the title (§7).
    fn view_header(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(24, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.heading(self.filter.title());
                        if self.filter == Filter::Videos {
                            caption(ui, view.downloads.display().to_string());
                            caption(ui, view.library_message);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if self.filter == Filter::Videos {
                            let button =
                                secondary("Ouvrir le dossier").min_size(egui::vec2(0.0, 32.0));
                            if ui.add(button).clicked() {
                                actions.push(Action::OpenFolder(view.downloads.to_owned()));
                            }
                            return;
                        }
                        let field = egui::TextEdit::singleline(&mut self.filter_text)
                            .id(egui::Id::new(FILTER_ID))
                            .hint_text("Filtrer");
                        let response = ui.add_sized([180.0, 32.0], field);
                        let label = ui.label(RichText::new("Filtrer").size(13.0).color(MUTED));
                        let response = response.labelled_by(label.id);
                        let escaped = ui.input(|input| input.key_pressed(egui::Key::Escape));
                        if escaped && (response.has_focus() || response.lost_focus()) {
                            self.filter_text.clear();
                            response.surrender_focus();
                        }
                    });
                });
            });
    }

    /// Inspector body: the TV block, then the tabs of the selected torrent (§6).
    fn inspector(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        let tv = self.filter != Filter::Downloads || view.casting.is_some();
        if tv {
            self.playback(ui, view, actions);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
        }
        if self.filter == Filter::Videos {
            let entry = view
                .local_videos
                .iter()
                .find(|entry| Some(entry.id) == self.selected_video);
            if let Some(entry) = entry {
                video_details(ui, entry, view, actions);
            }
            return;
        }
        let Some(row) = self.selected_row(view) else {
            // With the TV block above, an empty list already says there is nothing to pick.
            if !tv || view.rows.iter().any(|row| self.filter.matches(row)) {
                ui.vertical_centered(|ui| caption(ui, "Sélectionnez un torrent dans la liste."));
            }
            return;
        };
        let sharing = self.filter == Filter::Sharing;
        self.tab_bar(ui, sharing);
        ui.add_space(8.0);
        match self.tab {
            Tab::Advanced if sharing => peer_details::show(ui, row, &mut self.show_key),
            Tab::Files => self.files_tab(ui, row, sharing),
            _ => details_tab(ui, row, sharing, actions),
        }
    }

    /// Frameless 32 px tabs with a 2 px accent line under the active one.
    fn tab_bar(&mut self, ui: &mut egui::Ui, sharing: bool) {
        let tabs: &[(Tab, &str)] = if sharing {
            &[
                (Tab::Details, "Détails"),
                (Tab::Files, "Fichiers"),
                (Tab::Advanced, "Avancé"),
            ]
        } else {
            &[(Tab::Details, "Détails"), (Tab::Files, "Fichiers")]
        };
        if !sharing && self.tab == Tab::Advanced {
            self.tab = Tab::Details;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for (tab, label) in tabs {
                let active = self.tab == *tab;
                let text = if active {
                    semibold(*label, 15.0).color(INK)
                } else {
                    RichText::new(*label).size(15.0).color(MUTED)
                };
                let button = egui::Button::selectable(active, text)
                    .frame(false)
                    .small()
                    .min_size(egui::vec2(0.0, 32.0));
                let response = ui.add(button);
                if active {
                    let rect = response.rect;
                    ui.painter().hline(
                        rect.x_range(),
                        rect.bottom() - 1.0,
                        egui::Stroke::new(2.0, ACCENT),
                    );
                }
                if response.has_focus() {
                    focus_ring(ui, response.rect);
                }
                if response.clicked() {
                    self.tab = *tab;
                }
            }
        });
    }

    /// One 36 px line per file; in Partage a click chooses the file to play.
    fn files_tab(&mut self, ui: &mut egui::Ui, row: &TorrentRow, sharing: bool) {
        if row.files.is_empty() {
            caption(
                ui,
                "Les fichiers apparaissent une fois le téléchargement vérifié.",
            );
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let sense = if sharing {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        for file in &row.files {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), sense);
            let selected = sharing && self.file == Some(file.index);
            if selected {
                ui.painter().rect_filled(rect, 6.0, TINT);
                let bar = egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height()));
                ui.painter().rect_filled(bar, 0.0, ACCENT);
            } else if sharing && response.hovered() {
                ui.painter().rect_filled(rect, 6.0, HOVER);
            }
            if response.has_focus() {
                focus_ring(ui, rect);
            }
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, sharing, selected, &file.name)
            });
            let size = ui.painter().layout_no_wrap(
                torrent::size(file.size as f64),
                egui::FontId::proportional(13.0),
                MUTED,
            );
            let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
            let name = egui::WidgetText::from(RichText::new(&file.name).size(15.0).color(INK))
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    (right - size.size().x - 8.0 - left).max(0.0),
                    egui::TextStyle::Body,
                );
            let center = rect.center().y;
            ui.painter().galley(
                egui::pos2(right - size.size().x, center - size.size().y / 2.0),
                size,
                MUTED,
            );
            ui.painter()
                .galley(egui::pos2(left, center - name.size().y / 2.0), name, INK);
            if response.clicked() {
                self.file = Some(file.index);
            }
            response.on_hover_text(&file.name);
        }
    }

    /// Two steps in one sheet: remove from the list, then (`confirm_erase`) erase the files.
    fn remove_dialog(&mut self, ctx: &egui::Context, view: &View<'_>, actions: &mut Vec<Action>) {
        let Some(row) = self
            .confirm_remove
            .and_then(|id| view.rows.iter().find(|row| row.id == id))
        else {
            self.confirm_remove = None;
            return;
        };
        let casting = view
            .casting
            .as_ref()
            .is_some_and(|casting| casting.torrent_id == row.id);
        let width = 460.0_f32.min(ctx.content_rect().width() - 64.0);
        let response = sheet(ctx, "remove_confirmation", width, |ui| {
            if self.confirm_erase {
                self.erase_step(ui, row, view, casting, actions);
            } else {
                self.remove_step(ui, row, view, casting, actions);
            }
        });
        if response.should_close() {
            self.confirm_remove = None;
        }
    }

    fn remove_step(
        &mut self,
        ui: &mut egui::Ui,
        row: &TorrentRow,
        view: &View<'_>,
        casting: bool,
        actions: &mut Vec<Action>,
    ) {
        ui.heading("Retirer ou supprimer ce torrent ?");
        ui.add(egui::Label::new(semibold(&row.name, 15.0)).wrap());
        ui.label("Retirer de la liste arrête le transfert et garde les fichiers sur le disque.");
        ui.separator();
        caption(
            ui,
            "Supprimer définitivement efface aussi les fichiers téléchargés et le fichier .torrent.",
        );
        let reason = block_reason(view, casting);
        if let Some(reason) = reason {
            caption(ui, reason);
        }
        // Enter removes unless a button has the focus, in which case egui activates that button.
        let entered = ui.memory(|memory| memory.focused().is_none())
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        ui.horizontal(|ui| {
            if ui
                .add_enabled_ui(reason.is_none(), |ui| {
                    danger_ghost(ui, "Supprimer définitivement…")
                })
                .inner
                .on_disabled_hover_text(reason.unwrap_or_default())
                .clicked()
            {
                self.confirm_erase = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clicked = ui
                    .add_enabled_ui(!view.busy, |ui| primary(ui, "Retirer de la liste"))
                    .inner
                    .on_disabled_hover_text(BUSY_REASON)
                    .clicked();
                if clicked || (entered && !view.busy) {
                    actions.push(Action::Forget(row.id, false));
                    self.confirm_remove = None;
                }
                if ui.add(secondary("Annuler")).clicked() {
                    self.confirm_remove = None;
                }
            });
        });
    }

    fn erase_step(
        &mut self,
        ui: &mut egui::Ui,
        row: &TorrentRow,
        view: &View<'_>,
        casting: bool,
        actions: &mut Vec<Action>,
    ) {
        ui.heading("Supprimer définitivement ?");
        ui.add(egui::Label::new(semibold(&row.name, 15.0)).wrap());
        let (files, warning) = erase_summary(row, view.sources);
        ui.add(egui::Label::new(files).wrap());
        ui.label(RichText::new(warning).size(13.0).color(ERROR));
        let reason = block_reason(view, casting);
        if let Some(reason) = reason {
            caption(ui, reason);
        }
        bottom_row(ui, |ui| {
            // Never triggered by Enter, even when the button has the keyboard focus.
            let entered = ui.input(|input| input.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled_ui(reason.is_none(), |ui| {
                    danger_filled(ui, "Supprimer définitivement")
                })
                .inner
                .on_disabled_hover_text(reason.unwrap_or_default())
                .clicked()
                && !entered
            {
                actions.push(Action::Forget(row.id, true));
                self.confirm_remove = None;
            }
            if ui.add(secondary("Annuler")).clicked() {
                self.confirm_remove = None;
            }
        });
    }
}

const BUSY_REASON: &str = "Une opération est en cours. Patientez un instant.";

/// Why the removal buttons are disabled, if they are.
fn block_reason(view: &View<'_>, casting: bool) -> Option<&'static str> {
    if casting {
        Some("Arrêtez d’abord la lecture sur la TV.")
    } else if view.busy {
        Some(BUSY_REASON)
    } else {
        None
    }
}

/// Scroll height keeping a whole sheet (24 px margins, 12 px spacing, 36 px bottom row)
/// at most 96 px shorter than the window.
pub(super) fn sheet_body_height(ctx: &egui::Context) -> f32 {
    ctx.content_rect().height() - 192.0
}

/// 2 px `ACCENT` keyboard-focus ring inside a painted row or tab.
fn focus_ring(ui: &egui::Ui, rect: egui::Rect) {
    ui.painter().rect_stroke(
        rect.shrink(2.0),
        4.0,
        egui::Stroke::new(2.0, ACCENT),
        egui::StrokeKind::Inside,
    );
}

/// Every sheet: `SURFACE`, radius 8, 24 px margins, egui's modal shadow, 12 px spacing.
pub(super) fn sheet<T>(
    ctx: &egui::Context,
    id: &str,
    width: f32,
    content: impl FnOnce(&mut egui::Ui) -> T,
) -> egui::ModalResponse<T> {
    let frame = egui::Frame::popup(&ctx.style())
        .fill(SURFACE)
        .stroke(egui::Stroke::NONE)
        .corner_radius(8)
        .inner_margin(24);
    egui::Modal::new(egui::Id::new(id))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
            content(ui)
        })
}

/// One row laid out from the right; `ui.horizontal` keeps it one row high, whereas a bare
/// right-to-left layout would take all the remaining height and centre the widgets in it.
pub(super) fn bottom_row(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), content);
    });
}

/// Dashed 1 px outline (dash 6, gap 4) following the rounded corners of `rect`.
pub(super) fn dashed_rect(painter: &egui::Painter, rect: egui::Rect, radius: f32, color: Color32) {
    let mut path = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(
        &mut path,
        rect,
        egui::epaint::CornerRadiusF32::same(radius),
    );
    if let Some(first) = path.first().copied() {
        path.push(first);
    }
    painter.extend(egui::Shape::dashed_line(
        &path,
        egui::Stroke::new(1.0, color),
        6.0,
        4.0,
    ));
}

/// Full-window overlay while files hover over the window.
fn drop_overlay(ctx: &egui::Context) {
    if ctx.input(|input| input.raw.hovered_files.is_empty()) {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("drop_overlay"),
    ));
    let rect = ctx.content_rect();
    painter.rect_filled(rect, 0.0, TINT.gamma_multiply(200.0 / 255.0));
    dashed_rect(&painter, rect.shrink(24.0), 12.0, ACCENT);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "Déposez pour ajouter",
        egui::FontId::new(20.0, semibold_family()),
        ACCENT,
    );
}

/// "Détails" tab: name, state, stats grid, folder button.
fn details_tab(ui: &mut egui::Ui, row: &TorrentRow, sharing: bool, actions: &mut Vec<Action>) {
    clamped_label(ui, semibold(&row.name, 15.0).color(INK), 3);
    let (word, color) = row.status_short();
    ui.horizontal(|ui| {
        status_dot(ui, color);
        ui.label(RichText::new(word).size(15.0).color(INK));
    });
    if row.status() != word {
        caption(ui, row.status());
    }
    let size = |bytes: u64| torrent::size(bytes as f64);
    stats_grid(ui, |ui| {
        stat(
            ui,
            "Reçu",
            format!("{} sur {}", size(row.downloaded), size(row.total)),
        );
        stat(ui, "Réception", rate(row.down_speed));
        stat(ui, "Envoi", rate(row.up_speed));
        stat(ui, "Envoyé", size(row.uploaded));
        if let Some(eta) = row.eta() {
            stat(ui, "Temps restant", eta);
        }
        folder_stat(ui, &row.folder);
    });
    ui.add_space(8.0);
    if ui.add(secondary("Ouvrir le dossier")).clicked() {
        actions.push(Action::OpenFolder(row.folder.clone()));
    }
    if sharing {
        caption(
            ui,
            "Le partage peut être suspendu sans empêcher la lecture.",
        );
    }
}

/// "Détails" of a folder video: name, size, folder.
fn video_details(
    ui: &mut egui::Ui,
    entry: &library::Entry,
    view: &View<'_>,
    actions: &mut Vec<Action>,
) {
    clamped_label(ui, semibold(&entry.video.title, 15.0).color(INK), 3);
    let folder = entry.video.path.parent().unwrap_or(view.downloads);
    stats_grid(ui, |ui| {
        stat(ui, "Taille", torrent::size(entry.video.size as f64));
        folder_stat(ui, folder);
    });
    ui.add_space(8.0);
    if ui.add(secondary("Ouvrir le dossier")).clicked() {
        actions.push(Action::OpenFolder(folder.to_owned()));
    }
}

/// Two-column key / value grid; the value column keeps room for the key one.
fn stats_grid(ui: &mut egui::Ui, rows: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new("stats")
        .num_columns(2)
        .spacing([16.0, 6.0])
        .max_col_width(ui.available_width() - 120.0)
        .show(ui, rows);
}

/// Key 13 `MUTED`, value 15 `INK`.
fn stat(ui: &mut egui::Ui, key: &str, value: impl Into<String>) {
    caption(ui, key);
    ui.label(RichText::new(value).size(15.0).color(INK));
    ui.end_row();
}

/// Folder path, 13 pt truncated with the full path as tooltip.
fn folder_stat(ui: &mut egui::Ui, folder: &Path) {
    caption(ui, "Dossier");
    let path = folder.display().to_string();
    ui.add(egui::Label::new(RichText::new(&path).size(13.0).color(INK)).truncate())
        .on_hover_text(path);
    ui.end_row();
}

/// "7,9 Mo/s"; "—" below 1 o/s.
fn rate(speed: f64) -> String {
    if speed < 1.0 {
        "—".to_owned()
    } else {
        format!("{}/s", torrent::size(speed))
    }
}

/// 1 px `LINE` hairline on a panel edge (panels paint on the background layer).
fn hairline(ctx: &egui::Context, from: egui::Pos2, to: egui::Pos2) {
    ctx.layer_painter(egui::LayerId::background())
        .line_segment([from, to], egui::Stroke::new(1.0, LINE));
}

/// 12 pt semibold section label ("Bibliothèque", "Partage").
fn section_label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(semibold(text, 12.0).color(MUTED).extra_letter_spacing(1.0))
}

/// 32 px painted navigation row: optional dot, label, trailing count or state word.
fn nav_row(
    ui: &mut egui::Ui,
    label: &str,
    trailing: &str,
    selected: bool,
    dot: Option<Color32>,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    let fill = if selected {
        TINT
    } else if response.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 6.0, fill);
    if response.has_focus() {
        focus_ring(ui, rect);
    }
    let mut x = rect.left() + 12.0;
    if let Some(color) = dot {
        ui.painter()
            .circle_filled(egui::pos2(x + 3.0, rect.center().y), 3.0, color);
        x += 14.0;
    }
    let trailing =
        ui.painter()
            .layout_no_wrap(trailing.to_owned(), egui::FontId::proportional(13.0), MUTED);
    let right = rect.right() - 12.0 - trailing.size().x;
    ui.painter().galley(
        egui::pos2(right, rect.center().y - trailing.size().y / 2.0),
        trailing,
        MUTED,
    );
    let text = if selected {
        semibold(label, 15.0)
    } else {
        RichText::new(label).size(15.0)
    };
    let galley = egui::WidgetText::from(text.color(INK)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (right - 8.0 - x).max(0.0),
        egui::TextStyle::Body,
    );
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        INK,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Clickable "now playing" pill of the status bar.
fn casting_pill(ui: &mut egui::Ui, casting: &CastingView<'_>) -> egui::Response {
    let text = RichText::new(format!("{} · {}", casting.title, casting.renderer))
        .size(13.0)
        .color(INK);
    let galley = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        260.0,
        egui::TextStyle::Small,
    );
    // The whole 28 px bar height is clickable; the painted pill stays 20 px.
    let size = egui::vec2(8.0 + 12.0 + 6.0 + galley.size().x + 8.0, 28.0);
    let (target, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let rect = egui::Rect::from_center_size(target.center(), egui::vec2(size.x, 20.0));
    ui.painter().rect_filled(rect, 4.0, TINT);
    if response.has_focus() {
        focus_ring(ui, rect);
    }
    let full = format!(
        "Afficher la lecture en cours — {} · {}",
        casting.title, casting.renderer
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            format!(
                "Lecture en cours : {} sur {}",
                casting.title, casting.renderer
            ),
        )
    });
    let glyph = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::vec2(12.0, 12.0),
    );
    paint_icon(ui.painter(), glyph, Icon::Play, ACCENT);
    ui.painter().galley(
        egui::pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        INK,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(full)
}

/// "↓ 7,9 Mo/s   ↑ 371 Ko/s" over all rows; "—" below 1 o/s.
fn speeds(rows: &[TorrentRow]) -> String {
    let (down, up) = rows.iter().fold((0.0, 0.0), |(down, up), row| {
        (down + row.down_speed, up + row.up_speed)
    });
    format!("↓ {}   ↑ {}", rate(down), rate(up))
}

fn sharing_summary(view: &View<'_>) -> (String, Color32) {
    match (view.listen_port, view.upnp) {
        (None, _) => ("Partage · ouverture du port…".into(), OUTLINE),
        (Some(port), true) => (format!("Partage · port {port} · UPnP"), ACCENT),
        (Some(port), false) => (format!("Partage · port {port}"), ACCENT),
    }
}

/// Incoming connections are what makes other peers download from us.
fn sharing_settings(ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
    section_label(ui, "Partage");
    white_fields(ui);
    ui.label(match view.listen_port {
        Some(port) => format!("Port d’écoute : {port} (TCP et UDP)"),
        None => "Port d’écoute : en cours d’ouverture".into(),
    });
    let mut upnp = view.upnp;
    if ui
        .checkbox(&mut upnp, "Ouvrir ce port sur la box (UPnP)")
        .on_hover_text(
            "Désactivé par défaut. Seul le port d’écoute BitTorrent est concerné, en TCP : redirigez l’UDP à la main pour les connexions uTP entrantes.",
        )
        .changed()
    {
        actions.push(Action::SetUpnp(upnp));
    }
    caption(
        ui,
        "Sans UPnP, redirigez ce port en TCP et en UDP vers ce PC dans l’interface de la box. Autorisez aussi Torrent Box dans le pare-feu Windows.",
    );
}

/// What a permanent deletion erases, spelled out before the click, and the warning sentence.
fn erase_summary(
    row: &TorrentRow,
    sources: &torrent_box::sources::Sources,
) -> (String, &'static str) {
    let files = format!(
        "Efface les fichiers téléchargés ({}) dans {}",
        torrent_box::torrent::size(row.downloaded as f64),
        row.folder.display()
    );
    let source = sources
        .get(&row.identity.info_hash)
        .and_then(|file| file.file_name())
        .map_or_else(
            || " (aucun fichier .torrent d’origine connu : lien magnet ou ajout antérieur)".into(),
            |name| format!(" et le fichier .torrent « {} »", name.to_string_lossy()),
        );
    (
        format!("{files}{source}."),
        "Cette action est irréversible.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use torrent_box::{
        sources::Sources,
        torrent::{MediaFile, Phase},
    };

    static NO_SOURCES: std::sync::LazyLock<Sources> =
        std::sync::LazyLock::new(|| Sources::load(PathBuf::new()));

    fn row(id: usize, finished: bool) -> TorrentRow {
        TorrentRow {
            id,
            name: format!("Vidéo {id}"),
            progress: if finished { 1.0 } else { 0.4 },
            finished,
            downloaded: 40,
            total: 100,
            down_speed: 0.0,
            up_speed: 0.0,
            phase: Phase::Active,
            files: vec![],
            identity: torrent_box::identity::Identity::default(),
            uploaded: 0,
            folder: PathBuf::from("downloads"),
        }
    }

    fn view(rows: &[TorrentRow]) -> View<'_> {
        View {
            rows,
            local_videos: &[],
            library_message: "Actualisation automatique",
            devices: &[],
            devices_message: "",
            devices_error: false,
            selected_device: None,
            casting: None,
            busy: false,
            adding: false,
            picking: false,
            scanning: false,
            ready: true,
            message: "Prêt",
            error: false,
            downloads: Path::new("downloads"),
            destination: Path::new("downloads"),
            sources: &NO_SOURCES,
            listen_port: None,
            upnp: false,
            preview: false,
            remote: None,
        }
    }

    #[test]
    fn completion_moves_to_sharing_without_depending_on_rounded_progress() {
        let mut torrent = row(1, false);
        torrent.progress = 1.0; // f32 may round before the last piece is verified.
        assert!(Filter::Downloads.matches(&torrent));
        assert!(!Filter::Sharing.matches(&torrent));
        torrent.finished = true;
        assert!(!Filter::Downloads.matches(&torrent));
        assert!(Filter::Sharing.matches(&torrent));
        torrent.phase = Phase::Paused;
        assert!(
            Filter::Sharing.matches(&torrent),
            "paused completed files remain in Sharing"
        );
    }

    #[test]
    fn completion_and_removal_clear_hidden_selection_and_file_id() {
        let mut rows = vec![row(1, false), row(2, false)];
        let mut workspace = Workspace::default();
        workspace.reconcile_selection(&rows);
        assert_eq!(workspace.selected, Some(1));
        rows[0].finished = true;
        workspace.reconcile_selection(&rows);
        assert_eq!(workspace.selected, Some(2));
        workspace.filter = Filter::Sharing;
        workspace.reconcile_selection(&rows);
        assert_eq!(workspace.selected, Some(1));
        rows.clear();
        workspace.reconcile_selection(&rows);
        assert_eq!(workspace.selected, None);
        assert_eq!(workspace.file, None);
    }

    #[test]
    fn media_selection_uses_torrent_file_ids_and_survives_refresh() {
        let mut torrent = row(8, true);
        torrent.files = vec![
            MediaFile {
                index: 2,
                name: "A.mp4".into(),
                size: 50,
            },
            MediaFile {
                index: 7,
                name: "B.mp4".into(),
                size: 50,
            },
        ];
        let mut workspace = Workspace {
            filter: Filter::Sharing,
            ..Default::default()
        };
        workspace.reconcile_selection(std::slice::from_ref(&torrent));
        assert_eq!(workspace.file, Some(2));
        workspace.file = Some(7);
        workspace.reconcile_selection(std::slice::from_ref(&torrent));
        assert_eq!(workspace.file, Some(7));
        torrent.files.pop();
        workspace.reconcile_selection(std::slice::from_ref(&torrent));
        assert_eq!(workspace.file, Some(2));
    }

    #[test]
    fn launch_view_is_sharing_once_a_finished_torrent_exists() {
        let mut workspace = Workspace::default();
        workspace.choose_default_view(&[]);
        assert_eq!(
            workspace.filter,
            Filter::Downloads,
            "empty snapshots decide nothing"
        );
        workspace.choose_default_view(&[row(1, false), row(2, true)]);
        assert_eq!(workspace.filter, Filter::Sharing);
        workspace.navigate(Filter::Downloads, &[]);
        workspace.choose_default_view(&[row(2, true)]);
        assert_eq!(workspace.filter, Filter::Downloads, "decided once only");
    }

    #[test]
    fn rendering_does_not_issue_commands_and_modal_blocks_background() {
        let ctx = egui::Context::default();
        install(&ctx);
        let rows = vec![row(1, false), row(2, true)];
        let mut workspace = Workspace::default();
        // Panel at 1280 × 820, sheet at 760 × 600; with and without rows (hence selection);
        // with and without a playback in progress.
        for size in [[1280.0, 820.0], [760.0, 600.0]] {
            for rows in [rows.as_slice(), &[]] {
                for casting in [false, true] {
                    for filter in [Filter::Downloads, Filter::Sharing, Filter::Videos] {
                        workspace.filter = filter;
                        workspace.show_add = true;
                        workspace.inspector_open = true;
                        workspace.last_wide = Some(size[0] >= WIDE);
                        for pass in 0..2 {
                            let input = egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    size.into(),
                                )),
                                ..Default::default()
                            };
                            let output = ctx.run(input, |ctx| {
                                let mut view = view(rows);
                                view.casting = casting.then_some(CastingView {
                                    title: "Vidéo 2.mp4",
                                    renderer: "Décodeur TV",
                                    paused: Some(false),
                                    torrent_id: 2,
                                });
                                let actions = workspace.show(ctx, view);
                                assert!(actions.is_empty());
                                if pass > 0 {
                                    assert!(
                                        ctx.memory(|memory| memory.top_modal_layer().is_some())
                                    );
                                }
                            });
                            assert!(!output.shapes.is_empty());
                        }
                        assert!(workspace.inspector_open, "nothing closes the inspector");
                        assert_eq!(
                            workspace.selected.is_some(),
                            !rows.is_empty() && filter != Filter::Videos
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn permanent_deletion_names_what_it_erases() {
        let folder = tempfile::tempdir().unwrap();
        let mut sources = Sources::load(folder.path().join("sources.json"));
        let mut torrent = row(1, true);
        torrent.identity.info_hash = "ab".repeat(20);
        let (unknown, warning) = erase_summary(&torrent, &sources);
        assert!(unknown.contains("aucun fichier .torrent d’origine connu"));
        assert!(warning.contains("irréversible"));
        sources
            .insert(
                torrent.identity.info_hash.clone(),
                folder.path().join("Film.torrent"),
            )
            .unwrap();
        let (known, _) = erase_summary(&torrent, &sources);
        assert!(known.contains("« Film.torrent »") && known.ends_with('.'));
        assert!(
            !known.contains("irréversible"),
            "the warning is its own sentence"
        );
    }

    #[test]
    fn pasting_a_magnet_opens_the_add_dialog_prefilled() {
        let ctx = egui::Context::default();
        install(&ctx); // Registers the "semibold" font family the dialog title uses.
        let mut workspace = Workspace::default();
        let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
        for text in ["pas un lien", magnet] {
            let input = egui::RawInput {
                events: vec![egui::Event::Paste(format!("  {text}\n"))],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                workspace.show(ctx, view(&[]));
            });
            assert_eq!(workspace.show_add, text == magnet);
        }
        assert_eq!(workspace.magnet, magnet);
    }
}
