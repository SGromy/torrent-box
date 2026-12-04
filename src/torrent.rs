use anyhow::{Context, Result, bail, ensure};
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ListenerMode, ListenerOptions,
    ManagedTorrent, Session, SessionOptions, SessionPersistenceConfig, TorrentStatsState,
};
use std::{
    net::Ipv6Addr,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::io::AsyncReadExt;

#[derive(Clone)]
pub struct MediaFile {
    pub index: usize,
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Checking,
    Error,
    Paused,
    Active,
}

pub struct TorrentRow {
    pub id: usize,
    pub name: String,
    pub progress: f32,
    pub finished: bool,
    pub downloaded: u64,
    pub total: u64,
    pub down_speed: f64,
    pub up_speed: f64,
    pub phase: Phase,
    pub files: Vec<MediaFile>,
    pub identity: crate::identity::Identity,
    pub uploaded: u64,
    pub folder: PathBuf,
}

impl TorrentRow {
    /// Errors are resumed like a pause.
    pub fn paused(&self) -> bool {
        matches!(self.phase, Phase::Paused | Phase::Error)
    }

    pub fn can_pause(&self) -> bool {
        self.phase != Phase::Checking
    }

    pub fn status(&self) -> &'static str {
        match (self.phase, self.finished) {
            (Phase::Checking, _) => "Vérification des fichiers…",
            (Phase::Error, _) => "Erreur — vérifiez le disque et réessayez",
            (Phase::Paused, true) => "Terminé · partage en pause",
            (Phase::Paused, false) => "En pause",
            (Phase::Active, true) => "Terminé · en partage",
            (Phase::Active, false) => "Téléchargement",
        }
    }

    /// Remaining time at the current speed, while downloading.
    pub fn eta(&self) -> Option<String> {
        (self.phase == Phase::Active && !self.finished && self.down_speed >= 1.0)
            .then(|| duration(self.total.saturating_sub(self.downloaded) as f64 / self.down_speed))
    }
}

/// `port` is where other peers connect to us: without it, sharing barely happens.
pub async fn start(downloads: PathBuf, state: PathBuf, port: u16) -> Result<Arc<Session>> {
    tokio::fs::create_dir_all(&downloads)
        .await
        .context("Impossible de créer le dossier de téléchargement")?;
    tokio::fs::create_dir_all(&state)
        .await
        .context("Impossible de créer le dossier de session")?;
    let options = |port: u16| SessionOptions {
        dht: Some(librqbit::DhtSessionConfig {
            persistence: Some(librqbit::dht::DhtPersistenceConfig {
                config_filename: Some(state.join("dht.json")),
                ..Default::default()
            }),
            ..Default::default()
        }),
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(state.clone()),
        }),
        // IPv4 and IPv6 peers, over TCP and uTP (UDP, same port): uTP reaches peers that
        // prefer it or that TCP cannot. librqbit keeps TCP alone if the UDP port is unavailable.
        listen: Some(ListenerOptions {
            mode: ListenerMode::TcpAndUtp,
            listen_addr: (Ipv6Addr::UNSPECIFIED, port).into(),
            ..Default::default()
        }),
        // Recheck pieces on restart, including after a crash or external file change.
        fastresume: false,
        client_name_and_version: Some(format!("TorrentBox/{}", env!("CARGO_PKG_VERSION"))),
        ..Default::default()
    };
    match Session::new_with_opts(downloads.clone(), options(port)).await {
        Ok(session) => Ok(session),
        // The usual port may be taken by another program: a free one still lets peers in.
        Err(_) if port != 0 => Session::new_with_opts(downloads, options(0))
            .await
            .context("Impossible de démarrer ou restaurer la session torrent"),
        Err(error) => Err(error).context("Impossible de démarrer ou restaurer la session torrent"),
    }
}

async fn check_folder(folder: Option<&Path>) -> Result<()> {
    if let Some(folder) = folder {
        ensure!(
            tokio::fs::metadata(folder)
                .await
                .is_ok_and(|metadata| metadata.is_dir()),
            "Dossier de destination introuvable : {}",
            folder.display()
        );
    }
    Ok(())
}

/// The info-hash of the new torrent, `None` when it is already in the list.
/// `folder: None` keeps the session default.
async fn add(
    session: &Arc<Session>,
    source: AddTorrent<'_>,
    folder: Option<&Path>,
) -> Result<Option<String>> {
    let (source, options) = match folder {
        None => (source, None),
        Some(folder) => {
            // List first: librqbit validates file names and computes its usual layout.
            let listing = AddTorrentOptions {
                list_only: true,
                ..Default::default()
            };
            let AddTorrentResponse::ListOnly(listed) =
                session.add_torrent(source, Some(listing)).await?
            else {
                bail!("Réponse inattendue du moteur torrent");
            };
            // Multi-file torrents keep their own sub-folder, as in the default destination.
            let folder = if listed.info.iter_file_details().count() > 1 {
                folder.join(listed.output_folder.file_name().unwrap_or_default())
            } else {
                folder.to_owned()
            };
            let options = AddTorrentOptions {
                output_folder: Some(folder.to_string_lossy().into_owned()),
                only_files: listed.only_files,
                initial_peers: Some(listed.seen_peers),
                ..Default::default()
            };
            (AddTorrent::from_bytes(listed.torrent_bytes), Some(options))
        }
    };
    Ok(match session.add_torrent(source, options).await? {
        AddTorrentResponse::Added(_, torrent) => Some(torrent.info_hash().as_string()),
        _ => None,
    })
}

