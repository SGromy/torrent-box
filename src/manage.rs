//! Adding and removing torrents, and the destination folder of new ones.
use crate::{App, Event};
use anyhow::{Context, Result, bail};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use torrent_box::{sources, torrent};

/// Result of an addition, with the `.torrent` files to remember for new torrents.
pub struct Added {
    message: String,
    sources: Vec<(String, PathBuf)>,
    failed: bool,
}

impl Added {
    /// One message for a whole batch, so no failure is hidden behind a later success.
    fn summary(
        added: usize,
        sources: Vec<(String, PathBuf)>,
        duplicates: usize,
        failures: &[String],
        folder: &str,
    ) -> Self {
        let mut parts = Vec::new();
        match added {
            0 => {}
            1 => parts.push(format!(
                "Torrent ajouté. Fichiers enregistrés dans {folder}."
            )),
            n => parts.push(format!("{n} torrents ajoutés dans {folder}.")),
        }
        match duplicates {
            0 => {}
            1 if added == 0 && failures.is_empty() => {
                parts.push("Ce torrent est déjà dans la liste.".into())
            }
            n => parts.push(format!("{n} déjà dans la liste.")),
        }
        if let Some(first) = failures.first() {
            parts.push(match failures.len() {
                1 if added + duplicates == 0 => first.clone(),
                n => format!("{n} en échec, dont {first}"),
            });
        }
        Self {
            message: parts.join(" "),
            sources,
            failed: !failures.is_empty(),
        }
    }
}

impl App {
    fn add_job(
        &mut self,
        message: &str,
        future: impl std::future::Future<Output = Result<Added>> + Send + 'static,
    ) {
        self.error = false;
        self.message = message.into();
        let tx = self.tx.clone();
        let task = self.runtime.spawn(async move {
            let _ = tx.send(Event::Added(future.await.map_err(|e| e.to_string())));
        });
        self.adding.push(task.abort_handle());
        self.tasks.push(task);
    }

    pub(crate) fn added(&mut self, result: std::result::Result<Added, String>) {
        self.refreshed = Instant::now() - Duration::from_secs(2);
        match result {
            Ok(added) => {
                self.error = added.failed;
                self.message = added.message;
                let remembered = added
                    .sources
                    .into_iter()
                    .all(|(info_hash, file)| self.sources.insert(info_hash, file).is_ok());
                if !remembered {
                    self.message.push_str(
                        " Le fichier .torrent ne pourra pas être supprimé avec son torrent.",
                    );
                }
            }
            Err(error) => {
                self.error = true;
                self.message = error;
            }
        }
    }

    /// `None` keeps librqbit's default layout in the TorrentBox folder.
    fn custom_destination(&self) -> Option<PathBuf> {
        (self.destination != self.paths.downloads).then(|| self.destination.clone())
    }

