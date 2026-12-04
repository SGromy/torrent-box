//! TV playback: start, replace, follow the reader's state, keep the PC awake.
use crate::{App, Event};
use anyhow::{Context, Result};
use std::time::{Duration, Instant};
use torrent_box::{
    dlna::{self, Renderer},
    library,
    media::MediaServer,
    torrent,
};

const POLL: Duration = Duration::from_secs(5);
/// About 30 seconds without an answer from a reader that used to answer.
const MAX_FAILURES: u8 = 6;

pub struct Casting {
    pub renderer: Renderer,
    server: MediaServer,
    pub title: String,
    /// `library::LOCAL_TORRENT_ID` for a folder video.
    pub torrent_id: usize,
    pub watch: Watch,
}

impl Casting {
    /// The media URL is unique per playback, so it also identifies poll results.
    pub fn url(&self) -> &str {
        &self.server.url
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Finished,
    Unreachable,
}

/// What the reader reports through GetTransportInfo.
#[derive(Default)]
pub struct Watch {
    pub paused: Option<bool>,
    started: bool,
    answered: bool,
    unsupported: bool,
    failures: u8,
    polling: bool,
    polled: Option<Instant>,
}

impl Watch {
    fn due(&self) -> bool {
        !self.unsupported && !self.polling && self.polled.is_none_or(|at| at.elapsed() >= POLL)
    }

    fn start_poll(&mut self) {
        self.polling = true;
        self.polled = Some(Instant::now());
    }

    /// Returns why playback ended, if it did.
    pub fn observe(&mut self, state: Result<&str, ()>) -> Option<End> {
        self.polling = false;
        match state {
            Ok(state) => {
                self.answered = true;
                self.failures = 0;
                match state {
                    "PLAYING" => {
                        self.started = true;
                        self.paused = Some(false);
                    }
                    "PAUSED_PLAYBACK" => {
                        self.started = true;
                        self.paused = Some(true);
                    }
                    // Some readers report STOPPED before starting: wait for a real start.
                    "STOPPED" | "NO_MEDIA_PRESENT" if self.started => return Some(End::Finished),
                    _ => {}
                }
            }
            Err(()) => {
                // Readers may refuse the first polls while loading the stream.
                self.failures += 1;
                if self.failures >= MAX_FAILURES && self.answered {
                    return Some(End::Unreachable);
                }
                // A reader that never answers cannot be followed; keep its stream open.
                self.unsupported = self.failures >= MAX_FAILURES;
            }
        }
        None
    }

