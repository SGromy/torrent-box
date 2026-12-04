#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::{Context, Result};
use eframe::egui;

mod bridge;
mod desktop;
mod manage;
mod playback;
#[cfg(feature = "ui-capture")]
mod preview;
mod sharing;
mod ui;
use librqbit::Session;
use std::{
    fs::File,
    net::Ipv4Addr,
    path::PathBuf,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use tokio::runtime::Runtime;
use torrent_box::{
    dlna::{self, Renderer},
    library, remote, torrent,
};

struct Paths {
    downloads: PathBuf,
    state: PathBuf,
    _lock: File,
}

impl Paths {
    fn new() -> Result<Self> {
        #[cfg(feature = "ui-capture")]
        if std::env::var_os("TORRENT_BOX_PREVIEW").is_some() {
            let root =
                std::env::temp_dir().join(format!("torrentbox-preview-{}", std::process::id()));
            return Self::at(root.join("downloads"), root.join("state"));
        }
        let project = directories::ProjectDirs::from("fr", "TorrentBox", "TorrentBox")
            .context("Dossier utilisateur introuvable")?;
        let state = project.data_local_dir().to_owned();
        let user = directories::UserDirs::new().context("Dossier utilisateur introuvable")?;
        let downloads = user
            .download_dir()
            .unwrap_or(user.home_dir())
            .join("TorrentBox");
        Self::at(downloads, state)
    }

    fn at(downloads: PathBuf, state: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&state)
            .context("Impossible de créer le dossier de l'application")?;
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(state.join("application.lock"))?;
        fs2::FileExt::try_lock_exclusive(&lock)
            .context("Torrent Box est déjà ouvert. Rouvrez-le avec son icône près de l’horloge. Pour le redémarrer, choisissez Quitter Torrent Box dans le menu de cette icône.")?;
        Ok(Self {
            downloads,
            state,
            _lock: lock,
        })
    }

    /// Last folder chosen for new torrents, if it still exists.
    fn saved_destination(&self) -> PathBuf {
        std::fs::read_to_string(self.state.join("destination"))
            .map(|saved| PathBuf::from(saved.trim()))
            .ok()
            // Kept even when missing (unplugged drive): adding then says so instead of
            // silently saving elsewhere.
            .unwrap_or_else(|| self.downloads.clone())
    }
}

enum Event {
    Library(std::result::Result<Vec<library::Video>, String>),
    Ready(std::result::Result<Arc<Session>, String>),
    Done(std::result::Result<String, String>),
    Added(std::result::Result<manage::Added, String>),
    Picked(Vec<PathBuf>),
    Destination(Option<PathBuf>),
    Devices(std::result::Result<dlna::Discovery, String>),
    /// On failure, the playback that was running before, if it was not stopped.
    Casting(std::result::Result<playback::Casting, (String, Option<playback::Casting>)>),
    Transport(String, std::result::Result<String, String>),
    Stopped(std::result::Result<String, String>),
    RemoteReady(std::result::Result<remote::RemoteServer, String>),
}

