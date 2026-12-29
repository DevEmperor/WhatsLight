//! The files on this computer: how much every chat takes, deleting some of them, and a limit for all together.
//!
//! Only files in the cache are counted and deleted. A folder somebody chose for downloads belongs to that person.

use std::collections::HashSet;

use super::*;
use crate::more::{Secret, StoredFile};

/// Fills in the real sizes. A file several messages share counts once.
fn measured(files: Vec<StoredFile>, cache: &Path) -> Vec<StoredFile> {
    let mut seen = HashSet::new();
    files
        .into_iter()
        .filter(|file| file.path.starts_with(cache))
        .filter_map(|mut file| {
            file.size = file.path.metadata().ok().filter(|metadata| metadata.is_file())?.len();
            seen.insert(file.path.clone()).then_some(file)
        })
        .collect()
}

/// The oldest files that have to go so the rest takes at most `limit`. `files` has the newest first.
fn beyond(files: &[StoredFile], limit: u64) -> Vec<StoredFile> {
    let mut total = 0_u64;
    files
        .iter()
        .filter(|file| {
            total = total.saturating_add(file.size);
            total > limit
        })
        .cloned()
        .collect()
}

fn delete(files: &[StoredFile]) -> Vec<(ChatId, String)> {
    let gone = |file: &&StoredFile| match std::fs::remove_file(&file.path) {
        Ok(()) => true,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
    files.iter().filter(gone).map(|file| (file.chat.clone(), file.id.clone())).collect()
}

impl Worker {
    fn stored_files(&self) -> Vec<StoredFile> {
        self.archive.stored_files().unwrap_or_else(|error| {
            log::warn!("could not list the files of messages: {error}");
            Vec::new()
        })
    }

    pub(super) fn load_files(&self) {
        let (files, cache, voice) = (self.stored_files(), self.dirs.media_cache_dir(), self.voice());
        tokio::task::spawn_blocking(move || voice.tell(Tell::Files(measured(files, &cache))));
    }

    pub(super) fn delete_files(&self, chosen: Vec<(ChatId, String)>) {
        let (files, cache, voice) = (self.stored_files(), self.dirs.media_cache_dir(), self.voice());
        tokio::task::spawn_blocking(move || {
            let chosen: HashSet<_> = chosen.into_iter().collect();
            let paths: HashSet<PathBuf> = files
                .iter()
                .filter(|file| chosen.contains(&(file.chat.clone(), file.id.clone())))
                .map(|file| file.path.clone())
                .collect();
            // Everybody who shares one of these files loses it
            let (going, _): (Vec<_>, Vec<_>) =
                files.into_iter().partition(|file| paths.contains(&file.path) && file.path.starts_with(&cache));
            voice.ask(Ask::FilesDeleted { files: delete(&going) });
        });
    }

    pub(super) fn trim_files(&self, limit: u64) {
        let (files, cache, voice) = (self.stored_files(), self.dirs.media_cache_dir(), self.voice());
        tokio::task::spawn_blocking(move || {
            let going = beyond(&measured(files, &cache), limit);
            if !going.is_empty() {
                log::info!("deleting {} files to stay within the limit", going.len());
                voice.ask(Ask::FilesDeleted { files: delete(&going) });
            }
        });
    }

    pub(super) fn files_deleted(&mut self, files: Vec<(ChatId, String)>) {
        self.relocate_media();
        self.tell(Tell::FilesDeleted(files));
        self.load_files();
    }

    pub(super) fn back_up(&self, path: PathBuf, password: Secret) {
        let (archive, voice) = (self.dirs.archive_db(), self.voice());
        tokio::task::spawn_blocking(move || {
            let result = crate::archive::backup::write(&archive, &path, password.text());
            let result = result.map(|()| path).map_err(|error| crate::i18n::told(voice.locale, &error.to_string()));
            voice.tell(Tell::BackedUp(result));
        });
    }

    /// Nothing else may write meanwhile, so this happens right here.
    pub(super) fn restore(&self, path: &Path, password: &Secret) {
        let result = self.archive.restore(path, password.text());
        if let Ok(added) = &result {
            log::info!("a backup added {} chats and {} messages", added.chats, added.messages);
        }
        self.tell(Tell::Restored(result.map_err(|error| crate::i18n::told(self.locale, &error.to_string()))));
    }

    /// The folder somebody chose for the files of this chat, if it can be used right now.
    pub(in crate::backend::worker) fn folder_of_chat(&self, chat: &str) -> Option<PathBuf> {
        let folder = self.more.folders.get(chat)?;
        match std::fs::create_dir_all(folder) {
            Ok(()) => Some(folder.clone()),
            Err(error) => {
                log::warn!("the folder of a chat is unavailable: {error}");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &Path, id: &str, size: u64) -> StoredFile {
        StoredFile { chat: "a".into(), id: id.into(), path: path.join(id), size, ..Default::default() }
    }

    #[test]
    fn the_oldest_files_go_first() {
        let files: Vec<_> = [("new", 50), ("middle", 40), ("old", 5)].map(|(id, size)| file(Path::new("/x"), id, size)).into();
        let ids = |limit| beyond(&files, limit).into_iter().map(|file| file.id).collect::<Vec<_>>();
        assert!(ids(95).is_empty());
        assert_eq!(ids(94), ["old"]);
        assert_eq!(ids(60), ["middle", "old"]);
        assert_eq!(ids(0).len(), 3);
    }

    #[test]
    fn only_files_in_the_cache_count_and_shared_ones_once() {
        let folder = tempfile::tempdir().unwrap();
        let cache = folder.path().join("cache");
        std::fs::create_dir(&cache).unwrap();
        std::fs::write(cache.join("one"), "12345").unwrap();
        std::fs::write(folder.path().join("mine"), "123").unwrap();
        let mut shared = file(&cache, "one", 0);
        shared.id = "again".into();
        let files = vec![file(&cache, "one", 0), shared, file(&cache, "missing", 0), file(folder.path(), "mine", 0)];
        let files = measured(files, &cache);
        assert_eq!(files.iter().map(|file| (file.id.as_str(), file.size)).collect::<Vec<_>>(), [("one", 5)]);
        assert_eq!(delete(&files), [("a".to_owned(), "one".to_owned())]);
        assert!(!cache.join("one").exists() && folder.path().join("mine").exists());
    }
}
