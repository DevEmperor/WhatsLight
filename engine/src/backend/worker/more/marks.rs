//! What somebody keeps about messages for themself: reminders, tags, earlier versions, and what was read without a word
//! to its sender. All of it stays in the archive of this computer.

use super::*;
use crate::more::Mark;

/// Nobody still waits for an answer after so many days.
const WAITING: i64 = 14 * 86_400;

impl Worker {
    pub(super) fn remind(&mut self, chat: &str, id: &str, at: i64) {
        match self.archive.put_reminder(chat, id, at) {
            Ok(true) => self.emit_reminders(),
            Ok(false) => self.sorry("Could not set the reminder", "This message is not on this computer"),
            Err(error) => self.sorry("Could not set the reminder", error),
        }
    }

    pub(super) fn reminded(&mut self, chat: &str, id: &str) {
        let _ = self.archive.told_reminder(chat, id);
        self.emit_reminders();
    }

    pub(super) fn forget_reminder(&mut self, chat: &str, id: &str) {
        let _ = self.archive.drop_reminder(chat, id);
        self.emit_reminders();
    }

    pub(super) fn emit_reminders(&self) {
        let mut reminders = self.archive.reminders().unwrap_or_default();
        for message in reminders.iter_mut().filter_map(|one| one.message.as_mut()) {
            self.polish(message);
        }
        self.tell(Tell::Reminders(reminders));
    }

    pub(super) fn save_mark(&mut self, mut mark: Mark) {
        mark.name = mark.name.trim().to_owned();
        if mark.id.is_empty() || mark.name.is_empty() {
            return;
        }
        if let Err(error) = self.archive.put_mark(&mark) {
            return self.sorry("Could not save the tag", error);
        }
        self.emit_marks();
    }

    pub(super) fn delete_mark(&mut self, mark: &str) {
        if let Err(error) = self.archive.delete_mark(mark) {
            return self.sorry("Could not delete the tag", error);
        }
        self.emit_marks();
    }

    pub(super) fn mark_messages(&mut self, mark: &str, messages: &[(ChatId, String)], on: bool) {
        let now = crate::util::now();
        for (chat, id) in messages {
            if let Err(error) = self.archive.mark_message(mark, chat, id, on, now) {
                return self.sorry("Could not tag the message", error);
            }
        }
        self.emit_marks();
    }

    pub(super) fn emit_marks(&self) {
        let marks = self.archive.marks().unwrap_or_default();
        self.tell(Tell::Marks { marks, marked: self.archive.marked().unwrap_or_default() });
    }

    pub(super) fn load_marked_with(&self, mark: String) {
        let mut list = self.archive.marked_with(&mark, STARRED_LIMIT).unwrap_or_default();
        for found in &mut list {
            self.polish(&mut found.message);
        }
        self.tell(Tell::MarkedWith { mark, list });
    }

    pub(super) fn load_versions(&self, chat: ChatId, id: String) {
        let mut list = self.archive.versions(&chat, &id).unwrap_or_default();
        for mention in list.iter_mut().flat_map(|version| &mut version.mentions) {
            mention.id = self.canonical_str(&mention.id);
        }
        self.tell(Tell::Versions { chat, id, list });
    }

    pub(super) fn no_answer(&mut self, chat: &str, through: i64) {
        let _ = self.archive.put_answered(chat, through);
        self.emit_chat(chat);
    }

    /// Keeps the words a message has before an edit replaces them.
    pub(in crate::backend::worker) fn keep_version(
        &self,
        chat: &str,
        id: &str,
        content: &Content,
        mentions: &[MentionRef],
        at: i64,
    ) {
        if let Err(error) = self.archive.keep_version(chat, id, content, mentions, at) {
            log::warn!("the earlier words of a message could not be kept: {error}");
        }
    }

    /// Keeps a message as it was before somebody else deletes it for everyone.
    pub(in crate::backend::worker) fn keep_deleted(&self, chat: &str, id: &str, at: i64) {
        if !self.more.keep_deleted {
            return;
        }
        match self.archive.keep_deleted(chat, id, at) {
            Ok(true) => self.emit_deleted(),
            Ok(false) => {}
            Err(error) => log::warn!("a deleted message could not be kept: {error}"),
        }
    }

    pub(super) fn emit_deleted(&self) {
        self.tell(Tell::Deleted(self.archive.deleted_messages().unwrap_or_default()));
    }

    pub(super) fn show_deleted(&self, chat: &str, id: &str) {
        if let Ok(Some(mut message)) = self.archive.deleted_message(chat, id) {
            self.polish(&mut message);
            self.tell(Tell::ShowDeleted(Box::new(message)));
        }
    }

    /// Marks a chat as read here and on the phone. Who wrote the messages may hear of it later.
    pub(super) fn read_quietly(&mut self, chat: ChatId, noted: bool) {
        let unread = self.archive.chat(&chat).ok().flatten().map_or(0, |known| known.unread);
        if noted && unread > 0 && !chat.ends_with("@newsletter") {
            let ids = self.archive.unread_incoming(&chat, unread).unwrap_or_default();
            if let Err(error) = self.archive.put_untold(&chat, &ids) {
                log::warn!("messages read quietly could not be noted: {error}");
            }
        }
        self.mark_read(chat, false);
    }

    pub(super) fn tell_read(&mut self, chat: ChatId) {
        if self.connected_client().is_none() {
            // They stay noted for the next time
            return;
        }
        let ids = self.archive.take_untold(&chat).unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        self.emit_chat(&chat);
        self.send_read_receipts(chat, ids, true);
    }

    /// What a row of the chat list says about answers and receipts that are still to come.
    pub(in crate::backend::worker) fn polish_waiting(&self, chat: &mut Chat) {
        if chat.is_channel() || chat.id.ends_with("@broadcast") {
            return;
        }
        chat.untold = self.archive.has_untold(&chat.id).unwrap_or_default();
        let from = crate::util::now() - WAITING;
        if chat.last_activity > from {
            let ours: Vec<&str> = self.me_pn.as_deref().into_iter().chain(self.me_lid.as_deref()).collect();
            chat.unanswered = self.archive.unanswered(&chat.id, &ours, from).unwrap_or_default();
        }
    }
}