struct App {
    runtime: Runtime,
    paths: Paths,
    session: Option<Arc<Session>>,
    tx: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
    workspace: ui::Workspace,
    remote: Option<remote::RemoteServer>,
    remote_starting: bool,
    remote_message: String,
    remote_tx: tokio::sync::mpsc::Sender<remote::RemoteRequest>,
    remote_rx: tokio::sync::mpsc::Receiver<remote::RemoteRequest>,
    addresses: Vec<Ipv4Addr>,
    preview: bool,
    quit_requested: bool,
    rows: Vec<torrent::TorrentRow>,
    library: library::Library,
    library_scanning: bool,
    library_refreshed: Option<Instant>,
    library_message: String,
    refreshed: Instant,
    devices: Vec<Renderer>,
    devices_message: String,
    devices_error: bool,
    selected_device: Option<String>,
    casting: Option<playback::Casting>,
    awake: bool,
    /// Adding never blocks other actions: a magnet can wait 90 seconds for its metadata.
    adding: Vec<tokio::task::AbortHandle>,
    picking: bool,
    destination: PathBuf,
    sources: torrent_box::sources::Sources,
    published: Option<Instant>,
    /// Router mapping of the listening port, while UPnP is enabled.
    upnp: Option<tokio::task::JoinHandle<()>>,
    upnp_enabled: bool,
    busy: bool,
    scanning: bool,
    scanned: Option<Instant>,
    message: String,
    error: bool,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    #[cfg(feature = "ui-capture")]
    capture_requested: bool,
    /// "casting" preview scene: a playback shown without a media server or a reader.
    #[cfg(feature = "ui-capture")]
    preview_casting: Option<ui::CastingView<'static>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, paths: Paths, runtime: Runtime) -> Self {
        ui::install(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let upnp_enabled = paths.state.join("upnp").exists();
        #[cfg(feature = "ui-capture")]
        let preview = std::env::var_os("TORRENT_BOX_PREVIEW").is_some();
        #[cfg(not(feature = "ui-capture"))]
        let preview = false;
        let (remote_tx, remote_rx) = tokio::sync::mpsc::channel(8);
        let destination = paths.saved_destination();
        let sources = torrent_box::sources::Sources::load(paths.state.join("torrent-sources.json"));
        let mut app = Self {
            runtime,
            paths,
            session: None,
            tx,
            rx,
            workspace: ui::Workspace::default(),
            remote: None,
            remote_starting: false,
            remote_message: String::new(),
            remote_tx,
            remote_rx,
            addresses: remote::local_addresses(),
            preview,
            quit_requested: false,
            rows: Vec::new(),
            library: library::Library::default(),
            library_scanning: false,
            library_refreshed: None,
            library_message: "Recherche des vidéos du dossier…".into(),
            refreshed: Instant::now(),
            devices: Vec::new(),
            devices_message: String::new(),
            devices_error: false,
            selected_device: None,
            casting: None,
            awake: false,
            adding: Vec::new(),
            picking: false,
            destination,
            sources,
            published: None,
            upnp: None,
            upnp_enabled,
            busy: true,
            scanning: false,
            scanned: None,
            message: "Ouverture de la session…".into(),
            error: false,
            tasks: Vec::new(),
            #[cfg(feature = "ui-capture")]
            capture_requested: false,
            #[cfg(feature = "ui-capture")]
            preview_casting: None,
        };
        #[cfg(feature = "ui-capture")]
        if preview {
            preview::configure(&mut app);
        }
        if !preview {
            app.open_session();
        }
        app
    }

