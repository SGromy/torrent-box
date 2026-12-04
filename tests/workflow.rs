use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, ListenerOptions, Session, SessionOptions,
    SessionPersistenceConfig,
};
use std::{sync::Arc, time::Duration};
use torrent_box::{media, torrent};

fn offline_options() -> SessionOptions {
    SessionOptions {
        dht: None,
        disable_trackers: true,
        disable_local_service_discovery: true,
        ..Default::default()
    }
}

async fn wait_complete(torrent: &librqbit::ManagedTorrent) {
    tokio::time::timeout(Duration::from_secs(30), torrent.wait_until_completed())
        .await
        .expect("download deadline")
        .expect("download completes");
}

/// Real BitTorrent traffic between two loopback peers, no trackers/public DHT.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn download_verify_pause_restore_and_keep_files() {
    let seed_dir = tempfile::tempdir().unwrap();
    let download_dir = tempfile::tempdir().unwrap();
    let state_dir = tempfile::tempdir().unwrap();
    let name = "film de test & accents été.mp4";
    let source = seed_dir.path().join(name);
    let content: Vec<u8> = (0..512 * 1024)
        .map(|i| ((i * 31 + i / 127) % 251) as u8)
        .collect();
    tokio::fs::write(&source, &content).await.unwrap();
    let created = librqbit::create_torrent(
        &source,
        CreateTorrentOptions {
            piece_length: Some(16384),
            ..Default::default()
        },
        &librqbit::spawn_utils::BlockingSpawner::new(2),
    )
    .await
    .unwrap();
    let torrent_bytes = created.as_bytes().unwrap();
    let seed = Session::new_with_opts(
        seed_dir.path().into(),
        SessionOptions {
            listen: Some(ListenerOptions {
                listen_addr: "127.0.0.1:0".parse().unwrap(),
                ..Default::default()
            }),
            ..offline_options()
        },
    )
    .await
    .unwrap();
    let seed_handle = seed
        .add_torrent(
            AddTorrent::from_bytes(torrent_bytes.clone()),
            Some(AddTorrentOptions {
                overwrite: true,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    wait_complete(&seed_handle).await;

    let persistent_options = || SessionOptions {
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(state_dir.path().into()),
        }),
        ..offline_options()
    };
    let download = Session::new_with_opts(download_dir.path().into(), persistent_options())
        .await
        .unwrap();
    // Paused first: an incomplete file must never be eligible for network playback.
    let handle = download
        .add_torrent(
            AddTorrent::from_bytes(torrent_bytes.clone()),
            Some(AddTorrentOptions {
                initial_peers: Some(vec![seed.listen_addr().unwrap()]),
                paused: true,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    assert!(
        torrent::completed_file(&download, handle.id(), 0)
            .await
            .is_err()
    );
    tokio::time::timeout(Duration::from_secs(10), handle.wait_until_initialized())
        .await
        .unwrap()
        .unwrap();
    assert!(!torrent::rows(&download)[0].finished);
    download.unpause(&handle).await.unwrap();
    wait_complete(&handle).await;
    assert_eq!(
        tokio::fs::read(download_dir.path().join(name))
            .await
            .unwrap(),
        content
    );
    let rows = torrent::rows(&download);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].progress, 1.0);
    assert!(rows[0].finished);
    assert_eq!(rows[0].files.len(), 1);
    let (root, path, size) = torrent::completed_file(&download, handle.id(), 0)
        .await
        .unwrap();
    assert_eq!(size as usize, content.len());
    let server = media::MediaServer::start(
        std::net::Ipv4Addr::LOCALHOST,
        "127.0.0.1".parse().unwrap(),
        &root,
        &path,
    )
    .await
    .unwrap();
    let response = reqwest::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(&server.url)
        .send()
        .await
        .unwrap();
    assert_eq!(response.bytes().await.unwrap().as_ref(), &content);
    drop(server);
    download.pause(&handle).await.unwrap();
    assert!(torrent::rows(&download)[0].paused());
    assert!(torrent::rows(&download)[0].finished);
    download.stop().await;
    drop(handle);
    drop(download);
    let restored = Session::new_with_opts(download_dir.path().into(), persistent_options())
        .await
        .unwrap();
    let restored_handle =
        restored.with_torrents(|items| Arc::clone(items.next().expect("persisted torrent").1));
    tokio::time::timeout(
        Duration::from_secs(10),
        restored_handle.wait_until_initialized(),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(restored_handle.stats().finished);
    assert!(torrent::rows(&restored)[0].paused());
    assert!(torrent::rows(&restored)[0].finished);
    assert_eq!(tokio::fs::read(&path).await.unwrap(), content);
    restored
        .delete(
            librqbit::api::TorrentIdOrHash::Id(restored_handle.id()),
            false,
        )
        .await
        .unwrap();
    assert!(torrent::rows(&restored).is_empty());
    assert!(path.exists(), "remove must preserve downloaded file");
    restored.stop().await;
    seed.stop().await;
}

#[tokio::test]
async fn rejects_invalid_inputs_without_registering_torrents() {
    let dir = tempfile::tempdir().unwrap();
    let session = Session::new_with_opts(dir.path().into(), offline_options())
        .await
        .unwrap();
    assert!(
        torrent::add_magnet(&session, "https://example.com/file.torrent".into(), None)
            .await
            .is_err()
    );
    assert!(
        torrent::add_magnet(&session, "magnet:?dn=missing-hash".into(), None)
            .await
            .is_err()
    );
    let file = dir.path().join("broken.torrent");
    tokio::fs::write(&file, b"not a torrent").await.unwrap();
    assert!(torrent::add_file(&session, &file, None).await.is_err());
    for name in [
        "../escape.mp4",
        "..\\escape.mp4",
        "C:\\escape.mp4",
        "/escape.mp4",
    ] {
        let mut bytes = format!(
            "d4:infod6:lengthi1e4:name{}:{}12:piece lengthi16384e6:pieces20:",
            name.len(),
            name
        )
        .into_bytes();
        bytes.extend_from_slice(&[0; 20]);
        bytes.extend_from_slice(b"ee");
        tokio::fs::write(&file, bytes).await.unwrap();
        assert!(
            torrent::add_file(&session, &file, None).await.is_err(),
            "unsafe filename accepted: {name}"
        );
    }
    assert!(torrent::rows(&session).is_empty());
    session.stop().await;
}

/// Compare diagnostics with a real HTTP announce sent to a synthetic loopback tracker.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn peerid_matches_tracker_announce_and_expires_when_stopped() {
    use axum::{Router, extract::OriginalUri, routing::get};
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("diagnostic.mp4");
    tokio::fs::write(&path, vec![42_u8; 32768]).await.unwrap();
    let created = librqbit::create_torrent(
        &path,
        CreateTorrentOptions::default(),
        &librqbit::spawn_utils::BlockingSpawner::new(2),
    )
    .await
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tracker_addr = listener.local_addr().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(16);
    let app = Router::new().route(
        "/announce",
        get(move |OriginalUri(uri): OriginalUri| {
            let tx = tx.clone();
            async move {
                let _ = tx.send(uri.query().unwrap_or_default().to_owned()).await;
                b"d8:intervali3600e5:peers0:e".to_vec()
            }
        }),
    );
    let tracker_task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let session = Session::new_with_opts(
        folder.path().into(),
        SessionOptions {
            disable_trackers: false,
            listen: Some(ListenerOptions {
                listen_addr: "127.0.0.1:0".parse().unwrap(),
                ..Default::default()
            }),
            ..offline_options()
        },
    )
    .await
    .unwrap();
    let handle = session
        .add_torrent(
            AddTorrent::from_bytes(created.as_bytes().unwrap()),
            Some(AddTorrentOptions {
                overwrite: true,
                trackers: Some(vec![format!("http://{tracker_addr}/announce")]),
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    wait_complete(&handle).await;
    let query = tokio::time::timeout(Duration::from_secs(10), rx.recv())
        .await
        .unwrap()
        .unwrap();
    let fields: std::collections::HashMap<_, _> = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .collect();
    let rows = torrent::rows(&session);
    let identity = &rows[0].identity;
    let tracker = identity.tracker.as_ref().expect("active tracker identity");
    assert!(tracker.key == fields["key"].parse::<u32>().unwrap());
    assert_eq!(
        tracker.announce_port,
        fields["port"].parse::<u16>().unwrap()
    );
    assert_eq!(
        urlencoding::decode_binary(fields["peer_id"].as_bytes()).as_ref(),
        &handle.shared().peer_id.0
    );
    assert_eq!(
        urlencoding::decode_binary(identity.peer_url.as_bytes()).as_ref(),
        &handle.shared().peer_id.0
    );
    assert_eq!(identity.info_hash, handle.info_hash().as_string());
    assert_eq!(
        identity.listen_port,
        session.listen_addr().map(|addr| addr.port())
    );
    assert!(
        librqbit_tracker_comms::tracker_identity(&[0; 20], &handle.shared().peer_id.0).is_none()
    );
    assert!(librqbit_tracker_comms::tracker_identity(&handle.info_hash().0, &[0; 20]).is_none());
    session.pause(&handle).await.unwrap();
    assert!(torrent::rows(&session)[0].identity.tracker.is_none());
    session.unpause(&handle).await.unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let query = rx.recv().await.expect("tracker active");
            let fields: std::collections::HashMap<_, _> = query
                .split('&')
                .filter_map(|part| part.split_once('='))
                .collect();
            if let Some(active) = torrent::rows(&session)[0].identity.tracker.as_ref()
                && fields.get("key").and_then(|key| key.parse::<u32>().ok()) == Some(active.key)
            {
                break;
            }
        }
    })
    .await
    .expect("resumed identity matches the new announce");
    let hash = handle.info_hash().0;
    let peer = handle.shared().peer_id.0;
    session.stop().await;
    drop(handle);
    drop(session);
    tokio::time::timeout(Duration::from_secs(10), async {
        while librqbit_tracker_comms::tracker_identity(&hash, &peer).is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("diagnostics must not keep tracker state alive");
    tracker_task.abort();
}

async fn torrent_file(source: &std::path::Path, folder: &std::path::Path) -> std::path::PathBuf {
    let created = librqbit::create_torrent(
        source,
        CreateTorrentOptions {
            piece_length: Some(16384),
            ..Default::default()
        },
        &librqbit::spawn_utils::BlockingSpawner::new(2),
    )
    .await
    .unwrap();
    let file = folder.join(format!("{}.torrent", uuid::Uuid::new_v4()));
    tokio::fs::write(&file, created.as_bytes().unwrap())
        .await
        .unwrap();
    file
}

/// A chosen folder keeps librqbit's layout, and adding the same torrent twice is reported.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chosen_destination_keeps_layout_and_reports_duplicates() {
    let source = tempfile::tempdir().unwrap();
    let album = source.path().join("Album été");
    std::fs::create_dir(&album).unwrap();
    std::fs::write(album.join("a.mp4"), vec![1_u8; 40_000]).unwrap();
    std::fs::write(album.join("b.mp4"), vec![2_u8; 40_000]).unwrap();
    let single = source.path().join("film.mp4");
    std::fs::write(&single, vec![3_u8; 40_000]).unwrap();
    let album_file = torrent_file(&album, source.path()).await;
    let single_file = torrent_file(&single, source.path()).await;

    let downloads = tempfile::tempdir().unwrap();
    let chosen = tempfile::tempdir().unwrap();
    let session = Session::new_with_opts(downloads.path().into(), offline_options())
        .await
        .unwrap();
    let missing = chosen.path().join("débranché");
    let error = torrent::add_file(&session, &album_file, Some(&missing))
        .await
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Dossier de destination introuvable")
    );
    let added = torrent::add_file(&session, &album_file, Some(chosen.path()))
        .await
        .unwrap();
    assert_eq!(
        added,
        Some(torrent::rows(&session)[0].identity.info_hash.clone())
    );
    assert!(
        torrent::add_file(&session, &album_file, Some(chosen.path()))
            .await
            .unwrap()
            .is_none(),
        "a duplicate is not added again"
    );
    assert!(
        torrent::add_file(&session, &single_file, Some(chosen.path()))
            .await
            .unwrap()
            .is_some()
    );
    let folders: Vec<_> = torrent::rows(&session)
        .into_iter()
        .map(|row| row.folder)
        .collect();
    assert_eq!(
        folders,
        [chosen.path().join("Album été"), chosen.path().to_owned()]
    );
    session.stop().await;
}

/// Permanent deletion erases the torrent's files and folder, never its neighbours.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn permanent_deletion_erases_only_the_torrent_files() {
    let source = tempfile::tempdir().unwrap();
    let album = source.path().join("Album");
    std::fs::create_dir(&album).unwrap();
    std::fs::write(album.join("a.mp4"), vec![1_u8; 40_000]).unwrap();
    std::fs::write(album.join("b.mp4"), vec![2_u8; 40_000]).unwrap();
    let file = torrent_file(&album, source.path()).await;

    let downloads = tempfile::tempdir().unwrap();
    let neighbour = downloads.path().join("autre film.mp4");
    std::fs::write(&neighbour, b"garder").unwrap();
    let session = Session::new_with_opts(downloads.path().into(), offline_options())
        .await
        .unwrap();
    torrent::add_file(&session, &file, None).await.unwrap();
    let row = &torrent::rows(&session)[0];
    let (id, folder) = (row.id, row.folder.clone());
    // Data as if it had been downloaded.
    tokio::fs::create_dir_all(&folder).await.unwrap();
    for name in ["a.mp4", "b.mp4"] {
        tokio::fs::write(folder.join(name), vec![0_u8; 40_000])
            .await
            .unwrap();
    }

    let left = torrent::delete(&session, id).await.unwrap();
    assert!(left.is_empty(), "every torrent file is erased: {left:?}");
    assert!(!folder.exists(), "the emptied torrent folder is removed");
    assert!(neighbour.exists(), "other files are kept");
    assert!(
        file.exists(),
        "the .torrent is erased by the application, not here"
    );
    assert!(torrent::rows(&session).is_empty());

    // A single-file torrent's folder is the chosen destination itself: it must survive.
    let single = source.path().join("film.mp4");
    std::fs::write(&single, vec![3_u8; 40_000]).unwrap();
    let single_file = torrent_file(&single, source.path()).await;
    let chosen = tempfile::tempdir().unwrap();
    torrent::add_file(&session, &single_file, Some(chosen.path()))
        .await
        .unwrap();
    let id = torrent::rows(&session)[0].id;
    tokio::fs::write(chosen.path().join("film.mp4"), vec![0_u8; 40_000])
        .await
        .unwrap();
    assert!(torrent::delete(&session, id).await.unwrap().is_empty());
    assert!(!chosen.path().join("film.mp4").exists());
    assert!(chosen.path().is_dir(), "the chosen destination is kept");
    session.stop().await;
}
