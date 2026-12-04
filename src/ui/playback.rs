//! "Lecture sur la TV" block of the inspector (§6, block 1).
use super::{Action, CastingView, Filter, View, Workspace, bottom_row, section_label, theme::*};
use eframe::egui::{self, RichText};
use torrent_box::{library, torrent};

/// Why a play button is disabled, shown under it.
pub(super) fn play_block(view: &View<'_>) -> Option<&'static str> {
    if !view.ready {
        Some("Ouverture de la session…")
    } else if view.busy {
        Some("Une opération est en cours. Patientez un instant.")
    } else if view.selected_device.is_none() && view.scanning {
        Some("Recherche du lecteur…")
    } else if view.selected_device.is_none() {
        Some("Choisissez un lecteur dans la liste « Lecteur ».")
    } else {
        None
    }
}

impl Workspace {
    /// Downloads shows only the "now playing" card; the other views show the whole block.
    pub(super) fn playback(
        &mut self,
        ui: &mut egui::Ui,
        view: &View<'_>,
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            icon(ui, Icon::Tv, 28.0, ACCENT, TINT);
            ui.label(semibold("Lecture sur la TV", 17.0));
        });
        if let Some(casting) = &view.casting {
            ui.add_space(8.0);
            now_playing(ui, view, casting, actions);
            ui.add_space(8.0);
            ui.separator();
        }
        if self.filter == Filter::Downloads {
            return;
        }
        ui.add_space(8.0);
        reader_choice(ui, view, actions);
        ui.add_space(16.0);
        let target = self.file_choice(ui, view);
        ui.add_space(16.0);
        let block = if target.is_some() {
            play_block(view)
        } else {
            Some("Choisissez un fichier audio ou vidéo terminé.")
        };
        let label = if view.casting.is_some() {
            "Lire ce fichier à la place"
        } else {
            "Lire sur la TV"
        };
        let size = egui::vec2(ui.available_width(), 40.0);
        if ui
            .add_enabled_ui(block.is_none(), |ui| primary_sized(ui, label, size))
            .inner
            .on_hover_text("Le format vidéo doit être accepté par votre lecteur.")
            .clicked()
            && let Some((id, file)) = target
        {
            actions.push(Action::Play(id, file));
        }
        if let Some(block) = block {
            caption(ui, block);
        }
        ui.add_space(8.0);
        caption(ui, "Le PC reste allumé pendant la lecture.");
    }

    /// "Fichier" section; returns what "Lire sur la TV" would play.
    fn file_choice(&mut self, ui: &mut egui::Ui, view: &View<'_>) -> Option<(usize, usize)> {
        section_label(ui, "Fichier");
        if self.filter == Filter::Videos {
            let Some(entry) = view
                .local_videos
                .iter()
                .find(|entry| Some(entry.id) == self.selected_video)
            else {
                caption(
                    ui,
                    "Choisissez une vidéo dans la liste, puis Lire sur la TV.",
                );
                return None;
            };
            clamped_label(ui, semibold(&entry.video.title, 15.0).color(INK), 2);
            let size = torrent::size(entry.video.size as f64);
            caption(ui, format!("{size} · fichier terminé"));
            return Some((library::LOCAL_TORRENT_ID, entry.id));
        }
        let Some(row) = self.selected_row(view) else {
            // Only reached in Partage with nothing listed (Downloads returns before this block).
            caption(ui, "Aucun torrent terminé à lire pour l’instant.");
            return None;
        };
        clamped_label(ui, semibold(&row.name, 15.0).color(INK), 2);
        if row.files.is_empty() {
            caption(
                ui,
                if row.finished {
                    "Aucun fichier audio ou vidéo disponible. Si la vérification est en cours, attendez sa fin."
                } else {
                    "Disponible une fois le téléchargement et la vérification terminés."
                },
            );
            return None;
        }
        let file = row
            .files
            .iter()
            .find(|file| Some(file.index) == self.file)
            .or(row.files.first())?;
        if row.files.len() > 1 {
            egui::ComboBox::from_id_salt("media_choice")
                .width(ui.available_width())
                .icon(combo_chevron)
                .wrap_mode(egui::TextWrapMode::Truncate)
                .selected_text(&file.name)
                .show_ui(ui, |ui| {
                    for file in &row.files {
                        let choice =
                            egui::Button::selectable(self.file == Some(file.index), &file.name)
                                .wrap();
                        if ui.add(choice).clicked() {
                            self.file = Some(file.index);
                        }
                    }
                })
                .response
                .on_hover_text(&file.name);
        } else {
            caption(ui, &file.name);
        }
        let size = torrent::size(file.size as f64);
        caption(ui, format!("{size} · fichier terminé"));
        Some((row.id, file.index))
    }
}