    /// Opens the torrent session in the background; `Event::Ready` reports the outcome.
    /// Used at launch and by « Réessayer » after a failure.
    fn open_session(&mut self) {
        self.busy = true;
        self.error = false;
        self.message = "Ouverture de la session…".into();
        let downloads = self.paths.downloads.clone();
        let state = self.paths.state.join("session");
        let port = sharing::saved_port(&self.paths.state);
        let tx = self.tx.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let result = torrent::start(downloads, state, port)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(Event::Ready(result));
        }));
    }

    fn report(&mut self, result: std::result::Result<String, String>) {
        self.busy = false;
        self.error = result.is_err();
        self.message = result.unwrap_or_else(|error| error);
        self.refreshed = Instant::now() - Duration::from_secs(2);
    }

    fn job(&mut self, future: impl std::future::Future<Output = Result<String>> + Send + 'static) {
        self.busy = true;
        self.error = false;
        self.message = "Opération en cours…".into();
        let tx = self.tx.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let _ = tx.send(Event::Done(future.await.map_err(|e| e.to_string())));
        }));
    }

    fn read_events(&mut self) {
        let mut index = 0;
        while index < self.tasks.len() {
            if self.tasks[index].is_finished() {
                let task = self.tasks.swap_remove(index);
                if self.runtime.block_on(task).is_err() {
                    self.scanning = false;
                    self.picking = false;
                    self.report(Err(
                        "Une opération a été interrompue. Vous pouvez réessayer.".into(),
                    ));
                }
            } else {
                index += 1;
            }
        }
        self.adding.retain(|task| !task.is_finished());
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Library(result) => {
                    self.library_scanning = false;
                    match result {
                        Ok(videos) => {
                            self.library.update(videos);
                            self.library_message = "Actualisation automatique · les nouveaux fichiers apparaissent après deux contrôles stables.".into();
                        }
                        // The last good list stays: playback re-validates each file anyway.
                        Err(error) => self.library_message = error,
                    }
                }
                Event::RemoteReady(result) => self.remote_ready(result),
                Event::Ready(result) => match result {
                    Ok(session) => {
                        self.session = Some(session);
                        self.report(Ok("Bibliothèque prête.".into()));
                        self.scan();
                        self.restore_remote();
                        self.apply_upnp();
                    }
                    Err(error) => self.report(Err(error)),
                },
                Event::Done(result) => self.report(result),
                Event::Added(result) => self.added(result),
                Event::Picked(files) => {
                    self.picking = false;
                    self.add_files(files);
                }
                Event::Destination(folder) => {
                    self.picking = false;
                    if let Some(folder) = folder {
                        self.set_destination(folder);
                    }
                }
                Event::Devices(result) => self.devices_found(result),
                Event::Casting(result) => match result {
                    Ok(casting) => {
                        self.report(Ok(format!("Commande de lecture acceptée par {}. Vérifiez l’image sur votre téléviseur.", casting.renderer.name)));
                        self.casting = Some(casting);
                    }
                    Err((error, previous)) => {
                        // The current film keeps playing when the new one could not be prepared.
                        if previous.is_some() {
                            self.casting = previous;
                        }
                        self.report(Err(error));
                    }
                },
                Event::Transport(url, state) => self.on_transport(&url, state),
                Event::Stopped(result) => {
                    self.casting = None;
                    self.report(result);
                }
            }
        }
    }

    fn dispatch(&mut self, action: ui::Action) {
        use ui::Action;
        if let Action::ChooseDevice(device) = action {
            self.selected_device = Some(device);
            return;
        }
        if self.preview {
            return;
        }
        match action {
            Action::Quit => {
                self.quit_requested = true;
            }
            Action::ChooseDevice(_) => unreachable!(),
            Action::StartRemote(ip, reset) => self.start_remote(ip, reset),
            Action::StopRemote => {
                self.remote = None;
                self.remote_message = "Télécommande désactivée.".into();
                let path = self.paths.state.join("remote-enabled");
                if std::fs::write(path, "disabled").is_err() {
                    self.remote_message =
                        "Arrêt effectué, mais impossible d’enregistrer la désactivation.".into();
                }
            }
            Action::OpenFolder(folder) => {
                if let Err(error) = open_folder(&folder) {
                    self.message = error.to_string();
                    self.error = true;
                }
            }
            Action::Scan => self.scan(),
            Action::PickTorrent => self.pick(false),
            Action::PickDestination => self.pick(true),
            Action::ResetDestination => self.set_destination(self.paths.downloads.clone()),
            Action::SetUpnp(enabled) => self.set_upnp(enabled),
            Action::AddMagnet(magnet) => self.add_magnet(magnet),
            Action::RetrySession => {
                if self.session.is_none() {
                    self.open_session();
                }
            }
            _ if self.busy => {}
            Action::Toggle(id, resume) => {
                if let Some(session) = self.session.clone() {
                    self.job(async move {
                        let handle = torrent::handle(&session, id)?;
                        if resume {
                            session
                                .unpause(&handle)
                                .await
                                .context("Impossible de reprendre le torrent")?;
                        } else {
                            session
                                .pause(&handle)
                                .await
                                .context("Impossible de mettre le torrent en pause")?;
                        }
                        Ok("État du torrent mis à jour.".into())
                    });
                }
            }
            Action::Forget(id, erase) => self.remove(id, erase),
            Action::Play(id, index) => self.play(id, index),
            Action::PausePlayback | Action::ResumePlayback => {
                if let Some(casting) = &mut self.casting {
                    let renderer = casting.renderer.clone();
                    let pause = matches!(action, Action::PausePlayback);
                    casting.watch.assume_paused(pause);
                    self.job(async move {
                        if pause {
                            renderer.pause().await?;
                        } else {
                            renderer.resume().await?;
                        }
                        Ok("Commande de lecture acceptée.".into())
                    });
                }
            }
            Action::StopPlayback => {
                if let Some(casting) = &self.casting {
                    let renderer = casting.renderer.clone();
                    let tx = self.tx.clone();
                    self.busy = true;
                    self.tasks.push(self.runtime.spawn(async move {
                        let result = renderer
                            .stop()
                            .await
                            .map(|_| "Lecture arrêtée et accès au fichier fermé.".into())
                            .map_err(|_| {
                                "Le lecteur ne répond pas ; l’accès au fichier a été fermé.".into()
                            });
                        let _ = tx.send(Event::Stopped(result));
                    }));
                }
            }
        }
    }
}

impl App {
    /// Runs independently from window visibility and repaint events.
    fn tick(&mut self) {
        self.read_events();
        if self.refreshed.elapsed() >= Duration::from_secs(1) {
            if let Some(session) = &self.session {
                self.rows = torrent::rows(session);
            }
            self.addresses = remote::local_addresses();
            self.refreshed = Instant::now();
        }
        self.handle_remote();
        self.poll_playback();
        self.keep_awake();
        if self.session.is_some()
            && !self.preview
            && !self.scanning
            && self.devices.is_empty()
            && self
                .scanned
                .is_some_and(|at| at.elapsed() >= Duration::from_secs(30))
        {
            self.scan();
        }
        self.refresh_library();
    }

