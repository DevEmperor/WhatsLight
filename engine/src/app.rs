//! The few definitions the engine needs from the interface.

use std::path::Path;

/// Messages loaded at once when a chat is opened or scrolled.
pub const PAGE: usize = 60;

/// Names an attachment that waits in the composer.
pub type AttachmentId = u64;

/// A person mentioned in the composer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerMention {
    pub id: String,
    pub name: String,
}

/// A file that is about to be sent.
pub struct Pending;

impl Pending {
    /// Whether this file can be sent as a view-once photo or video.
    pub fn is_view_once_file(path: &Path) -> bool {
        mime_guess2::from_path(path)
            .first_raw()
            .is_some_and(|mime| matches!(mime, "image/jpeg" | "image/png" | "image/webp" | "video/mp4"))
    }
}
