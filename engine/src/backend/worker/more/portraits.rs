//! The pictures people and groups had before.
//!
//! The one that is shown is a file in the cache. When another one takes its place, the archive gets what was there: the
//! large one if somebody has looked at it, or else the small one of the lists. WhatsApp only has the current one.

use std::path::{Path, PathBuf};

use super::*;

/// Where the picture waits that a new one has replaced, until the worker puts it into the archive.
fn aside(path: &Path) -> PathBuf {
    path.with_extension("before")
}

/// Called by the task that is about to write the new picture over it. It has no archive.
pub(in crate::backend::worker) async fn set_aside(path: &Path, picture: &[u8]) {
    if !picture.is_empty() {
        let _ = tokio::fs::write(aside(path), picture).await;
    }
}

impl Worker {
    /// Keeps the picture somebody has, before its files go.
    pub(in crate::backend::worker) fn keep_portrait(&self, id: &str) {
        let known = [true, false].into_iter().find_map(|full| {
            let picture = std::fs::read(self.dirs.avatar_file(id, full)).ok()?;
            (!picture.is_empty()).then_some(picture)
        });
        if let Some(picture) = known {
            self.portrait_was(id, &picture);
        }
    }

    /// The same for a file a new picture has just been written over.
    pub(in crate::backend::worker) fn keep_replaced(&self, id: &str, path: &Path) {
        let aside = aside(path);
        if let Ok(picture) = std::fs::read(&aside) {
            let _ = std::fs::remove_file(aside);
            self.portrait_was(id, &picture);
        }
    }

    fn portrait_was(&self, id: &str, picture: &[u8]) {
        if !self.more.keep_portraits || id.ends_with("@newsletter") {
            return;
        }
        if let Err(error) = self.archive.keep_portrait(id, picture, crate::util::now()) {
            log::warn!("an earlier profile picture could not be kept: {error}");
        }
    }

    pub(super) fn emit_portraits(&self, person: ChatId) {
        let now = [true, false].into_iter().find_map(|full| {
            std::fs::read(self.dirs.avatar_file(&person, full)).ok().filter(|picture| !picture.is_empty())
        });
        match self.archive.portraits(&person, now.as_deref()) {
            Ok(list) => self.tell(Tell::Portraits { person, list }),
            Err(error) => log::warn!("the earlier profile pictures could not be read: {error}"),
        }
    }

    pub(super) fn delete_portrait(&self, portrait: i64) {
        if let Ok(Some(person)) = self.archive.remove_portrait(portrait) {
            self.emit_portraits(person);
        }
    }
}