    fn refresh_library(&mut self) {
        // Scan often only while someone looks at the list, on the PC or on a phone.
        let watched = self.workspace.showing_videos()
            || self.remote.as_ref().is_some_and(|server| server.in_use());
        let interval = Duration::from_secs(if watched { 5 } else { 60 });
        if self.preview
            || self.library_scanning
            || self
                .library_refreshed
                .is_some_and(|at| at.elapsed() < interval)
        {
            return;
        }
        let Some(session) = &self.session else {
            return;
        };
        if let Some(excluded) = torrent::managed_paths(session) {
            let root = self.paths.downloads.clone();
            let tx = self.tx.clone();
            self.library_scanning = true;
            self.library_refreshed = Some(Instant::now());
            self.tasks.push(self.runtime.spawn(async move {
                let result =
                    tokio::task::spawn_blocking(move || library::scan(&root, &excluded)).await;
                let result = match result {
                    Ok(result) => result.map_err(|error| error.to_string()),
                    Err(_) => Err("La recherche des vidéos a été interrompue.".into()),
                };
                let _ = tx.send(Event::Library(result));
            }));
        } else {
            self.library.clear();
            self.library_message = "Attente des informations des torrents…".into();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(250));
        #[cfg(feature = "ui-capture")]
        if let Ok(path) = std::env::var("TORRENT_BOX_CAPTURE_TO") {
            if (self.session.is_some() || self.preview)
                && !self.capture_requested
                && ctx.cumulative_pass_nr() > 10
            {
                self.capture_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            for event in ctx.input(|input| input.events.clone()) {
                if let egui::Event::Screenshot {
                    image: screenshot, ..
                } = event
                {
                    if let Err(error) = image::save_buffer(
                        &path,
                        screenshot.as_raw(),
                        screenshot.width() as u32,
                        screenshot.height() as u32,
                        image::ColorType::Rgba8,
                    ) {
                        eprintln!("Échec de la capture de validation : {error}");
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect()
        });
        self.add_files(dropped);

        let casting = self.casting.as_ref().map(|cast| ui::CastingView {
            title: &cast.title,
            renderer: &cast.renderer.name,
            paused: cast.watch.paused,
            torrent_id: cast.torrent_id,
        });
        #[cfg(feature = "ui-capture")]
        let casting = casting.or_else(|| self.preview_casting.clone());
        let actions = self.workspace.show(
            ctx,
            ui::View {
                rows: &self.rows,
                local_videos: &self.library.entries,
                library_message: &self.library_message,
                devices: &self.devices,
                devices_message: &self.devices_message,
                devices_error: self.devices_error,
                selected_device: self.selected_device.as_deref(),
                casting,
                busy: self.busy,
                adding: !self.adding.is_empty(),
                picking: self.picking,
                scanning: self.scanning,
                ready: self.session.is_some() || (self.preview && !self.busy && !self.error),
                message: &self.message,
                error: self.error,
                downloads: &self.paths.downloads,
                destination: &self.destination,
                sources: &self.sources,
                listen_port: self.listen_port(),
                upnp: self.upnp_enabled,
                preview: self.preview,
                remote: Some(ui::RemoteView {
                    addresses: self.addresses.clone(),
                    starting: self.remote_starting,
                    active_ip: self
                        .remote
                        .as_ref()
                        .and_then(|server| match server.address.ip() {
                            std::net::IpAddr::V4(ip) => Some(ip),
                            _ => None,
                        }),
                    running: self
                        .remote
                        .as_ref()
                        .is_some_and(|server| server.is_running()),
                    pairing: self.remote.as_ref().map(|server| server.pairing.as_str()),
                    message: &self.remote_message,
                }),
            },
        );
        for action in actions {
            self.dispatch(action);
        }
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for task in self.tasks.drain(..) {
            task.abort();
        }
        self.remote = None;
        self.casting = None;
        if let Some(upnp) = self.upnp.take() {
            upnp.abort();
        }
        if let Some(session) = &self.session {
            self.runtime.block_on(session.stop());
        }
    }
}

fn open_folder(path: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(path).context("Impossible d'ouvrir le dossier")?;
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .context("Impossible d'ouvrir l'Explorateur")?;
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .context("Impossible d'ouvrir le dossier")?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .context("Impossible d'ouvrir le dossier")?;
    Ok(())
}

fn run() -> Result<()> {
    let paths = Paths::new()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("Impossible de démarrer l'application")?;
    let dimensions = [1280.0, 820.0];
    #[cfg(feature = "ui-capture")]
    let dimensions = if std::env::var("TORRENT_BOX_PREVIEW")
        .is_ok_and(|scene| matches!(scene.as_str(), "small" | "inspector-sheet"))
    {
        [760.0, 650.0]
    } else {
        dimensions
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(dimensions)
            .with_min_inner_size([760.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Torrent Box",
        options,
        Box::new(move |cc| {
            Ok(Box::new(desktop::Desktop::new(
                cc,
                App::new(cc, paths, runtime),
            )?))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Impossible d'ouvrir la fenêtre : {e}"))
}

fn main() {
    if let Err(error) = run() {
        rfd::MessageDialog::new()
            .set_title("Torrent Box")
            .set_description(error.to_string())
            .set_level(rfd::MessageLevel::Error)
            .show();
        std::process::exit(1);
    }
}
