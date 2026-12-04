//! Isolated graphical fixtures: no torrent session, no discovery, no network actions.
//! Scenes: `downloads`, `sharing`, `peerid`, `small`, `inspector-sheet`, `casting`, `empty`,
//! `add`, `long`, `no-device`, `remove`, `loading`, `error` (see `DESIGN.md`).
use crate::App;
use torrent_box::{
    dlna::Renderer,
    torrent::{MediaFile, Phase, TorrentRow},
};

pub fn configure(app: &mut App) {
    let scene = std::env::var("TORRENT_BOX_PREVIEW").unwrap_or_default();
    app.busy = false;
    let _ = std::fs::create_dir_all(&app.paths.downloads);
    app.message = "Données de démonstration".into();
    app.workspace.preview_scene(&scene);
    let mut finished = row(1, "Voyage dans les Alpes", 1.0, true);
    finished.files = vec![MediaFile {
        index: 2,
        name: "Voyage dans les Alpes.mp4".into(),
        size: finished.total,
    }];
    finished.up_speed = 380_000.0;
    let mut paused = row(3, "Archives de famille — photos et vidéos", 0.28, false);
    paused.phase = Phase::Paused;
    paused.down_speed = 0.0;
    let mut shared_paused = row(4, "Balade au bord de l’océan", 1.0, true);
    shared_paused.phase = Phase::Paused;
    shared_paused.files = vec![MediaFile {
        index: 5,
        name: "Balade.mp4".into(),
        size: shared_paused.total,
    }];
    app.rows = vec![
        finished,
        row(2, "Les paysages de nos régions", 0.47, false),
        paused,
        shared_paused,
    ];
    app.rows[0].identity =
        torrent_box::identity::Identity::from_bytes(&[0x12; 20], b"-rQ9010-DEMO00000000");
    app.rows[0].identity.listen_port = Some(4240);
    app.rows[0].identity.tracker = Some(librqbit_tracker_comms::TrackerIdentity {
        key: 12345678,
        announce_port: 4240,
    });
    app.rows[0].identity.tracker_hosts = vec!["https://tracker.example".into()];
    let renderer = Renderer {
        name: "Décodeur TV · Démonstration".into(),
        ip: std::net::Ipv4Addr::LOCALHOST,
        local_ip: std::net::Ipv4Addr::LOCALHOST,
        control_url: url::Url::parse("http://127.0.0.1:9/preview").expect("static preview URL"),
        service_type: "urn:schemas-upnp-org:service:AVTransport:1".into(),
    };
    app.selected_device = Some(renderer.control_url.to_string());
    app.devices = vec![renderer];
    match scene.as_str() {
        "casting" => {
            app.preview_casting = Some(crate::ui::CastingView {
                title: "Voyage dans les Alpes.mp4",
                renderer: "Décodeur TV · Démonstration",
                paused: Some(false),
                torrent_id: 1,
            });
        }
        "empty" | "add" => app.rows.clear(),
        "loading" => {
            app.rows.clear();
            app.busy = true;
        }
        "error" => {
            app.rows.clear();
            app.error = true;
            app.message = "Impossible d’ouvrir la session de démonstration.".into();
        }
        "no-device" => {
            app.devices.clear();
            app.selected_device = None;
        }
        "long" => {
            app.rows[0].name = "Collection de voyages — paysages des Alpes et promenades en montagne — version longue avec plusieurs fichiers".into();
            app.rows[0].files.push(MediaFile {
                index: 7,
                name: "Promenade dans les Alpes — version longue avec commentaires et paysages.mp4"
                    .into(),
                size: 123_000_000,
            });
        }
        _ => {}
    }
}

fn row(id: usize, name: &str, progress: f32, finished: bool) -> TorrentRow {
    let total = 2_560_000_000;
    TorrentRow {
        id,
        name: name.into(),
        progress,
        finished,
        downloaded: (total as f64 * progress as f64) as u64,
        total,
        down_speed: if finished { 0.0 } else { 8_320_000.0 },
        up_speed: 0.0,
        phase: Phase::Active,
        files: Vec::new(),
        identity: torrent_box::identity::Identity::default(),
        uploaded: 0,
        folder: std::path::PathBuf::from("Téléchargements/TorrentBox").join(name),
    }
}
