//! Transfer list: painted 72 px lines, empty states, context menu, folder videos.
use super::{Action, Filter, View, Workspace, playback::play_block, theme::*};
use eframe::egui::{self, Color32, RichText, Stroke};
use std::path::Path;
use torrent_box::{
    library,
    torrent::{self, Phase, TorrentRow},
};

/// One word and one dot colour per state; the colours live in the UI palette, so the
/// method is a trait of the UI rather than an inherent method of the library type.
pub(super) trait StatusShort {
    fn status_short(&self) -> (&'static str, Color32);
}

impl StatusShort for TorrentRow {
    fn status_short(&self) -> (&'static str, Color32) {
        match self.phase {
            Phase::Error => ("Erreur", ERROR),
            Phase::Paused => ("En pause", WARNING),
            Phase::Checking => ("Vérification", OUTLINE),
            Phase::Active if self.total == 0 && !self.finished => {
                ("Recherche du contenu…", OUTLINE)
            }
            Phase::Active if self.finished => ("En partage", ACCENT),
            Phase::Active => ("Téléchargement", ACCENT),
        }
    }
}

/// What a 72 px line shows; `None` parts are left out (folder videos have no bar).
struct Line<'a> {
    name: &'a str,
    tooltip: String,
    speed: Option<String>,
    /// Fraction and fill colour over a `LINE` track.
    bar: Option<(f32, Color32)>,
    caption: String,
    status: Option<(&'static str, Color32)>,
    selected: bool,
    last: bool,
}

impl Workspace {
    pub(super) fn list(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        let sharing = self.filter == Filter::Sharing;
        let visible: Vec<&TorrentRow> = view.rows.iter().filter(|row| self.visible(row)).collect();
        if visible.is_empty() {
            self.empty_state(ui, view, actions);
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let count = visible.len();
        for (index, row) in visible.into_iter().enumerate() {
            self.torrent_line(ui, view, row, sharing, index + 1 == count, actions);
        }
        self.scroll_to_selected = false;
    }

    fn torrent_line(
        &mut self,
        ui: &mut egui::Ui,
        view: &View<'_>,
        row: &TorrentRow,
        sharing: bool,
        last: bool,
        actions: &mut Vec<Action>,
    ) {
        let selected = self.selected == Some(row.id);
        let tooltip = if row.phase == Phase::Error {
            format!("{}\n{}", row.name, row.status())
        } else {
            row.name.clone()
        };
        let line = Line {
            name: &row.name,
            tooltip,
            speed: Some(speed_text(row, sharing)),
            bar: Some(bar(row, sharing)),
            caption: caption_text(row, sharing),
            status: Some(row.status_short()),
            selected,
            last,
        };
        let response = paint_line(ui, &line);
        if selected && self.scroll_to_selected {
            response.scroll_to_me(None);
        }
        if response.clicked() || response.secondary_clicked() {
            self.select(Some(row.id));
        }
        // The chosen file, or the first one while the selection has just changed.
        let file = row
            .files
            .iter()
            .find(|file| Some(file.index) == self.file)
            .or(row.files.first())
            .map(|file| file.index);
        let playable = sharing && file.is_some() && play_block(view).is_none();
        if response.double_clicked() {
            match file {
                Some(file) if playable => actions.push(Action::Play(row.id, file)),
                _ => self.inspector_open = true,
            }
        }
        response.context_menu(|ui| {
            ui.set_min_width(240.0);
            let busy = view.busy;
            let toggle = if row.paused() {
                "Reprendre"
            } else {
                "Suspendre"
            };
            if menu_item(ui, toggle, "Espace", INK, row.can_pause() && !busy) {
                actions.push(Action::Toggle(row.id, row.paused()));
                ui.close();
            }
            if sharing
                && menu_item(ui, "Lire sur la TV", "Entrée", INK, playable)
                && let Some(file) = file
            {
                actions.push(Action::Play(row.id, file));
                ui.close();
            }
            if menu_item(ui, "Ouvrir le dossier", "", INK, true) {
                actions.push(Action::OpenFolder(row.folder.clone()));
                ui.close();
            }
            ui.separator();
            if menu_item(ui, "Retirer…", "Suppr", INK, !busy) {
                self.confirm_remove = Some(row.id);
                self.confirm_erase = false;
                ui.close();
            }
            if menu_item(ui, "Supprimer définitivement…", "Maj+Suppr", ERROR, !busy) {
                self.confirm_remove = Some(row.id);
                self.confirm_erase = true;
                ui.close();
            }
        });
    }

    /// Folder videos on the same line component: name and caption, no bar, no speed.
    pub(super) fn folder_videos(
        &mut self,
        ui: &mut egui::Ui,
        view: &View<'_>,
        actions: &mut Vec<Action>,
    ) {
        if view.local_videos.is_empty() {
            self.empty_state(ui, view, actions);
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let playable = play_block(view).is_none();
        let count = view.local_videos.len();
        for (index, entry) in view.local_videos.iter().enumerate() {
            let title = Path::new(&entry.video.title);
            let name = title
                .file_name()
                .unwrap_or(title.as_os_str())
                .to_string_lossy();
            let size = torrent::size(entry.video.size as f64);
            let caption = match title
                .parent()
                .filter(|folder| !folder.as_os_str().is_empty())
            {
                Some(folder) => format!("{size} · {}", folder.display()),
                None => size,
            };
            let line = Line {
                name: &name,
                tooltip: entry.video.title.clone(),
                speed: None,
                bar: None,
                caption,
                status: None,
                selected: self.selected_video == Some(entry.id),
                last: index + 1 == count,
            };
            let response = paint_line(ui, &line);
            if line.selected && self.scroll_to_selected {
                response.scroll_to_me(None);
            }
            if response.clicked() || response.secondary_clicked() {
                self.selected_video = Some(entry.id);
            }
            let play = Action::Play(library::LOCAL_TORRENT_ID, entry.id);
            if response.double_clicked() {
                if playable {
                    actions.push(play);
                } else {
                    self.inspector_open = true;
                }
            }
            response.context_menu(|ui| {
                ui.set_min_width(240.0);
                if menu_item(ui, "Lire sur la TV", "Entrée", INK, playable) {
                    actions.push(Action::Play(library::LOCAL_TORRENT_ID, entry.id));
                    ui.close();
                }
                if menu_item(ui, "Ouvrir le dossier", "", INK, true) {
                    let folder = entry.video.path.parent().unwrap_or(view.downloads);
                    actions.push(Action::OpenFolder(folder.to_owned()));
                    ui.close();
                }
            });
        }
        self.scroll_to_selected = false;
    }

    /// Centred title, help and one action for an empty list (§9).
    fn empty_state(&mut self, ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
        ui.add_space(((ui.available_height() - 180.0) / 2.0).max(24.0));
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.set_max_width(420.0);
            let filtered = self.filter != Filter::Videos
                && !self.filter_text.is_empty()
                && view.rows.iter().any(|row| self.filter.matches(row));
            let kind = if self.filter == Filter::Downloads {
                Icon::Download
            } else {
                Icon::File
            };
            if !view.ready && view.error {
                icon(ui, kind, 48.0, ERROR, ERROR_TINT);
                ui.label(semibold("La session ne peut pas être ouverte", 17.0));
                ui.add(egui::Label::new(RichText::new(view.message).size(15.0).color(ERROR)).wrap());
                if primary(ui, "Réessayer").clicked() {
                    actions.push(Action::RetrySession);
                }
                if ui.add(secondary("Quitter")).clicked() {
                    actions.push(Action::Quit);
                }
            } else if !view.ready {
                ui.add(egui::Spinner::new().size(16.0));
                ui.label(semibold("Ouverture de la bibliothèque…", 17.0));
                help(ui, "Vos transferts précédents vont apparaître ici.");
            } else if filtered {
                icon(ui, kind, 48.0, ACCENT, TINT);
                let title = format!("Aucun résultat pour « {} »", self.filter_text);
                ui.add(egui::Label::new(semibold(title, 17.0)).wrap());
                if ui.add(secondary("Effacer le filtre")).clicked() {
                    self.filter_text.clear();
                }
            } else {
                icon(ui, kind, 48.0, ACCENT, TINT);
                match self.filter {
                    Filter::Downloads if view.rows.is_empty() => {
                        ui.label(semibold("Aucun téléchargement", 17.0));
                        help(
                            ui,
                            "Ajoutez un fichier .torrent, collez un lien magnet (Ctrl+V) ou glissez-le ici.",
                        );
                        if primary(ui, "Ajouter un torrent").clicked() {
                            self.show_add = true;
                        }
                    }
                    Filter::Downloads => {
                        ui.label(semibold("Tous vos téléchargements sont terminés", 17.0));
                        help(
                            ui,
                            "Retrouvez vos fichiers dans Partage pour les lire sur la TV.",
                        );
                        if primary(ui, "Ouvrir Partage").clicked() {
                            self.navigate(Filter::Sharing, view.rows);
                        }
                    }
                    Filter::Sharing => {
                        ui.label(semibold("Aucun torrent terminé", 17.0));
                        help(
                            ui,
                            "Les téléchargements terminés apparaîtront ici automatiquement.",
                        );
                        if view.rows.is_empty() {
                            if primary(ui, "Ajouter un torrent").clicked() {
                                self.show_add = true;
                            }
                        } else if ui.add(secondary("Voir les téléchargements")).clicked() {
                            self.navigate(Filter::Downloads, view.rows);
                        }
                    }
                    Filter::Videos => {
                        ui.label(semibold("Aucune autre vidéo", 17.0));
                        help(
                            ui,
                            "Placez vos vidéos dans le dossier TorrentBox ou ses sous-dossiers.",
                        );
                        if ui.add(secondary("Ouvrir le dossier")).clicked() {
                            actions.push(Action::OpenFolder(view.downloads.to_owned()));
                        }
                    }
                }
            }
        });
    }
}

/// Wrapped 13 pt help text of an empty state.
fn help(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(MUTED)).wrap());
}

