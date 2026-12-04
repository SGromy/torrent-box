//! Android remote: commands from the phone and the state it displays.
use crate::{App, Event, ui};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use torrent_box::{library, media, remote};

impl App {
    pub(crate) fn remote_ready(
        &mut self,
        result: std::result::Result<remote::RemoteServer, String>,
    ) {
        self.remote_starting = false;
        match result {
            Ok(server) => {
                self.remote_message = format!("Télécommande active sur {}", server.address);
                if std::fs::write(
                    self.paths.state.join("remote-enabled"),
                    server.address.ip().to_string(),
                )
                .is_err()
                {
                    self.remote_message
                        .push_str(" · réactivation manuelle nécessaire au prochain démarrage");
                }
                self.remote = Some(server);
            }
            Err(error) => {
                self.remote_message = error;
            }
        }
    }

    pub(crate) fn restore_remote(&mut self) {
        let saved =
            std::fs::read_to_string(self.paths.state.join("remote-enabled")).unwrap_or_default();
        if saved.trim() == "disabled" {
            return;
        }
        let ip = saved
            .trim()
            .parse()
            .ok()
            .filter(|ip| self.addresses.contains(ip))
            .or_else(remote::preferred_address);
        if let Some(ip) = ip {
            self.start_remote(ip, false);
        }
    }

    pub(crate) fn start_remote(&mut self, ip: std::net::Ipv4Addr, reset: bool) {
        if self.remote_starting || self.preview {
            return;
        }
        self.remote = None;
        self.remote_starting = true;
        self.remote_message = "Activation de la télécommande…".into();
        let folder = self.paths.state.clone();
        let commands = self.remote_tx.clone();
        let tx = self.tx.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let result = remote::RemoteServer::start(ip, remote::PORT, &folder, reset, commands)
                .await
                .map_err(|error| error.to_string());
            let _ = tx.send(Event::RemoteReady(result));
        }));
    }

    pub(crate) fn handle_remote(&mut self) {
        let mut handled = false;
        while let Ok(request) = self.remote_rx.try_recv() {
            handled = true;
            if request.reply.is_closed() {
                continue;
            }
            let result = if self.remote.is_none()
                || !request.active.load(std::sync::atomic::Ordering::SeqCst)
            {
                Err("La télécommande a été désactivée.")
            } else if self.busy || self.session.is_none() {
                Err("Une opération est en cours sur le PC.")
            } else {
                self.remote_command(request.command)
            };
            let _ = request.reply.send(result);
        }
        // The list costs one string per video: rebuild it once a second, or right after a command.
        let due = handled
            || self
                .published
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(1));
        if let Some(server) = &self.remote {
            if !server.is_running() {
                self.remote_message =
                    "La télécommande s’est arrêtée. Réactivez-la pour réessayer.".into();
            }
            if due {
                server.publish(self.snapshot());
                self.published = Some(Instant::now());
            }
        }
    }

    fn remote_command(&mut self, command: remote::Command) -> Result<(), &'static str> {
        match command {
            remote::Command::Scan if self.scanning => Err("Une recherche est déjà en cours."),
            remote::Command::Scan => {
                self.scan();
                Ok(())
            }
            remote::Command::Play(play) => {
                let reader = self
                    .devices
                    .iter()
                    .find(|reader| remote::reader_id(reader) == play.reader_id);
                let local = play.torrent_id == library::LOCAL_TORRENT_ID
                    && self
                        .library
                        .entries
                        .iter()
                        .any(|entry| entry.id == play.file_index);
                let finished = self.rows.iter().any(|row| {
                    row.id == play.torrent_id
                        && row.finished
                        && row.files.iter().any(|file| {
                            file.index == play.file_index && media::is_video(Path::new(&file.name))
                        })
                });
                if !local && !finished {
                    Err("Cette vidéo n’est plus disponible. Actualisez la liste.")
                } else if let Some(reader) = reader {
                    self.selected_device = Some(reader.control_url.to_string());
                    self.play(play.torrent_id, play.file_index);
                    Ok(())
                } else {
                    Err("Lecteur introuvable. Relancez la recherche.")
                }
            }
            remote::Command::Control(_) if self.casting.is_none() => Err("Aucune lecture active."),
            remote::Command::Control(control) => {
                self.dispatch(match control {
                    remote::Control::Pause => ui::Action::PausePlayback,
                    remote::Control::Resume => ui::Action::ResumePlayback,
                    remote::Control::Stop => ui::Action::StopPlayback,
                });
                Ok(())
            }
        }
    }

    fn snapshot(&self) -> remote::Snapshot {
        let torrent_films = self.rows.iter().filter(|row| row.finished).flat_map(|row| {
            row.files
                .iter()
                .filter(|file| media::is_video(Path::new(&file.name)))
                .map(|file| remote::Film::new(row.id, file.index, &file.name, file.size))
        });
        let local_films = self.library.entries.iter().map(|entry| {
            remote::Film::new(
                library::LOCAL_TORRENT_ID,
                entry.id,
                &entry.video.title,
                entry.video.size,
            )
        });
        remote::Snapshot {
            ready: self.session.is_some(),
            busy: self.busy,
            scanning: self.scanning,
            message: self.message.clone(),
            error: self.error,
            films: torrent_films.chain(local_films).collect(),
            readers: self
                .devices
                .iter()
                .map(|reader| remote::Reader {
                    id: remote::reader_id(reader),
                    name: reader.name.clone(),
                })
                .collect(),
            playing: self.casting.as_ref().map(|casting| remote::Playing {
                title: casting.title.clone(),
                reader: casting.renderer.name.clone(),
                paused: casting.watch.paused,
            }),
        }
    }
}
