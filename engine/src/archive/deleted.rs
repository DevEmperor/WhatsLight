//! Messages somebody else deleted for everyone, as they were before. The chat shows them only when somebody asks.
//!
//! What is kept goes with its message: when it is deleted here, with its chat, or with the account.

use rusqlite::{OptionalExtension, params};

use super::{Archive, Result};
use crate::model::{Content, Message};

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS deleted_messages (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    timestamp INTEGER NOT NULL,
    content TEXT NOT NULL,
    mentions TEXT NOT NULL DEFAULT '[]',
    edited INTEGER NOT NULL DEFAULT 0,
    thumbnail BLOB,
    raw BLOB,
    PRIMARY KEY (chat, id)
);
CREATE TRIGGER IF NOT EXISTS delete_deleted AFTER DELETE ON messages BEGIN
    DELETE FROM deleted_messages WHERE chat = OLD.chat AND id = OLD.id;
END;
";

/// Emptied with the account.
pub(super) const CLEAR: &str = "DELETE FROM deleted_messages;";

/// The columns that follow a message into another chat.
pub(super) const COLUMNS: &str = "id, at, timestamp, content, mentions, edited, thumbnail, raw";

/// A message as it can be kept, or nothing if there would be nothing to see.
fn worth_keeping(content: Content) -> Option<Content> {
    match content {
        // Their clip or sound is a file of its own, which goes
        Content::Image { caption, media, .. } => Some(Content::Image { caption, media, motion: None }),
        Content::Sticker { media, animated, .. } => Some(Content::Sticker { media, animated, audio: None }),
        Content::Text { .. }
        | Content::Video { .. }
        | Content::Audio { .. }
        | Content::Document { .. }
        | Content::Location { .. }
        | Content::LiveLocation { .. }
        | Content::Contact { .. }
        | Content::Poll { .. } => Some(content),
        _ => None,
    }
}

impl Archive {
    /// Keeps a message somebody else is about to delete for everyone. `at` is the moment of it, 0 if nobody knows.
    /// False if there is nothing to keep.
    pub fn keep_deleted(&self, chat: &str, id: &str, at: i64) -> Result<bool> {
        if chat.ends_with("@newsletter") {
            return Ok(false);
        }
        let Some(message) = self.message(chat, id)?.filter(|message| !message.from_me) else { return Ok(false) };
        let Some(content) = worth_keeping(message.content) else { return Ok(false) };
        let kept = self.connection.execute(
            &format!(
                "INSERT OR REPLACE INTO deleted_messages (chat, {COLUMNS})
                 SELECT chat, id, ?3, timestamp, ?4, mentions, edited, thumbnail, raw FROM messages WHERE chat = ?1 AND id = ?2"
            ),
            params![chat, id, at, serde_json::to_string(&content).unwrap_or_default()],
        )?;
        Ok(kept > 0)
    }

    /// Which deleted messages can be shown: chat, message, when it was deleted.
    pub fn deleted_messages(&self) -> Result<Vec<(String, String, i64)>> {
        self.connection
            .prepare("SELECT chat, id, at FROM deleted_messages")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
    }