/// "7,9 Mo/s" of the view's direction; "—" when paused, in error or below 1 o/s.
fn speed_text(row: &TorrentRow, sharing: bool) -> String {
    let speed = if sharing {
        row.up_speed
    } else {
        row.down_speed
    };
    if row.paused() || speed < 1.0 {
        "—".into()
    } else {
        format!("{}/s", torrent::size(speed))
    }
}

fn bar(row: &TorrentRow, sharing: bool) -> (f32, Color32) {
    if sharing {
        return (1.0, TINT);
    }
    let fill = match row.phase {
        Phase::Error => ERROR,
        Phase::Active => ACCENT,
        // MUTED: OUTLINE on the LINE track is below 3:1.
        Phase::Paused | Phase::Checking => MUTED,
    };
    let fraction = if row.total == 0 { 0.0 } else { row.progress };
    (fraction.clamp(0.0, 1.0), fill)
}

fn caption_text(row: &TorrentRow, sharing: bool) -> String {
    let total = torrent::size(row.total as f64);
    if sharing {
        return if row.uploaded == 0 {
            total
        } else {
            format!("{total} · envoyé {}", torrent::size(row.uploaded as f64))
        };
    }
    if row.total == 0 && !row.finished {
        return "Recherche du contenu…".into();
    }
    // Rounded down, and never 100 % before the last piece is verified.
    let ceiling = if row.finished { 100 } else { 99 };
    let percent = ((row.progress * 100.0).floor() as u32).min(ceiling);
    let mut text = format!(
        "{} sur {total} · {percent} %",
        torrent::size(row.downloaded as f64)
    );
    match row.eta() {
        Some(eta) if eta.starts_with("moins") => text.push_str(&format!(" · {eta}")),
        Some(eta) if eta.ends_with("jours") => text.push_str(&format!(" · {eta} restants")),
        Some(eta) => text.push_str(&format!(" · {eta} restantes")),
        None => {}
    }
    text
}