/// "Lecteur" combo and "Actualiser", with the status line always under them.
fn reader_choice(ui: &mut egui::Ui, view: &View<'_>, actions: &mut Vec<Action>) {
    section_label(ui, "Lecteur");
    let selected = view
        .devices
        .iter()
        .find(|device| Some(device.control_url.as_str()) == view.selected_device);
    bottom_row(ui, |ui| {
        if view.scanning {
            // 36 × 36 disabled button holding a 14 px spinner instead of its label.
            let rect = ui
                .add_enabled_ui(false, |ui| secondary_sized(ui, "", egui::vec2(36.0, 36.0)))
                .inner
                .rect;
            let spinner = egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0));
            egui::Spinner::new().size(14.0).paint_at(ui, spinner);
        } else if secondary_button(ui, "Actualiser").clicked() {
            actions.push(Action::Scan);
        }
        egui::ComboBox::from_id_salt("reader_choice")
            .width(ui.available_width())
            .icon(combo_chevron)
            .wrap_mode(egui::TextWrapMode::Truncate)
            .selected_text(selected.map_or("Choisir un lecteur", |device| &device.name))
            .show_ui(ui, |ui| {
                for device in view.devices {
                    let current = Some(device.control_url.as_str()) == view.selected_device;
                    let choice = egui::Button::selectable(current, &device.name).wrap();
                    if ui.add(choice).clicked() {
                        actions.push(Action::ChooseDevice(device.control_url.to_string()));
                    }
                }
            })
            .response
            .on_hover_text(selected.map_or(
                "Choisir la box ou le téléviseur qui lira le fichier".to_owned(),
                |device| device.name.clone(),
            ));
    });
    let (status, color) = if view.scanning {
        ("Recherche sur le réseau…", MUTED)
    } else if selected.is_some() {
        ("Détecté sur le réseau local", MUTED)
    } else if view.devices_error {
        (view.devices_message, ERROR)
    } else {
        ("Allumez votre box ou votre TV, puis actualisez.", MUTED)
    };
    ui.add(egui::Label::new(RichText::new(status).size(13.0).color(color)).wrap());
}

/// "Now playing" card: badge, title, reader and the secondary Pause / Reprendre / Arrêter.
fn now_playing(
    ui: &mut egui::Ui,
    view: &View<'_>,
    casting: &CastingView<'_>,
    actions: &mut Vec<Action>,
) {
    let badge_text = if casting.paused == Some(true) {
        "En pause"
    } else {
        "Lecture envoyée"
    };
    badge(ui, badge_text, ACCENT, TINT);
    clamped_label(ui, semibold(casting.title, 15.0).color(INK), 2);
    caption(ui, format!("Sur {}", casting.renderer));
    ui.add_enabled_ui(!view.busy, |ui| {
        ui.horizontal(|ui| {
            // Both commands stay available while the reader has not reported its state.
            if casting.paused != Some(true) && ui.add(secondary("Pause")).clicked() {
                actions.push(Action::PausePlayback);
            }
            if casting.paused != Some(false) && ui.add(secondary("Reprendre")).clicked() {
                actions.push(Action::ResumePlayback);
            }
            if ui.add(secondary("Arrêter")).clicked() {
                actions.push(Action::StopPlayback);
            }
        });
    });
}
