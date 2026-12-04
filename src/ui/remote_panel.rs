use super::{Action, sheet, sheet_body_height, theme::*};
use eframe::egui;
use std::net::Ipv4Addr;

pub struct RemoteView<'a> {
    pub addresses: Vec<Ipv4Addr>,
    pub starting: bool,
    pub running: bool,
    pub active_ip: Option<Ipv4Addr>,
    pub pairing: Option<&'a str>,
    pub message: &'a str,
}

#[derive(Default)]
pub struct RemotePanel {
    pub open: bool,
    ip: Option<Ipv4Addr>,
    reveal: bool,
    reset: bool,
}

impl RemotePanel {
    pub fn show(&mut self, ctx: &egui::Context, view: &RemoteView<'_>, actions: &mut Vec<Action>) {
        if !self.open {
            self.reveal = false;
            return;
        }
        if !view
            .addresses
            .contains(&self.ip.unwrap_or(Ipv4Addr::UNSPECIFIED))
        {
            self.ip = view.addresses.first().copied();
        }
        if view.running {
            self.ip = view.active_ip;
        }
        let width = 510.0_f32.min(ctx.content_rect().width() - 70.0);
        let response = sheet(ctx, "android_remote", width, |ui| {
            egui::ScrollArea::vertical()
                .max_height(sheet_body_height(ctx))
                .show(ui, |ui| self.content(ui, view, actions));
            ui.horizontal(|ui| {
                if !view.running
                    && !view.starting
                    && ui
                        .add_enabled_ui(self.ip.is_some(), |ui| {
                            secondary_button(ui, "Réinitialiser l’association…")
                        })
                        .inner
                        .clicked()
                {
                    self.reset = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(secondary("Fermer")).clicked() {
                        self.open = false;
                        self.reveal = false;
                    }
                });
            });
        });
        if response.should_close() {
            self.open = false;
            self.reveal = false;
        }
    }

    fn content(&mut self, ui: &mut egui::Ui, view: &RemoteView<'_>, actions: &mut Vec<Action>) {
        ui.heading("Télécommande Android");
        ui.label(
            "Retrouvez vos vidéos et lancez leur lecture depuis votre téléphone, sur le même Wi-Fi.",
        );
        if !view.message.is_empty() {
            ui.label(view.message);
        }
        ui.add_enabled_ui(!view.starting && !view.running, |ui| {
            let current = self
                .ip
                .map_or("Aucune adresse locale".into(), |ip| ip.to_string());
            egui::ComboBox::from_id_salt("remote_ip")
                .selected_text(current)
                .icon(combo_chevron)
                .show_ui(ui, |ui| {
                    for ip in &view.addresses {
                        ui.selectable_value(&mut self.ip, Some(*ip), ip.to_string());
                    }
                });
            if ui
                .add_enabled_ui(self.ip.is_some(), |ui| {
                    primary(ui, "Activer la télécommande")
                })
                .inner
                .clicked()
                && let Some(ip) = self.ip
            {
                actions.push(Action::StartRemote(ip, false));
            }
        });
        if view.starting {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label("Activation…");
            });
        }
        if view.running {
            self.running(ui, view, actions);
        }
        if self.reset && !view.starting {
            ui.label("Les téléphones se reconnecteront automatiquement sur ce réseau.");
            ui.horizontal(|ui| {
                if primary(ui, "Renouveler").clicked()
                    && let Some(ip) = self.ip
                {
                    actions.push(Action::StartRemote(ip, true));
                    self.reset = false;
                    self.reveal = true;
                }
                if ui.add(secondary("Annuler")).clicked() {
                    self.reset = false;
                }
            });
        }
        caption(
            ui,
            "Gardez Torrent Box ouvert sur le PC. Si Windows affiche une demande de pare-feu, autorisez votre réseau privé.",
        );
    }

    fn running(&mut self, ui: &mut egui::Ui, view: &RemoteView<'_>, actions: &mut Vec<Action>) {
        caption(
            ui,
            "Ouvrez la télécommande : les appareils de ce réseau local accèdent automatiquement aux vidéos.",
        );
        if !self.reveal && ui.add(secondary("Utiliser un QR code (secours)")).clicked() {
            self.reveal = true;
        }
        if self.reveal
            && let Some(pairing) = view.pairing
        {
            ui.label(semibold(
                "Scannez ce QR code dans l’application Android",
                15.0,
            ));
            match qrcode::QrCode::new(pairing.as_bytes()) {
                Ok(qr) => draw_qr(ui, &qr),
                Err(_) => {
                    ui.label("Utilisez le code à copier pour cette association.");
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui.add(secondary("Copier le code d’association")).clicked() {
                    ui.ctx().copy_text(pairing.into());
                }
                if ui.add(secondary("Masquer le code")).clicked() {
                    self.reveal = false;
                }
            });
            caption(
                ui,
                "Ce code donne accès à la télécommande. Gardez-le pour votre téléphone.",
            );
        }
        ui.horizontal_wrapped(|ui| {
            if ui.add(secondary("Désactiver")).clicked() {
                actions.push(Action::StopRemote);
                self.reveal = false;
            }
            if ui.add(secondary("Renouveler la connexion…")).clicked() {
                self.reset = true;
            }
        });
    }
}

fn draw_qr(ui: &mut egui::Ui, qr: &qrcode::QrCode) {
    let modules = qr.width();
    let size = 240.0_f32.min(ui.available_width());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
    // Four light modules of quiet zone on each side.
    let step = size / (modules + 8) as f32;
    for y in 0..modules {
        for x in 0..modules {
            if qr[(x, y)] == qrcode::Color::Dark {
                let min = rect.min + egui::vec2((x + 4) as f32 * step, (y + 4) as f32 * step);
                let module = egui::Rect::from_min_size(min, egui::vec2(step, step));
                painter.rect_filled(module, 0.0, egui::Color32::BLACK);
            }
        }
    }
}