/// A 72 px line painted in one allocation; the whole line selects and focuses.
fn paint_line(ui: &mut egui::Ui, line: &Line<'_>) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 72.0), egui::Sense::click());
    let painter = ui.painter();
    if line.selected {
        painter.rect_filled(rect, 0.0, TINT);
        let bar = egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height()));
        painter.rect_filled(bar, 0.0, ACCENT);
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, HOVER);
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.shrink(2.0),
            4.0,
            Stroke::new(2.0, ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    let (left, right, top) = (rect.left() + 16.0, rect.right() - 16.0, rect.top());
    let small = egui::FontId::proportional(13.0);
    if let Some(speed) = &line.speed {
        let galley = painter.layout_no_wrap(speed.clone(), small.clone(), MUTED);
        let pos = egui::pos2(right - galley.size().x, top + 12.0);
        painter.galley(pos, galley, MUTED);
    }
    let name = egui::WidgetText::from(semibold(line.name, 15.0).color(INK)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (rect.width() - 160.0).max(0.0),
        egui::TextStyle::Body,
    );
    painter.galley(egui::pos2(left, top + 12.0), name, INK);
    if let Some((fraction, fill)) = line.bar {
        let track =
            egui::Rect::from_min_size(egui::pos2(left, top + 38.0), egui::vec2(right - left, 6.0));
        painter.rect_filled(track, 3.0, LINE);
        if fraction > 0.0 {
            let filled =
                egui::Rect::from_min_size(track.min, egui::vec2(track.width() * fraction, 6.0));
            painter.rect_filled(filled, 3.0, fill);
        }
    }
    let mut caption_right = right;
    if let Some((word, color)) = line.status {
        let galley = painter.layout_no_wrap(word.to_owned(), small, INK);
        let x = right - galley.size().x;
        let center_y = top + 50.0 + galley.size().y / 2.0;
        painter.galley(egui::pos2(x, top + 50.0), galley, INK);
        painter.circle_filled(egui::pos2(x - 9.0, center_y), 3.0, color);
        caption_right = x - 20.0;
    }
    let caption = egui::WidgetText::from(RichText::new(&line.caption).size(13.0).color(MUTED))
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            (caption_right - left).max(0.0),
            egui::TextStyle::Small,
        );
    painter.galley(egui::pos2(left, top + 50.0), caption, MUTED);
    if !line.last {
        painter.hline(left..=right, rect.bottom() - 0.5, Stroke::new(1.0, LINE));
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, line.selected, line.name)
    });
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(&line.tooltip)
}