    pub(crate) fn set_destination(&mut self, folder: PathBuf) {
        let path = self.paths.state.join("destination");
        let saved = if folder == self.paths.downloads {
            std::fs::remove_file(path).or_else(|error| match error.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(error),
            })
        } else {
            std::fs::write(path, folder.to_string_lossy().as_bytes())
        };
        self.error = saved.is_err();
        self.message = match saved {
            Ok(()) => format!("Nouveaux torrents enregistrés dans {}.", folder.display()),
            Err(_) => "Dossier choisi pour cette session, mais impossible de le mémoriser.".into(),
        };
        self.destination = folder;
    }

    /// Native dialogs run off the UI thread, so the engine and the remote keep working.
    pub(crate) fn pick(&mut self, folder: bool) {
        if self.picking {
            return;
        }
        self.picking = true;
        let tx = self.tx.clone();
        let destination = self.destination.clone();
        self.tasks.push(self.runtime.spawn(async move {
            let dialog = rfd::AsyncFileDialog::new();
            let event = if folder {
                let chosen = dialog
                    .set_title("Dossier de destination des nouveaux torrents")
                    .set_directory(destination)
                    .pick_folder()
                    .await;
                Event::Destination(chosen.map(|folder| folder.path().to_owned()))
            } else {
                let chosen = dialog
                    .set_title("Ajouter des fichiers .torrent")
                    .add_filter("Torrent", &["torrent"])
                    .pick_files()
                    .await;
                Event::Picked(
                    chosen
                        .unwrap_or_default()
                        .iter()
                        .map(|file| file.path().to_owned())
                        .collect(),
                )
            };
            let _ = tx.send(event);
        }));
    }

    pub(crate) fn add_files(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        self.workspace.show_downloads();
        let Some(session) = self.session.clone() else {
            self.message = "Patientez : la session torrent s’ouvre.".into();
            self.error = true;
            return;
        };
        let folder = self.custom_destination();
        let shown = self.destination.display().to_string();
        let single = paths.len() == 1;
        self.add_job("Ajout du torrent…", async move {
            let mut sources = Vec::new();
            let (mut duplicates, mut failures) = (0, Vec::new());
            for path in paths {
                match torrent::add_file(&session, &path, folder.as_deref()).await {
                    Ok(Some(info_hash)) => sources.push((info_hash, path)),
                    Ok(None) => duplicates += 1,
                    Err(error) if single => failures.push(error.to_string()),
                    Err(error) => failures.push(format!(
                        "{} : {error}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    )),
                }
            }
            let added = sources.len();
            Ok(Added::summary(
                added, sources, duplicates, &failures, &shown,
            ))
        });
    }

    pub(crate) fn add_magnet(&mut self, magnet: String) {
        let Some(session) = self.session.clone() else {
            return;
        };
        self.workspace.show_downloads();
        let folder = self.custom_destination();
        let shown = self.destination.display().to_string();
        self.add_job(
            "Récupération des informations du lien magnet…",
            async move {
                let info_hash = torrent::add_magnet(&session, magnet, folder.as_deref()).await?;
                let added = usize::from(info_hash.is_some());
                Ok(Added::summary(added, Vec::new(), 1 - added, &[], &shown))
            },
        );
    }

    /// Removes a torrent from the list. With `erase`, its downloaded files and its
    /// original `.torrent` are deleted from the disk, permanently.
    pub(crate) fn remove(&mut self, id: usize, erase: bool) {
        let Some(session) = self.session.clone() else {
            return;
        };
        if erase
            && self
                .casting
                .as_ref()
                .is_some_and(|casting| casting.torrent_id == id)
        {
            self.error = true;
            self.message = "Arrêtez la lecture sur la TV avant de supprimer ce torrent.".into();
            return;
        }
        let info_hash = self
            .rows
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.identity.info_hash.clone());
        let source = info_hash
            .as_deref()
            .and_then(|info_hash| self.sources.remove(info_hash));
        self.job(async move {
            if !erase {
                session
                    .delete(librqbit::api::TorrentIdOrHash::Id(id), false)
                    .await
                    .context("Impossible de retirer le torrent")?;
                return Ok("Torrent retiré. Vos fichiers sont conservés.".into());
            }
            let left = torrent::delete(&session, id).await?;
            // With files left, the .torrent is kept: the user may want to add it again.
            if !left.is_empty() {
                let shown: Vec<_> = left
                    .iter()
                    .take(2)
                    .map(|file| file.display().to_string())
                    .collect();
                let more = if left.len() > 2 { ", …" } else { "" };
                bail!(
                    "Torrent retiré, mais {} fichier(s) n’ont pas pu être supprimés (ouverts par un autre programme ?) : {}{more}. Supprimez-les depuis l’Explorateur.",
                    left.len(),
                    shown.join(", ")
                );
            }
            let erased = match (source, info_hash) {
                (Some(file), Some(info_hash)) => Some(sources::erase(&file, &info_hash).await),
                _ => None,
            };
            Ok(match erased {
                Some(Ok(true)) => {
                    "Torrent supprimé : ses fichiers et son fichier .torrent ont été effacés de l’ordinateur."
                }
                Some(Ok(false)) => {
                    "Torrent supprimé : ses fichiers ont été effacés. Le fichier .torrent d’origine a été déplacé ou modifié : il est conservé."
                }
                Some(Err(error)) => {
                    return Err(error.context("Fichiers supprimés, mais pas le fichier .torrent"));
                }
                None => "Torrent supprimé : ses fichiers ont été effacés de l’ordinateur.",
            }
            .into())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_reports_every_outcome() {
        let one = Added::summary(1, Vec::new(), 0, &[], "Films");
        assert_eq!(
            one.message,
            "Torrent ajouté. Fichiers enregistrés dans Films."
        );
        assert!(!one.failed);
        let duplicate = Added::summary(0, Vec::new(), 1, &[], "Films");
        assert_eq!(duplicate.message, "Ce torrent est déjà dans la liste.");
        let failed = Added::summary(0, Vec::new(), 0, &["fichier invalide".into()], "Films");
        assert_eq!(failed.message, "fichier invalide");
        assert!(failed.failed);
        let mixed = Added::summary(
            2,
            Vec::new(),
            1,
            &["a.torrent : invalide".into(), "b.torrent : invalide".into()],
            "Films",
        );
        assert_eq!(
            mixed.message,
            "2 torrents ajoutés dans Films. 1 déjà dans la liste. 2 en échec, dont a.torrent : invalide"
        );
        assert!(mixed.failed, "a partial failure is shown as an error");
    }
}