pub async fn add_file(
    session: &Arc<Session>,
    path: &Path,
    folder: Option<&Path>,
) -> Result<Option<String>> {
    const LIMIT: u64 = 32 * 1024 * 1024;
    check_folder(folder).await?;
    let file = tokio::fs::File::open(path)
        .await
        .context("Impossible de lire le fichier torrent")?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .await
        .context("Lecture du fichier torrent impossible")?;
    ensure!(
        bytes.len() as u64 <= LIMIT,
        "Le fichier .torrent dépasse 32 Mio"
    );
    add(session, AddTorrent::from_bytes(bytes), folder)
        .await
        .context("Impossible d’ajouter ce torrent : fichier invalide, accès refusé ou fichiers déjà présents")
}

/// Syntax only, so the add dialog can refuse a wrong link before closing.
pub fn check_magnet(magnet: &str) -> Result<()> {
    ensure!(magnet.len() <= 16384, "Lien magnet trop long");
    let url = url::Url::parse(magnet.trim()).context("Lien magnet invalide")?;
    ensure!(
        url.scheme() == "magnet",
        "Collez un lien commençant par magnet:"
    );
    ensure!(
        url.query_pairs()
            .any(|(key, value)| key == "xt" && value.starts_with("urn:btih:")),
        "Ce lien ne contient pas d’identifiant BitTorrent v1"
    );
    Ok(())
}

pub async fn add_magnet(
    session: &Arc<Session>,
    magnet: String,
    folder: Option<&Path>,
) -> Result<Option<String>> {
    check_magnet(&magnet)?;
    check_folder(folder).await?;
    tokio::time::timeout(
        std::time::Duration::from_secs(90),
        add(
            session,
            AddTorrent::from_url(magnet.trim().to_owned()),
            folder,
        ),
    )
    .await
    .context("Aucune métadonnée reçue en 90 secondes. Vérifiez le réseau et réessayez.")?
    .context("Impossible d’ajouter ce lien magnet")
}

/// Removes a torrent and erases its downloaded files from the disk.
/// Returns the files still present afterwards, e.g. kept open by another program.
pub async fn delete(session: &Arc<Session>, id: usize) -> Result<Vec<PathBuf>> {
    let torrent = handle(session, id)?;
    let files: Vec<PathBuf> = torrent
        .metadata
        .load()
        .as_ref()
        .map(|meta| {
            meta.file_infos
                .iter()
                .map(|file| torrent.output_folder().join(&file.relative_filename))
                .collect()
        })
        .unwrap_or_default();
    // A single-file torrent's folder is the user's destination itself, which librqbit
    // removes once emptied: recreate it, so later additions to that folder still work.
    let destination = (files.len() == 1).then(|| torrent.output_folder().to_owned());
    session
        .delete(librqbit::api::TorrentIdOrHash::Id(id), true)
        .await
        .context("Torrent retiré, mais ses fichiers n’ont pas pu être supprimés")?;
    if let Some(destination) = destination {
        tokio::fs::create_dir_all(&destination).await.context(
            "Fichiers supprimés, mais le dossier de destination n’a pas pu être conservé",
        )?;
    }
    // librqbit only logs the files it could not erase: check them.
    let mut left = Vec::new();
    for file in files {
        if tokio::fs::try_exists(&file).await.unwrap_or(true) {
            left.push(file);
        }
    }
    Ok(left)
}

pub fn handle(session: &Session, id: usize) -> Result<Arc<ManagedTorrent>> {
    session
        .with_torrents(|torrents| {
            for (key, torrent) in torrents {
                if key == id {
                    return Some(torrent.clone());
                }
            }
            None
        })
        .context("Torrent introuvable")
}