/// 28 px context-menu row: label on the left, shortcut in 13 `MUTED` on the right.
fn menu_item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    color: Color32,
    enabled: bool,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width().max(200.0), 28.0), sense);
    let painter = ui.painter();
    if enabled && response.hovered() {
        painter.rect_filled(rect, 4.0, HOVER);
    }
    let color = if enabled { color } else { OUTLINE };
    let text = painter.layout_no_wrap(label.to_owned(), egui::FontId::proportional(15.0), color);
    let y = rect.center().y - text.size().y / 2.0;
    painter.galley(egui::pos2(rect.left() + 8.0, y), text, color);
    if !shortcut.is_empty() {
        let hint =
            painter.layout_no_wrap(shortcut.to_owned(), egui::FontId::proportional(13.0), MUTED);
        let y = rect.center().y - hint.size().y / 2.0;
        painter.galley(
            egui::pos2(rect.right() - 8.0 - hint.size().x, y),
            hint,
            MUTED,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    enabled && response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn row(name: &str, finished: bool) -> TorrentRow {
        TorrentRow {
            id: 1,
            name: name.into(),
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

    #[test]
    fn status_short_pairs_one_word_with_one_dot_colour() {
        let mut torrent = row("A", false);
        assert_eq!(torrent.status_short(), ("Téléchargement", ACCENT));
        torrent.finished = true;
        assert_eq!(torrent.status_short(), ("En partage", ACCENT));
        torrent.phase = Phase::Paused;
        assert_eq!(torrent.status_short(), ("En pause", WARNING));
        torrent.phase = Phase::Checking;
        assert_eq!(torrent.status_short(), ("Vérification", OUTLINE));
        torrent.phase = Phase::Error;
        assert_eq!(torrent.status_short(), ("Erreur", ERROR));
        torrent.phase = Phase::Active;
        torrent.finished = false;
        torrent.total = 0;
        assert_eq!(torrent.status_short(), ("Recherche du contenu…", OUTLINE));
    }

    #[test]
    fn percentage_is_floored_and_never_full_before_finished() {
        let mut torrent = row("A", false);
        torrent.progress = 0.999;
        assert!(caption_text(&torrent, false).contains("· 99 %"));
        torrent.progress = 1.0;
        assert!(caption_text(&torrent, false).contains("· 99 %"));
        torrent.finished = true;
        assert!(caption_text(&torrent, false).contains("· 100 %"));
        torrent.total = 0;
        torrent.finished = false;
        assert_eq!(caption_text(&torrent, false), "Recherche du contenu…");
        assert_eq!(caption_text(&row("A", true), true), "100 o");
    }

    #[test]
    fn text_filter_matches_case_insensitive_substrings_within_the_view() {
        let mut workspace = Workspace {
            filter: Filter::Sharing,
            filter_text: "VIDÉO 1".into(),
            ..Default::default()
        };
        assert!(workspace.visible(&row("Ma vidéo 12", true)));
        assert!(!workspace.visible(&row("Film", true)));
        assert!(
            !workspace.visible(&row("Ma vidéo 12", false)),
            "the view filter still applies"
        );
        workspace.filter_text.clear();
        assert!(workspace.visible(&row("Film", true)));
    }
}