    /// Shown at once after a command; only for readers whose polls will correct it.
    pub fn assume_paused(&mut self, paused: bool) {
        if self.answered {
            self.paused = Some(paused);
        }
    }
}

impl App {
    pub(crate) fn scan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.scanned = Some(Instant::now());
        self.devices_message = "Recherche de lecteurs sur le réseau local…".into();
        self.devices_error = false;
        let tx = self.tx.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let _ = tx.send(Event::Devices(
                dlna::discover().await.map_err(|e| e.to_string()),
            ));
        }));
    }

    pub(crate) fn devices_found(&mut self, result: std::result::Result<dlna::Discovery, String>) {
        self.scanning = false;
        match result {
            Ok(result) => {
                self.devices = result.devices;
                if !self
                    .devices
                    .iter()
                    .any(|d| Some(d.control_url.as_str()) == self.selected_device.as_deref())
                {
                    self.selected_device = self.devices.first().map(|d| d.control_url.to_string());
                }
                self.devices_message = if self.devices.is_empty() {
                    "Aucun lecteur trouvé. Allumez le décodeur ou la TV sur le même réseau que le PC : la recherche reprend toute seule.".into()
                } else {
                    format!("{} lecteur(s) trouvé(s).", self.devices.len())
                };
                if !result.warnings.is_empty() {
                    self.devices_message.push_str(
                        " Certains appareils ou interfaces n'ont pas répondu correctement.",
                    );
                }
                self.devices_error = false;
            }
            Err(error) => {
                self.devices_message = error;
                self.devices_error = true;
            }
        }
    }

    /// Starts a playback. A current one is stopped first, so a new video can always be chosen.
    pub(crate) fn play(&mut self, id: usize, file_index: usize) {
        let Some(session) = self.session.clone() else {
            return;
        };
        let Some(renderer) = self
            .devices
            .iter()
            .find(|d| Some(d.control_url.as_str()) == self.selected_device.as_deref())
            .cloned()
        else {
            return;
        };
        self.busy = true;
        self.error = false;
        self.message = format!("Envoi de la lecture à {}…", renderer.name);
        let tx = self.tx.clone();
        let local = (id == library::LOCAL_TORRENT_ID).then(|| {
            self.library
                .entries
                .iter()
                .find(|entry| entry.id == file_index)
                .map(|entry| entry.video.clone())
        });
        let downloads = self.paths.downloads.clone();
        let previous = self.casting.take();
        self.tasks.push(self.runtime.spawn(async move {
            let mut previous = previous;
            let result: Result<Casting> = async {
                let (root, path, size) = if let Some(local) = local {
                    let video = local.context("Vidéo du dossier introuvable")?;
                    let excluded = torrent::managed_paths(&session)
                        .context("Attendez la récupération des informations des torrents")?;
                    library::resolve(&downloads, &video, &excluded).await?
                } else {
                    torrent::completed_file(&session, id, file_index).await?
                };
                let mime = torrent_box::media::media_type(&path).context("Format non reconnu")?;
                let title = path
                    .file_name()
                    .context("Nom de fichier absent")?
                    .to_string_lossy()
                    .into_owned();
                let server =
                    MediaServer::start(renderer.local_ip, renderer.ip.into(), &root, &path).await?;
                // Stop the current film only once the new file is ready; dropping it revokes its URL.
                if let Some(previous) = previous.take() {
                    let _ = previous.renderer.stop().await;
                }
                renderer.play(&server.url, &title, mime, size).await?;
                Ok(Casting {
                    renderer,
                    server,
                    title,
                    torrent_id: id,
                    watch: Watch::default(),
                })
            }
            .await;
            let result = result.map_err(|error| (error.to_string(), previous));
            let _ = tx.send(Event::Casting(result));
        }));
    }

    pub(crate) fn poll_playback(&mut self) {
        if self.busy {
            return;
        }
        let Some(casting) = &mut self.casting else {
            return;
        };
        if !casting.watch.due() {
            return;
        }
        casting.watch.start_poll();
        let renderer = casting.renderer.clone();
        let url = casting.url().to_owned();
        let tx = self.tx.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let state = renderer.transport_state().await.map_err(|e| e.to_string());
            let _ = tx.send(Event::Transport(url, state));
        }));
    }

    pub(crate) fn on_transport(&mut self, url: &str, state: Result<String, String>) {
        let Some(casting) = self.casting.as_mut().filter(|casting| casting.url() == url) else {
            return; // Result of a playback that has since been replaced or stopped.
        };
        let Some(end) = casting.watch.observe(state.as_deref().map_err(drop)) else {
            return;
        };
        let name = &casting.renderer.name;
        self.message = match end {
            End::Finished => format!("Lecture terminée sur {name}. L’accès au fichier est fermé."),
            End::Unreachable => {
                format!("{name} ne répond plus : lecture arrêtée et accès au fichier fermé.")
            }
        };
        self.error = end == End::Unreachable;
        self.casting = None;
    }

    /// Called from the background thread only: the execution state belongs to that thread.
    pub(crate) fn keep_awake(&mut self) {
        let awake = self.casting.is_some();
        if awake != self.awake {
            self.awake = awake;
            keep_awake(awake);
        }
    }
}

/// Nobody touches the PC while watching TV, so Windows would otherwise sleep mid-film.
#[cfg(windows)]
fn keep_awake(on: bool) {
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };
    let flags = if on { ES_SYSTEM_REQUIRED } else { 0 };
    // SAFETY: plain flags, no pointers.
    unsafe {
        SetThreadExecutionState(ES_CONTINUOUS | flags);
    }
}

#[cfg(not(windows))]
fn keep_awake(_: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_ends_only_after_a_real_start() {
        let mut watch = Watch::default();
        assert_eq!(watch.observe(Ok("STOPPED")), None, "not started yet");
        assert_eq!(watch.observe(Ok("PAUSED_PLAYBACK")), None);
        assert_eq!(watch.paused, Some(true));
        assert_eq!(watch.observe(Ok("PLAYING")), None);
        assert_eq!(watch.paused, Some(false));
        assert_eq!(watch.observe(Ok("STOPPED")), Some(End::Finished));
    }

    #[test]
    fn silent_readers_are_not_followed_and_lost_readers_end_playback() {
        let mut silent = Watch::default();
        for _ in 1..MAX_FAILURES {
            assert_eq!(silent.observe(Err(())), None);
        }
        assert!(silent.due(), "early refusals while loading are tolerated");
        assert_eq!(silent.observe(Err(())), None);
        assert!(
            !silent.due(),
            "readers without GetTransportInfo are not polled"
        );
        silent.assume_paused(true);
        assert_eq!(
            silent.paused, None,
            "both buttons stay for unfollowed readers"
        );

        let mut lost = Watch::default();
        lost.observe(Ok("PLAYING"));
        for _ in 1..MAX_FAILURES {
            assert_eq!(lost.observe(Err(())), None);
        }
        assert_eq!(lost.observe(Err(())), Some(End::Unreachable));
    }
}