pub fn rows(session: &Session) -> Vec<TorrentRow> {
    let mut rows = session.with_torrents(|torrents| {
        torrents
            .map(|(id, torrent)| {
                let stats = torrent.stats();
                let phase = match stats.state {
                    TorrentStatsState::Initializing { .. } => Phase::Checking,
                    TorrentStatsState::Error => Phase::Error,
                    TorrentStatsState::Paused => Phase::Paused,
                    TorrentStatsState::Live => Phase::Active,
                };
                let files = if stats.finished
                    && matches!(
                        stats.state,
                        TorrentStatsState::Live | TorrentStatsState::Paused
                    ) {
                    torrent
                        .metadata
                        .load()
                        .as_ref()
                        .map(|meta| {
                            meta.file_infos
                                .iter()
                                .enumerate()
                                .filter(|(_, file)| {
                                    crate::media::media_type(&file.relative_filename).is_some()
                                })
                                .map(|(index, file)| MediaFile {
                                    index,
                                    name: file.relative_filename.to_string_lossy().into_owned(),
                                    size: file.len,
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                TorrentRow {
                    id,
                    name: torrent
                        .name()
                        .unwrap_or_else(|| "Récupération des informations…".into()),
                    progress: if stats.total_bytes == 0 {
                        0.0
                    } else {
                        (stats.progress_bytes as f64 / stats.total_bytes as f64).clamp(0.0, 1.0)
                            as f32
                    },
                    finished: stats.finished,
                    downloaded: stats.progress_bytes,
                    total: stats.total_bytes,
                    down_speed: stats
                        .live
                        .as_ref()
                        .map_or(0.0, |s| s.download_speed.mbps * 1024.0 * 1024.0),
                    up_speed: stats
                        .live
                        .as_ref()
                        .map_or(0.0, |s| s.upload_speed.mbps * 1024.0 * 1024.0),
                    phase,
                    files,
                    identity: crate::identity::Identity::read(session, torrent, stats.state),
                    uploaded: stats.uploaded_bytes,
                    folder: torrent.output_folder().to_owned(),
                }
            })
            .collect::<Vec<_>>()
    });
    rows.sort_by_key(|row| row.id);
    rows
}

/// Exclude every managed file from the independent folder library, regardless of completion.
/// Fail closed while metadata is unavailable, so partial torrent files cannot bypass verification.
pub fn managed_paths(session: &Session) -> Option<Vec<PathBuf>> {
    session.with_torrents(|torrents| {
        let mut paths = Vec::new();
        for (_, torrent) in torrents {
            let metadata = torrent.metadata.load();
            let metadata = metadata.as_ref()?;
            paths.extend(
                metadata
                    .file_infos
                    .iter()
                    .map(|file| torrent.output_folder().join(&file.relative_filename)),
            );
        }
        Some(paths)
    })
}

/// Resolve only by a managed torrent/file ID; never accept a network-provided path.
pub async fn completed_file(
    session: &Session,
    id: usize,
    index: usize,
) -> Result<(PathBuf, PathBuf, u64)> {
    let torrent = handle(session, id)?;
    let stats = torrent.stats();
    ensure!(
        stats.finished
            && matches!(
                stats.state,
                TorrentStatsState::Live | TorrentStatsState::Paused
            ),
        "Attendez la fin du téléchargement et de sa vérification"
    );
    let metadata = torrent.metadata.load();
    let file = metadata
        .as_ref()
        .and_then(|m| m.file_infos.get(index))
        .context("Fichier introuvable")?;
    ensure!(
        crate::media::media_type(&file.relative_filename).is_some(),
        "Ce fichier n’est pas un média reconnu"
    );
    let root = torrent.output_folder().to_owned();
    let path = crate::media::checked_path(&root, &root.join(&file.relative_filename)).await?;
    ensure!(
        tokio::fs::metadata(&path).await?.len() == file.len,
        "La taille du fichier a changé : relancez sa vérification"
    );
    Ok((root, path, file.len))
}

/// Same base-1024 units as Windows Explorer, with a French decimal comma.
pub fn size(bytes: f64) -> String {
    const K: f64 = 1024.0;
    let text = if bytes >= K * K * K {
        format!("{:.2} Go", bytes / (K * K * K))
    } else if bytes >= K * K {
        format!("{:.1} Mo", bytes / (K * K))
    } else if bytes >= K {
        format!("{:.0} Ko", bytes / K)
    } else {
        format!("{bytes:.0} o")
    };
    text.replace('.', ",")
}

pub fn duration(seconds: f64) -> String {
    let minutes = (seconds / 60.0).ceil() as u64;
    match minutes {
        0..=1 => "moins d’une minute".into(),
        2..=59 => format!("{minutes} min"),
        60..=2879 => format!("{} h {:02}", minutes / 60, minutes % 60),
        _ => format!("{} jours", minutes / 1440),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_explorer_units() {
        assert_eq!(size(1.4 * 1024.0 * 1024.0 * 1024.0), "1,40 Go");
        assert_eq!(size(12.5 * 1024.0 * 1024.0), "12,5 Mo");
        assert_eq!(size(2048.0), "2 Ko");
        assert_eq!(size(512.0), "512 o");
    }

    #[test]
    fn durations_are_rounded_up() {
        assert_eq!(duration(20.0), "moins d’une minute");
        assert_eq!(duration(61.0), "2 min");
        assert_eq!(duration(3.0 * 3600.0 + 5.0 * 60.0), "3 h 05");
        assert_eq!(duration(3.0 * 86400.0), "3 jours");
    }
}
