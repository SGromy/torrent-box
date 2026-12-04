//! Original `.torrent` files, remembered so that a permanent deletion can erase them too.
use anyhow::{Context, Result};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Info-hash (hexadecimal) → `.torrent` file chosen by the user.
pub struct Sources {
    path: PathBuf,
    files: BTreeMap<String, PathBuf>,
}

impl Sources {
    /// A missing or unreadable list starts empty: only the `.torrent` erasure is lost.
    pub fn load(path: PathBuf) -> Self {
        let files = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path, files }
    }

    pub fn get(&self, info_hash: &str) -> Option<&Path> {
        self.files.get(info_hash).map(PathBuf::as_path)
    }

    pub fn insert(&mut self, info_hash: String, file: PathBuf) -> Result<()> {
        self.files.insert(info_hash, file);
        self.save()
    }

    pub fn remove(&mut self, info_hash: &str) -> Option<PathBuf> {
        let file = self.files.remove(info_hash)?;
        // A failed save only leaves a stale entry, harmless: `erase` re-checks the info-hash.
        let _ = self.save();
        Some(file)
    }

    fn save(&self) -> Result<()> {
        // Write then rename, so an interrupted write never loses the whole list.
        let partial = self.path.with_extension("tmp");
        std::fs::write(&partial, serde_json::to_vec_pretty(&self.files)?)
            .and_then(|()| std::fs::rename(&partial, &self.path))
            .context("Impossible de mémoriser le fichier .torrent")
    }
}

/// Erases `file` only if it is still the `.torrent` of `info_hash`: it may have been
/// moved, replaced or edited since it was added. `Ok(false)` when it was left in place.
pub async fn erase(file: &Path, info_hash: &str) -> Result<bool> {
    const LIMIT: u64 = 32 * 1024 * 1024;
    let Ok(metadata) = tokio::fs::metadata(file).await else {
        return Ok(false);
    };
    if !metadata.is_file() || metadata.len() > LIMIT {
        return Ok(false);
    }
    let bytes = tokio::fs::read(file)
        .await
        .context("Lecture du fichier .torrent impossible")?;
    let same = librqbit::torrent_from_bytes(&bytes)
        .is_ok_and(|torrent| torrent.info_hash.as_string() == info_hash);
    if !same {
        return Ok(false);
    }
    tokio::fs::remove_file(file)
        .await
        .context("Impossible de supprimer le fichier .torrent")?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn torrent(name: &str) -> Vec<u8> {
        let mut bytes = format!(
            "d4:infod6:lengthi1e4:name{}:{name}12:piece lengthi16384e6:pieces20:",
            name.len()
        )
        .into_bytes();
        bytes.extend_from_slice(&[0; 20]);
        bytes.extend_from_slice(b"ee");
        bytes
    }

    fn hash(bytes: &[u8]) -> String {
        librqbit::torrent_from_bytes(bytes)
            .unwrap()
            .info_hash
            .as_string()
    }

    #[test]
    fn list_survives_a_restart_and_forgets_removed_torrents() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("sources.json");
        let mut sources = Sources::load(path.clone());
        sources
            .insert("aa".into(), folder.path().join("film.torrent"))
            .unwrap();
        sources
            .insert("bb".into(), folder.path().join("série.torrent"))
            .unwrap();
        let mut restored = Sources::load(path.clone());
        assert_eq!(
            restored.get("bb"),
            Some(folder.path().join("série.torrent").as_path())
        );
        assert_eq!(
            restored.remove("aa"),
            Some(folder.path().join("film.torrent"))
        );
        assert_eq!(restored.remove("aa"), None);
        assert!(Sources::load(path).get("aa").is_none());
    }

    #[tokio::test]
    async fn only_the_same_torrent_is_erased() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("film.torrent");
        let original = torrent("film.mp4");
        std::fs::write(&file, &original).unwrap();
        let other = hash(&torrent("autre.mp4"));
        assert!(
            !erase(&file, &other).await.unwrap(),
            "replaced file is kept"
        );
        assert!(file.exists());
        assert!(erase(&file, &hash(&original)).await.unwrap());
        assert!(!file.exists());
        assert!(
            !erase(&file, &hash(&original)).await.unwrap(),
            "missing file"
        );
    }
}
