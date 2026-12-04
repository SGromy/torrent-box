//! "Nouveau téléchargement" sheet: .torrent files, magnet links and destination folder.
use super::{Action, Filter, View, Workspace, bottom_row, dashed_rect, section_label, theme::*};
use eframe::egui::{self, RichText};

impl Workspace {
    /// Ctrl+V anywhere in the window opens the dialog with the pasted magnet link,
    /// unless a sheet is up or the filter field is being typed into.
    pub(super) fn paste_magnet(&mut self, ctx: &egui::Context, view: &View<'_>, wide: bool) {
        let typing = ctx.memory(|memory| memory.has_focus(egui::Id::new(super::FILTER_ID)));
        if !view.ready || self.sheet_open(wide) || typing {
            return;
        }
        let pasted = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Paste(text) if text.trim().starts_with("magnet:") => {
                    Some(text.trim().to_owned())
                }
                _ => None,
            })
        });
        if let Some(magnet) = pasted {
            self.magnet = magnet;
            self.magnet_error = None;
            self.show_add = true;
        }
    }

    pub(super) fn add_panel(
        &mut self,
        ui: &mut egui::Ui,
        view: &View<'_>,
        actions: &mut Vec<Action>,
    ) {
        ui.heading("Nouveau téléchargement");
        self.drop_zone(ui, view, actions);
        let entered = self.magnet_input(ui);
        destination(ui, view, actions);
        bottom_row(ui, |ui| {
            let ready = !self.magnet.trim().is_empty() && view.destination.is_dir();
            let clicked = ui
                .add_enabled_ui(ready, |ui| primary(ui, "Démarrer le téléchargement"))
                .inner
                .clicked();
            if ready && (entered || clicked) {
                self.start_magnet(actions);
            }
            if ui.add(secondary("Annuler")).clicked() {
                self.show_add = false;
            }
        });
    }

    /// 96 px dashed drop zone; highlighted while files hover over the window.
    fn drop_zone(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        let hovering = ui.input(|input| !input.raw.hovered_files.is_empty());
        let (fill, dash) = if hovering {
            (TINT, ACCENT)
        } else {
            (BACKGROUND, OUTLINE)
        };
        let frame = egui::Frame::new()
            .fill(fill)
            .corner_radius(8)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(ui.available_width(), 64.0));
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Déposez un fichier .torrent ici")
                            .size(15.0)
                            .color(INK),
                    );
                    let enabled = view.destination.is_dir() && view.ready && !view.picking;
                    if ui
                        .add_enabled_ui(enabled, |ui| secondary_button(ui, "Choisir un fichier…"))
                        .inner
                        .clicked()
                    {
                        actions.push(Action::PickTorrent);
                        self.filter = Filter::Downloads;
                        self.show_add = false;
                    }
                });
            });
        dashed_rect(ui.painter(), frame.response.rect, 8.0, dash);
    }

    /// Returns whether Enter was pressed in the field.
    fn magnet_input(&mut self, ui: &mut egui::Ui) -> bool {
        let label = section_label(ui, "Lien magnet");
        let input = ui
            .add_sized(
                [ui.available_width(), 36.0],
                egui::TextEdit::singleline(&mut self.magnet)
                    .hint_text("magnet:?xt=…")
                    .margin(egui::vec2(12.0, 8.0)),
            )
            .labelled_by(label.id);
        if input.changed() {
            self.magnet_error = None;
        }
        if let Some(error) = &self.magnet_error {
            ui.label(RichText::new(error).size(13.0).color(ERROR));
        }
        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
    }

    fn start_magnet(&mut self, actions: &mut Vec<Action>) {
        // A wrong link keeps the dialog open; network failures are reported in the status bar.
        match torrent_box::torrent::check_magnet(&self.magnet) {
            Ok(()) => {
                actions.push(Action::AddMagnet(std::mem::take(&mut self.magnet)));
                self.filter = Filter::Downloads;
                self.show_add = false;
            }
            Err(error) => self.magnet_error = Some(error.to_string()),
        }
    }
}

fn destination(ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
    section_label(ui, "Destination");
    let path = view.destination.display().to_string();
    bottom_row(ui, |ui| {
        if ui.add(secondary("Changer…")).clicked() {
            actions.push(Action::PickDestination);
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(&path).size(13.0).color(MUTED)).truncate())
                .on_hover_text(&path);
        });
    });
    if view.destination != view.downloads {
        if text_button(ui, "Revenir au dossier TorrentBox")
            .on_hover_text(view.downloads.display().to_string())
            .clicked()
        {
            actions.push(Action::ResetDestination);
        }
        caption(
            ui,
            "Vidéos du dossier ne liste que le dossier TorrentBox ; ces torrents restent lisibles depuis Partage.",
        );
    }
    if !view.destination.is_dir() {
        ui.label(
            RichText::new(
                "Dossier introuvable : branchez le disque ou choisissez un autre dossier.",
            )
            .size(13.0)
            .color(ERROR),
        );
    }
}