    /// A deleted message as it was before.
    pub fn deleted_message(&self, chat: &str, id: &str) -> Result<Option<Message>> {
        let Some(mut message) = self.message(chat, id)? else { return Ok(None) };
        let kept = self
            .connection
            .query_row(
                "SELECT content, mentions, edited, thumbnail FROM deleted_messages WHERE chat = ?1 AND id = ?2",
                params![chat, id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((content, mentions, edited, thumbnail)) = kept else { return Ok(None) };
        let Ok(content) = serde_json::from_str(&content) else { return Ok(None) };
        message.content = content;
        message.mentions = serde_json::from_str(&mentions).unwrap_or_default();
        (message.edited, message.thumbnail) = (edited, thumbnail);
        Ok(Some(message))
    }

    /// What the file of a deleted message is downloaded with.
    pub fn deleted_raw(&self, chat: &str, id: &str) -> Result<Option<Vec<u8>>> {
        let raw = self
            .connection
            .query_row("SELECT raw FROM deleted_messages WHERE chat = ?1 AND id = ?2", params![chat, id], |row| row.get(0))
            .optional()?;
        Ok(raw.flatten())
    }

    /// Where the file of a deleted message is now. Returns the message as it was, or nothing if it was not kept.
    pub(super) fn put_deleted_path(&self, chat: &str, id: &str, path: Option<&std::path::Path>) -> Result<Option<Message>> {
        let Some(mut message) = self.deleted_message(chat, id)? else { return Ok(None) };
        let Some(media) = message.content.media_mut() else { return Ok(None) };
        media.path = path.map(Into::into);
        self.connection.execute(
            "UPDATE deleted_messages SET content = ?3 WHERE chat = ?1 AND id = ?2",
            params![chat, id, serde_json::to_string(&message.content).unwrap_or_default()],
        )?;
        Ok(Some(message))
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::model::{Delivery, Media, MediaState};

    const EMMA: &str = "447700900101@s.whatsapp.net";

    fn message(id: &str, from_me: bool, content: Content) -> Message {
        Message {
            id: id.into(),
            chat: EMMA.into(),
            sender: if from_me { "491700000001@s.whatsapp.net" } else { EMMA }.into(),
            sender_name: None,
            from_me,
            timestamp: 1000,
            history_order: None,
            content,
            status: Delivery::None,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: Some(vec![1, 2]),
        }
    }

    fn picture(path: &str) -> Content {
        let media = Media {
            mime: "image/jpeg".into(),
            size: 10,
            width: None,
            height: None,
            album: None,
            path: Some(path.into()),
            state: MediaState::Idle,
        };
        Content::Image { caption: Some("Look".into()), media, motion: None }
    }

    fn archive(messages: &[Message]) -> Archive {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(EMMA, "Emma").unwrap();
        for message in messages {
            archive.insert_message(message, Some(b"keys")).unwrap();
        }
        archive
    }

    fn delete(archive: &Archive, id: &str) -> bool {
        let kept = archive.keep_deleted(EMMA, id, 2000).unwrap();
        archive.set_content(EMMA, id, &Content::Revoked, false).unwrap();
        kept
    }

    #[test]
    fn what_others_delete_can_be_shown_again() {
        let archive = archive(&[message("words", false, Content::text("Hello")), message("mine", true, Content::text("Hi"))]);
        assert!(delete(&archive, "words"));
        assert!(!delete(&archive, "mine"), "whoever deletes their own words wants them gone");
        // The same deletion can arrive twice, and there is nothing to keep then
        assert!(!delete(&archive, "words"));
        assert_eq!(archive.deleted_messages().unwrap(), [(EMMA.to_owned(), "words".to_owned(), 2000)]);
        assert_eq!(archive.message(EMMA, "words").unwrap().unwrap().content, Content::Revoked);
        assert_eq!(archive.deleted_message(EMMA, "words").unwrap().unwrap().content, Content::text("Hello"));
        assert!(archive.deleted_message(EMMA, "mine").unwrap().is_none());
    }

    #[test]
    fn a_kept_file_stays_until_its_message_goes() {
        let file = PathBuf::from("/cache/a.jpg");
        let archive = archive(&[message("photo", false, picture("/cache/a.jpg"))]);
        assert!(delete(&archive, "photo"));
        assert!(archive.file_in_use(&file).unwrap());
        assert_eq!(archive.media_paths().unwrap(), [(EMMA.to_owned(), "photo".to_owned(), file.clone())]);
        assert_eq!(archive.stored_files().unwrap()[0].path, file);
        let shown = archive.deleted_message(EMMA, "photo").unwrap().unwrap();
        assert_eq!((shown.content, shown.thumbnail), (picture("/cache/a.jpg"), Some(vec![1, 2])));

        // It can be moved, and downloaded once more
        archive.put_media_path_at(EMMA, "photo", None, Some(Path::new("/cache/b.jpg"))).unwrap().unwrap();
        assert_eq!(archive.deleted_message(EMMA, "photo").unwrap().unwrap().content, picture("/cache/b.jpg"));
        assert_eq!(archive.message(EMMA, "photo").unwrap().unwrap().content, Content::Revoked);
        assert_eq!(archive.deleted_raw(EMMA, "photo").unwrap().as_deref(), Some(b"keys".as_slice()));

        let files = archive.files_only_in(&[EMMA.to_owned()], "photo").unwrap();
        assert_eq!(files, [PathBuf::from("/cache/b.jpg")]);
        archive.delete_message_aliases(&[EMMA.to_owned()], "photo").unwrap();
        assert!(archive.deleted_messages().unwrap().is_empty());
        assert!(!archive.file_in_use(Path::new("/cache/b.jpg")).unwrap());
    }

    #[test]
    fn what_nobody_could_see_is_not_kept() {
        let phone = Content::PhoneOnly { view_once: true, live_location: false, once: None };
        let archive = archive(&[message("once", false, phone)]);
        assert!(!delete(&archive, "once"));
        assert!(archive.deleted_messages().unwrap().is_empty());
    }
}
