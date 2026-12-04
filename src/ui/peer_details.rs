//! "Avancé" tab of the inspector: PeerID, tracker key, ports and trackers.
use super::theme::*;
use eframe::egui::{self, RichText};
use torrent_box::torrent::TorrentRow;

pub fn show(ui: &mut egui::Ui, row: &TorrentRow, show_key: &mut bool) {
    let identity = &row.identity;
    ui.label(semibold("Informations PeerID", 15.0));
    caption(ui, "Identité de Torrent Box · moteur librqbit 9.0.1");
    ui.push_id(row.id, |ui| {
        field(ui, "Info-hash", &identity.info_hash);
        field(ui, "Peer ID · texte", &identity.peer_text);
        egui::CollapsingHeader::new("Peer ID · formats hexadécimal et URL")
            .icon(collapsing_chevron)
            .show(ui, |ui| {
                field(ui, "Hexadécimal", &identity.peer_hex);
                field(ui, "Encodage URL", &identity.peer_url);
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(semibold("Clé tracker (KEY)", 15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let toggle = if *show_key { "Masquer" } else { "Afficher" };
                if identity.tracker.is_some() && text_button(ui, toggle).clicked() {
                    *show_key = !*show_key;
                }
            });
        });
        if let Some(tracker) = &identity.tracker {
            if *show_key {
                field(ui, "Décimal · annonce HTTP", &tracker.key.to_string());
                field(ui, "Hexadécimal · entier UDP", &format!("{:08x}", tracker.key));
            } else {
                caption(ui, "•••••••• · valeur disponible pour cette session");
            }
            caption(
                ui,
                format!("Port annoncé aux trackers : {}", tracker.announce_port),
            );
        } else {
            caption(ui, unavailable_key(row));
        }
        caption(
            ui,
            identity.listen_port.map_or_else(
                || "Port d’écoute entrant : non ouvert".into(),
                |port| format!("Port d’écoute entrant : {port}"),
            ),
        );
        if !identity.tracker_hosts.is_empty() {
            let title = format!(
                "Trackers configurés · {} adresse(s) serveur",
                identity.tracker_hosts.len()
            );
            egui::CollapsingHeader::new(title)
                .icon(collapsing_chevron)
                .show(ui, |ui| {
                    for host in &identity.tracker_hosts {
                        ui.label(host);
                    }
                    caption(
                        ui,
                        "Adresses serveur uniquement ; les identifiants privés sont masqués. Cette liste ne confirme pas qu’un tracker répond.",
                    );
                });
        }
        ui.add_space(8.0);
        caption(
            ui,
            "Le Peer ID est commun aux torrents de cette session et change au redémarrage. La clé appartient à l’annonceur du torrent et peut changer après une reprise.",
        );
    });
}

fn unavailable_key(row: &TorrentRow) -> &'static str {
    if row.paused() {
        "Indisponible pendant la pause. Reprenez le partage pour obtenir la clé active."
    } else if row.identity.tracker_hosts.is_empty() {
        "Aucun tracker configuré : aucune clé d’annonce active."
    } else {
        "Annonce non active ou en cours de démarrage. La clé apparaîtra automatiquement."
    }
}

/// Label and "Copier" on one line, the monospace value selectable under them.
fn field(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.push_id(label, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            caption(ui, label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let id = ui.id().with("copied");
                let now = ui.input(|input| input.time);
                let copied = ui
                    .data(|data| data.get_temp::<f64>(id))
                    .is_some_and(|at| now - at < 2.0);
                let text = if copied { "Copié" } else { "Copier" };
                if ui
                    .add_enabled_ui(!value.is_empty(), |ui| text_button(ui, text))
                    .inner
                    .on_hover_text(format!("Copier {label}"))
                    .clicked()
                {
                    ui.ctx().copy_text(value.into());
                    ui.data_mut(|data| data.insert_temp(id, now));
                }
            });
        });
        let value = if value.is_empty() {
            "Indisponible"
        } else {
            value
        };
        ui.add(
            egui::Label::new(RichText::new(value).monospace())
                .wrap()
                .selectable(true),
        );
        ui.add_space(6.0);
    });
}
