//! Local videos use opaque IDs, never paths supplied by the remote control.
use anyhow::{Context, Result, ensure};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::SystemTime,
};

// Reserved namespace, representable by the existing Android Long protocol.
pub const LOCAL_TORRENT_ID: usize = u32::MAX as usize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Video {
    pub path: PathBuf,
    pub title: String,
    pub size: u64,
    modified: SystemTime,
}

#[derive(Clone)]
pub struct Entry {
    pub id: usize,
    pub video: Video,
}

#[derive(Default)]
pub struct Library {
    pub entries: Vec<Entry>,
    previous: HashMap<PathBuf, Video>,
    ids: HashMap<PathBuf, usize>,
}

impl Library {
    /// Require two unchanged observations; changing or removed files disappear immediately.
    pub fn update(&mut self, videos: Vec<Video>) {
        self.entries.clear();
        let mut used: HashSet<usize> = self.ids.values().copied().collect();
        for video in &videos {
            if self.previous.get(&video.path) != Some(video) {
                continue;
            }
            let id = *self.ids.entry(video.path.clone()).or_insert_with(|| {
                loop {
                    let candidate = (uuid::Uuid::new_v4().as_u128() & 0x7fff_ffff) as usize;
                    if used.insert(candidate) {
                        break candidate;
                    }
                }
            });
            self.entries.push(Entry {
                id,
                video: video.clone(),
            });
        }
        self.entries
            .sort_by_cached_key(|entry| entry.video.title.to_lowercase());
        self.previous = videos
            .into_iter()
            .map(|video| (video.path.clone(), video))
            .collect();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.previous.clear();
    }
}

fn key(path: &Path) -> PathBuf {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    #[cfg(windows)]
    let path = PathBuf::from(path.to_string_lossy().to_lowercase());
    path
}

fn redirected(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes junctions as well as symlinks.
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Bounded recursive scan. Managed torrent files (including incomplete ones) are excluded.
pub fn scan(root: &Path, excluded: &[PathBuf]) -> Result<Vec<Video>> {
    let root = std::fs::canonicalize(root).context("Dossier vidéo introuvable")?;
    let excluded: HashSet<_> = excluded.iter().map(|path| key(path)).collect();
    let mut pending = vec![(root.clone(), 0)];
    let mut result = Vec::new();
    let mut visited = 0;
    // An entry that vanishes or cannot be read mid-scan is skipped, never fatal to the whole list.
    while let Some((folder, depth)) = pending.pop() {
        // Never list anything that resolves outside the root, nor too deep.
        if depth > 32 || !std::fs::canonicalize(&folder).is_ok_and(|real| real.starts_with(&root)) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries {
            visited += 1;
            ensure!(
                visited <= 50_000,
                "Le dossier vidéo contient plus de 50 000 éléments"
            );
            let Ok(entry) = entry else {
                continue;
            };
            let path = entry.path();
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if redirected(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                pending.push((path, depth + 1));
                continue;
            }
            // Cheap checks first: `key` canonicalizes, a system call per file.
            if !metadata.is_file()
                || metadata.len() == 0
                || !crate::media::is_video(&path)
                || excluded.contains(&key(&path))
                || !std::fs::canonicalize(&path).is_ok_and(|real| real.starts_with(&root))
            {
                continue;
            }
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            result.push(Video {
                title: path.strip_prefix(&root)?.to_string_lossy().into_owned(),
                path,
                size: metadata.len(),
                modified,
            });
        }
    }
    Ok(result)
}

pub async fn resolve(
    root: &Path,
    video: &Video,
    excluded: &[PathBuf],
) -> Result<(PathBuf, PathBuf, u64)> {
    let path = crate::media::checked_path(root, &video.path).await?;
    ensure!(
        !excluded.iter().any(|other| key(other) == key(&path)),
        "Ce fichier est maintenant géré par un torrent. Actualisez la liste."
    );
    let metadata = tokio::fs::metadata(&path).await?;
    ensure!(
        metadata.len() == video.size && metadata.modified()? == video.modified,
        "Le fichier a changé ou est en cours de copie. Attendez l’actualisation de la bibliothèque."
    );
    ensure!(crate::media::is_video(&path), "Format vidéo non reconnu");
    Ok((root.to_owned(), path, video.size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stable_videos_only_no_duplicates_and_revalidate_before_playback() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Famille");
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("été.MP4");
        std::fs::write(&path, b"video").unwrap();
        let managed = root.path().join("incomplet.mkv");
        std::fs::write(&managed, b"partial").unwrap();
        std::fs::write(root.path().join("film.mp4.part"), b"partial").unwrap();
        std::fs::write(root.path().join("audio.mp3"), b"audio").unwrap();
        let excluded = vec![managed];
        let mut library = Library::default();
        library.update(scan(root.path(), &excluded).unwrap());
        assert!(library.entries.is_empty());
        library.update(scan(root.path(), &excluded).unwrap());
        assert_eq!(library.entries.len(), 1);
        let entry = library.entries[0].clone();
        assert!(resolve(root.path(), &entry.video, &excluded).await.is_ok());
        assert!(
            resolve(root.path(), &entry.video, std::slice::from_ref(&path))
                .await
                .is_err()
        );
        library.update(scan(root.path(), &excluded).unwrap());
        assert_eq!(library.entries[0].id, entry.id);
        std::fs::write(&path, b"changed video").unwrap();
        assert!(resolve(root.path(), &entry.video, &excluded).await.is_err());
        library.update(scan(root.path(), &excluded).unwrap());
        assert!(library.entries.is_empty());
        library.update(scan(root.path(), &excluded).unwrap());
        assert_eq!(library.entries.len(), 1);
        std::fs::remove_file(&path).unwrap();
        library.update(scan(root.path(), &excluded).unwrap());
        assert!(library.entries.is_empty());
        assert!(resolve(root.path(), &entry.video, &excluded).await.is_err());
    }

    #[tokio::test]
    async fn outside_root_is_never_playable() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("private.mp4"), b"video").unwrap();
        let video = scan(outside.path(), &[]).unwrap().remove(0);
        assert!(resolve(root.path(), &video, &[]).await.is_err());
    }
}
