//! What somebody keeps about messages for themself, which WhatsApp never hears of: reminders, tags, earlier versions of
//! edited messages, chats that need no answer, and messages read here without a word to their sender.

use rusqlite::{OptionalExtension, params};

use super::{Archive, Batch, Result, Starred};
use crate::mentions::{is_everyone, names_us};
use crate::model::{CallStatus, Content, MentionRef, Message};
use crate::more::{Mark, Reminder, Version};

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS reminders (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    told INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (chat, id)
);
CREATE TABLE IF NOT EXISTS marks (
    mark TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    colour TEXT NOT NULL,
    place INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS marked (
    mark TEXT NOT NULL,
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (mark, chat, id)
);
CREATE INDEX IF NOT EXISTS marked_by_message ON marked (chat, id);
CREATE TABLE IF NOT EXISTS versions (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    text TEXT NOT NULL,
    mentions TEXT NOT NULL DEFAULT '[]',
    PRIMARY KEY (chat, id, at)
);
CREATE TABLE IF NOT EXISTS answered (chat TEXT PRIMARY KEY, through INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS untold (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    sender TEXT NOT NULL,
    PRIMARY KEY (chat, id)
);
CREATE TRIGGER IF NOT EXISTS delete_marks AFTER DELETE ON messages BEGIN
    DELETE FROM reminders WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM marked WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM versions WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM untold WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS revoke_marks AFTER UPDATE OF content ON messages
WHEN NEW.content LIKE '{\"kind\":\"revoked\"%' BEGIN
    DELETE FROM reminders WHERE chat = NEW.chat AND id = NEW.id;
    DELETE FROM marked WHERE chat = NEW.chat AND id = NEW.id;
    DELETE FROM versions WHERE chat = NEW.chat AND id = NEW.id;
END;
CREATE TRIGGER IF NOT EXISTS delete_chat_marks AFTER DELETE ON chats BEGIN
    DELETE FROM answered WHERE chat = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS delete_chat_reminder AFTER DELETE ON chats BEGIN
    DELETE FROM reminders WHERE chat = OLD.id AND id = '';
END;
";

/// What people in groups say to somebody. It names columns that migrations add, so it is created after them.
pub(super) const INDEX: &str = "
CREATE INDEX IF NOT EXISTS messages_meant ON messages (chat, timestamp)
    WHERE from_me = 0 AND (mentions <> '[]' OR quoted IS NOT NULL);
";

/// Emptied with the account.
pub(super) const CLEAR: &str = "
DELETE FROM reminders; DELETE FROM marks; DELETE FROM marked; DELETE FROM versions; DELETE FROM answered; DELETE FROM untold;
";

/// So many messages of a group to somebody are looked at. It happens for every new one, so not all of them.
const LOOK_BACK: i64 = 60;

/// The words of a message that an edit can change.
fn words(content: &Content) -> Option<&str> {
    match content {
        Content::Text { text, .. } => Some(text),
        Content::Image { caption, .. } | Content::Video { caption, .. } | Content::Document { caption, .. } => {
            Some(caption.as_deref().unwrap_or_default())
        }
        _ => None,
    }
}

impl Archive {
    /// Sets or moves the reminder of a message, or of the chat itself without an id. False if it is gone.
    pub fn put_reminder(&self, chat: &str, id: &str, at: i64) -> Result<bool> {
        let put = self.connection.execute(
            "INSERT INTO reminders (chat, id, at) SELECT ?1, ?2, ?3
             WHERE EXISTS (SELECT 1 FROM messages WHERE chat = ?1 AND id = ?2)
                OR ?2 = '' AND EXISTS (SELECT 1 FROM chats WHERE id = ?1)
             ON CONFLICT (chat, id) DO UPDATE SET at = excluded.at, told = 0",
            params![chat, id, at],
        )?;
        Ok(put > 0)
    }

    /// The reminder was shown and waits to be ticked off.
    pub fn told_reminder(&self, chat: &str, id: &str) -> Result<()> {
        self.connection.execute("UPDATE reminders SET told = 1 WHERE chat = ?1 AND id = ?2", params![chat, id])?;
        Ok(())
    }

    pub fn drop_reminder(&self, chat: &str, id: &str) -> Result<()> {
        self.connection.execute("DELETE FROM reminders WHERE chat = ?1 AND id = ?2", params![chat, id])?;
        Ok(())
    }

    /// All of them, the next one first.
    pub fn reminders(&self) -> Result<Vec<Reminder>> {
        let rows: Vec<(String, String, i64, bool)> = self
            .connection
            .prepare("SELECT chat, id, at, told FROM reminders ORDER BY at, rowid")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
            .collect::<Result<_>>()?;
        let mut reminders = Vec::new();
        for (chat, id, at, told) in rows {
            let message = self.message(&chat, &id)?;
            if message.is_some() || id.is_empty() {
                reminders.push(Reminder { chat, message, at, told });
            }
        }
        Ok(reminders)
    }

    /// Adds a tag or changes its name and colour.
    pub fn put_mark(&self, mark: &Mark) -> Result<()> {
        self.connection.execute(
            "INSERT INTO marks (mark, name, colour, place)
             VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(place), 0) + 1 FROM marks))
             ON CONFLICT (mark) DO UPDATE SET name = excluded.name, colour = excluded.colour",
            params![mark.id, mark.name, mark.colour],
        )?;
        Ok(())
    }

    /// Deletes a tag and takes it off its messages.
    pub fn delete_mark(&self, mark: &str) -> Result<()> {
        self.connection.execute("DELETE FROM marked WHERE mark = ?1", [mark])?;
        self.connection.execute("DELETE FROM marks WHERE mark = ?1", [mark])?;
        Ok(())
    }

    pub fn marks(&self) -> Result<Vec<Mark>> {
        self.connection
            .prepare("SELECT mark, name, colour FROM marks ORDER BY place, rowid")?
            .query_map([], |row| Ok(Mark { id: row.get(0)?, name: row.get(1)?, colour: row.get(2)? }))?
            .collect()
    }

    pub fn mark_message(&self, mark: &str, chat: &str, id: &str, on: bool, at: i64) -> Result<()> {
        let sql = if on {
            "INSERT OR IGNORE INTO marked (mark, chat, id, at) SELECT ?1, ?2, ?3, ?4
             WHERE EXISTS (SELECT 1 FROM marks WHERE mark = ?1) AND EXISTS (SELECT 1 FROM messages WHERE chat = ?2 AND id = ?3)"
        } else {
            "DELETE FROM marked WHERE mark = ?1 AND chat = ?2 AND id = ?3 AND ?4 = ?4"
        };
        self.connection.execute(sql, params![mark, chat, id, at])?;
        Ok(())
    }

    /// Which message has which tags: chat, message, tag.
    pub fn marked(&self) -> Result<Vec<(String, String, String)>> {
        self.connection
            .prepare(
                "SELECT m.chat, m.id, m.mark FROM marked m JOIN marks t ON t.mark = m.mark ORDER BY t.place, t.rowid",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
    }

    /// The messages with a tag, the newest first. Locked chats stay out, as with the stars.
    pub fn marked_with(&self, mark: &str, limit: usize) -> Result<Vec<Starred>> {
        let rows: Vec<(i64, String, String)> = self
            .connection
            .prepare(
                "SELECT m.at, m.chat, m.id FROM marked m
                 JOIN chats c ON c.id = m.chat AND c.locked = 0
                 JOIN messages s ON s.chat = m.chat AND s.id = m.id
                 WHERE m.mark = ?1 ORDER BY s.timestamp DESC, s.rowid DESC LIMIT ?2",
            )?
            .query_map(params![mark, limit as i64], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<Result<_>>()?;
        self.with_messages(rows)
    }

    /// Keeps the words a message has now and those it gets. Called before the edit is stored.
    pub fn keep_version(&self, chat: &str, id: &str, content: &Content, mentions: &[MentionRef], at: i64) -> Result<()> {
        let Some(old) = self.message(chat, id)? else { return Ok(()) };
        let (Some(before), Some(after)) = (words(&old.content), words(content)) else { return Ok(()) };
        // The same edit can arrive more than once
        if before == after {
            return Ok(());
        }
        let known: bool = self.connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM versions WHERE chat = ?1 AND id = ?2)",
            params![chat, id],
            |row| row.get(0),
        )?;
        let put = |at: i64, text: &str, mentions: &[MentionRef]| {
            self.connection.execute(
                "INSERT OR REPLACE INTO versions (chat, id, at, text, mentions) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![chat, id, at, text, serde_json::to_string(mentions).unwrap_or_default()],
            )
        };
        if !known {
            // It was edited before anybody kept the first words, so nobody knows since when these count
            put(if old.edited { 0 } else { old.timestamp }, before, &old.mentions)?;
        }
        put(at.max(old.timestamp + 1), after, mentions)?;
        Ok(())
    }

    /// What a message said, from the first words to the ones it has now. Empty if nobody kept them.
    pub fn versions(&self, chat: &str, id: &str) -> Result<Vec<Version>> {
        self.connection
            .prepare("SELECT at, text, mentions FROM versions WHERE chat = ?1 AND id = ?2 ORDER BY at")?
            .query_map(params![chat, id], |row| {
                let mentions: String = row.get(2)?;
                Ok(Version { at: row.get(0)?, text: row.get(1)?, mentions: serde_json::from_str(&mentions).unwrap_or_default() })
            })?
            .collect()
    }

    /// Everything in this chat so far needs no answer.
    pub fn put_answered(&self, chat: &str, through: i64) -> Result<()> {
        self.connection.execute(
            "INSERT INTO answered (chat, through) VALUES (?1, ?2)
             ON CONFLICT (chat) DO UPDATE SET through = excluded.through",
            params![chat, through],
        )?;
        Ok(())
    }

    /// The message of a chat since `from` that still waits for an answer of ours, and its time. Between two people that
    /// is the last one, in a group the last one that names us or answers us. A reaction of ours is an answer too.
    pub fn unanswered(&self, chat: &str, ours: &[&str], from: i64) -> Result<Option<(String, i64)>> {
        let through: i64 = self
            .connection
            .prepare_cached("SELECT through FROM answered WHERE chat = ?1")?
            .query_row([chat], |row| row.get(0))
            .optional()?
            .unwrap_or_default();
        let from = from.max(through);
        let found = if chat.ends_with("@g.us") { self.group_waits(chat, ours, from)? } else { self.person_waits(chat)? };
        Ok(found.filter(|message| message.timestamp > from).map(|message| (message.id, message.timestamp)))
    }

    fn person_waits(&self, chat: &str) -> Result<Option<Message>> {
        let last: Vec<String> = self
            .connection
            .prepare_cached(
                "SELECT id FROM messages WHERE chat = ?1
                 ORDER BY timestamp DESC, COALESCE(history_order, 9223372036854775807) DESC, rowid DESC LIMIT 12",
            )?
            .query_map([chat], |row| row.get(0))?
            .collect::<Result<_>>()?;
        for id in last {
            let Some(message) = self.message(chat, &id)? else { continue };
            match &message.content {
                // Nobody said anything with these
                Content::Revoked | Content::DisappearingTimer { .. } => continue,
                Content::Call { status: CallStatus::Missed, .. } if !message.from_me => return Ok(Some(message)),
                Content::Call { .. } => return Ok(None),
                _ if message.from_me || answered_by_reaction(&message) => return Ok(None),
                _ => return Ok(Some(message)),
            }
        }
        Ok(None)
    }

    fn group_waits(&self, chat: &str, ours: &[&str], from: i64) -> Result<Option<Message>> {
        let written: i64 = self
            .connection
            .prepare_cached("SELECT COALESCE(MAX(timestamp), 0) FROM messages WHERE chat = ?1 AND from_me = 1")?
            .query_row([chat], |row| row.get(0))?;
        let written = written.max(from);
        let candidates: Vec<String> = self
            .connection
            .prepare_cached(
                "SELECT id FROM messages WHERE chat = ?1 AND from_me = 0 AND timestamp > ?2
                   AND (mentions <> '[]' OR quoted IS NOT NULL)
                 ORDER BY timestamp DESC, COALESCE(history_order, 9223372036854775807) DESC, rowid DESC LIMIT ?3",
            )?
            .query_map(params![chat, written, LOOK_BACK], |row| row.get(0))?
            .collect::<Result<_>>()?;
        for id in candidates {
            let Some(message) = self.message(chat, &id)? else { continue };
            // A word to everyone is not one to us
            let named = message.mentions.iter().any(|mention| !is_everyone(mention) && names_us(mention, ours));
            let answers = message.quoted.as_ref().is_some_and(|quoted| ours.contains(&quoted.sender.as_str()));
            if (named || answers) && !matches!(message.content, Content::Revoked) && !answered_by_reaction(&message) {
                return Ok(Some(message));
            }
        }
        Ok(None)
    }

    /// Messages read here whose senders have not heard of it.
    pub fn put_untold(&self, chat: &str, ids: &[(String, String)]) -> Result<()> {
        let mut statement =
            self.connection.prepare_cached("INSERT OR IGNORE INTO untold (chat, id, sender) VALUES (?1, ?2, ?3)")?;
        for (id, sender) in ids {
            statement.execute(params![chat, id, sender])?;
        }
        Ok(())
    }

    /// Those of a chat, which count as told from now on.
    pub fn take_untold(&self, chat: &str) -> Result<Vec<(String, String)>> {
        let ids = self
            .connection
            .prepare("SELECT id, sender FROM untold WHERE chat = ?1")?
            .query_map([chat], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;
        self.connection.execute("DELETE FROM untold WHERE chat = ?1", [chat])?;
        Ok(ids)
    }

    pub fn has_untold(&self, chat: &str) -> Result<bool> {
        self.connection
            .prepare_cached("SELECT EXISTS (SELECT 1 FROM untold WHERE chat = ?1)")?
            .query_row([chat], |row| row.get(0))
    }
}

fn answered_by_reaction(message: &Message) -> bool {
    message.reactions.iter().any(|reaction| reaction.from_me && !reaction.emoji.is_empty())
}

/// Everything here follows the messages of a privacy id into the chat of its phone number.
pub(super) fn follow(transaction: &Batch<'_>, source: &str, target: &str) -> Result<()> {
    for (table, columns) in [
        ("reminders", "id, at, told"),
        ("untold", "id, sender"),
        ("versions", "id, at, text, mentions"),
        ("deleted_messages", super::deleted::COLUMNS),
    ] {
        transaction.execute(
            &format!(
                "INSERT OR IGNORE INTO {table} (chat, {columns}) SELECT ?2, {columns} FROM {table}
                 WHERE chat = ?1 AND (id = '' OR id IN (SELECT id FROM messages WHERE chat = ?2))"
            ),
            params![source, target],
        )?;
        transaction.execute(&format!("DELETE FROM {table} WHERE chat = ?1"), [source])?;
    }
    transaction.execute(
        "INSERT OR IGNORE INTO marked (mark, chat, id, at) SELECT mark, ?2, id, at FROM marked
         WHERE chat = ?1 AND id IN (SELECT id FROM messages WHERE chat = ?2)",
        params![source, target],
    )?;
    transaction.execute("DELETE FROM marked WHERE chat = ?1", [source])?;
    transaction.execute(
        "INSERT INTO answered (chat, through) SELECT ?2, through FROM answered WHERE chat = ?1
         ON CONFLICT (chat) DO UPDATE SET through = MAX(through, excluded.through)",
        params![source, target],
    )?;
    transaction.execute("DELETE FROM answered WHERE chat = ?1", [source])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Delivery, Quoted, Reaction};

    const EMMA: &str = "447700900101@s.whatsapp.net";
    const GROUP: &str = "1@g.us";
    const ME: &str = "491700000001@s.whatsapp.net";

    fn message(chat: &str, id: &str, at: i64, sender: &str, text: &str) -> Message {
        Message {
            id: id.into(),
            chat: chat.into(),
            sender: sender.into(),
            sender_name: None,
            from_me: sender == ME,
            timestamp: at,
            history_order: None,
            content: Content::text(text),
            status: Delivery::None,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        }
    }

    fn archive() -> Archive {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(EMMA, "Emma").unwrap();
        archive.ensure_chat(GROUP, "Hike").unwrap();
        archive
    }

    fn put(archive: &Archive, message: Message) {
        archive.insert_message(&message, None).unwrap();
    }

    fn waits(archive: &Archive, chat: &str) -> Option<String> {
        archive.unanswered(chat, &[ME], 0).unwrap().map(|(id, _)| id)
    }

    #[test]
    fn a_reminder_moves_and_goes_with_its_message() {
        let archive = archive();
        put(&archive, message(EMMA, "a", 10, EMMA, "The address?"));
        assert!(!archive.put_reminder(EMMA, "gone", 50).unwrap());
        assert!(archive.put_reminder(EMMA, "a", 50).unwrap());
        archive.told_reminder(EMMA, "a").unwrap();
        assert!(archive.reminders().unwrap()[0].told);
        // Later once more
        assert!(archive.put_reminder(EMMA, "a", 90).unwrap());
        let reminders = archive.reminders().unwrap();
        assert_eq!((reminders.len(), reminders[0].at, reminders[0].told), (1, 90, false));
        archive.set_content(EMMA, "a", &Content::Revoked, false).unwrap();
        assert!(archive.reminders().unwrap().is_empty());
    }

    #[test]
    fn a_reminder_of_a_whole_chat_stays_until_the_chat_is_deleted() {
        let archive = archive();
        assert!(!archive.put_reminder("nobody", "", 50).unwrap());
        put(&archive, message(EMMA, "a", 10, EMMA, "The address?"));
        assert!(archive.put_reminder(EMMA, "", 50).unwrap());
        assert!(archive.put_reminder(EMMA, "a", 40).unwrap());
        archive.told_reminder(EMMA, "").unwrap();
        let of_it = || {
            let list = archive.reminders().unwrap();
            list.into_iter().map(|one| (one.chat, one.message.is_some(), one.told)).collect::<Vec<_>>()
        };
        assert_eq!(of_it(), [(EMMA.to_owned(), true, false), (EMMA.to_owned(), false, true)]);
        archive.delete_message(EMMA, "a").unwrap();
        assert_eq!(of_it(), [(EMMA.to_owned(), false, true)]);
        archive.connection.execute("DELETE FROM chats WHERE id = ?1", [EMMA]).unwrap();
        assert!(of_it().is_empty());
    }

    #[test]
    fn tags_are_renamed_and_deleted_with_what_they_were_on() {
        let archive = archive();
        for (id, at) in [("a", 10), ("b", 20)] {
            put(&archive, message(EMMA, id, at, EMMA, id));
        }
        let mark = |id: &str, name: &str| Mark { id: id.into(), name: name.into(), colour: "#ff0000".into() };
        archive.put_mark(&mark("1", "Recipe")).unwrap();
        archive.put_mark(&mark("2", "Address")).unwrap();
        archive.put_mark(&mark("1", "Recipes")).unwrap();
        assert_eq!(archive.marks().unwrap().iter().map(|mark| mark.name.as_str()).collect::<Vec<_>>(), ["Recipes", "Address"]);
        for (mark, id) in [("2", "a"), ("1", "a"), ("1", "b"), ("1", "gone"), ("3", "a")] {
            archive.mark_message(mark, EMMA, id, true, 5).unwrap();
        }
        assert_eq!(archive.marked().unwrap().len(), 3);
        let found: Vec<_> = archive.marked_with("1", 10).unwrap().into_iter().map(|one| one.message.id).collect();
        assert_eq!(found, ["b", "a"]);
        archive.mark_message("1", EMMA, "b", false, 5).unwrap();
        archive.delete_mark("2").unwrap();
        assert_eq!(archive.marked().unwrap(), [(EMMA.to_owned(), "a".to_owned(), "1".to_owned())]);
    }

    #[test]
    fn earlier_words_of_a_message_stay_until_it_is_deleted() {
        let archive = archive();
        put(&archive, message(EMMA, "a", 10, EMMA, "at six"));
        for (text, at) in [("at seven", 20), ("at seven", 21), ("at eight", 30)] {
            let content = Content::text(text);
            archive.keep_version(EMMA, "a", &content, &[], at).unwrap();
            archive.set_edited_content(EMMA, "a", &content, &[]).unwrap();
        }
        let versions: Vec<_> = archive.versions(EMMA, "a").unwrap().into_iter().map(|one| (one.at, one.text)).collect();
        assert_eq!(versions, [(10, "at six".into()), (20, "at seven".into()), (30, "at eight".into())]);
        archive.set_content(EMMA, "a", &Content::Revoked, false).unwrap();
        assert!(archive.versions(EMMA, "a").unwrap().is_empty());
        // One that was edited before anybody kept anything
        put(&archive, Message { edited: true, ..message(EMMA, "b", 40, EMMA, "second") });
        archive.keep_version(EMMA, "b", &Content::text("third"), &[], 50).unwrap();
        assert_eq!(archive.versions(EMMA, "b").unwrap()[0].at, 0);
    }

    #[test]
    fn the_last_word_of_a_person_waits_for_an_answer() {
        let archive = archive();
        assert_eq!(waits(&archive, EMMA), None);
        put(&archive, message(EMMA, "a", 10, EMMA, "Are you there?"));
        assert_eq!(waits(&archive, EMMA).as_deref(), Some("a"));
        put(&archive, message(EMMA, "b", 20, ME, "Yes"));
        assert_eq!(waits(&archive, EMMA), None);
        // A thumb is an answer
        let liked = Reaction { sender: ME.into(), from_me: true, emoji: "👍".into() };
        put(&archive, Message { reactions: vec![liked], ..message(EMMA, "c", 30, EMMA, "See you at 7") });
        assert_eq!(waits(&archive, EMMA), None);
        put(&archive, message(EMMA, "d", 40, EMMA, "Or at 8?"));
        put(&archive, Message { content: Content::Revoked, ..message(EMMA, "e", 50, EMMA, "") });
        assert_eq!(waits(&archive, EMMA).as_deref(), Some("d"));
        archive.put_answered(EMMA, 40).unwrap();
        assert_eq!(waits(&archive, EMMA), None);
        put(&archive, message(EMMA, "f", 60, EMMA, "Hello?"));
        assert_eq!(waits(&archive, EMMA).as_deref(), Some("f"));
        let call = |status| Content::Call { video: false, status, duration: 0, group: false, participants: None };
        put(&archive, Message { content: call(CallStatus::Answered), ..message(EMMA, "g", 70, EMMA, "") });
        assert_eq!(waits(&archive, EMMA), None);
        put(&archive, Message { content: call(CallStatus::Missed), ..message(EMMA, "h", 80, EMMA, "") });
        assert_eq!(waits(&archive, EMMA).as_deref(), Some("h"));
    }

    #[test]
    fn a_group_only_waits_if_somebody_means_us() {
        let archive = archive();
        let mention = |id: &str| MentionRef { user: id.split('@').next().unwrap().into(), id: id.into() };
        put(&archive, message(GROUP, "a", 10, EMMA, "Morning"));
        put(&archive, Message { mentions: vec![crate::mentions::everyone_ref()], ..message(GROUP, "b", 11, EMMA, "@all") });
        assert_eq!(waits(&archive, GROUP), None);
        put(&archive, Message { mentions: vec![mention(ME)], ..message(GROUP, "c", 12, EMMA, "@you?") });
        put(&archive, message(GROUP, "d", 13, EMMA, "Anybody else?"));
        assert_eq!(waits(&archive, GROUP).as_deref(), Some("c"));
        put(&archive, message(GROUP, "e", 14, ME, "Yes, me"));
        assert_eq!(waits(&archive, GROUP), None);
        let quoted = Quoted {
            chat: None,
            id: "e".into(),
            sender: ME.into(),
            sender_name: None,
            summary: "Yes, me".into(),
            labelled: Some(false),
            mentions: Vec::new(),
        };
        put(&archive, Message { quoted: Some(quoted), ..message(GROUP, "f", 15, EMMA, "Great, when?") });
        assert_eq!(waits(&archive, GROUP).as_deref(), Some("f"));
    }

    #[test]
    fn what_was_read_quietly_is_told_once() {
        let archive = archive();
        put(&archive, message(EMMA, "a", 10, EMMA, "one"));
        put(&archive, message(EMMA, "b", 20, EMMA, "two"));
        let ids = [("a".to_owned(), EMMA.to_owned()), ("b".to_owned(), EMMA.to_owned())];
        archive.put_untold(EMMA, &ids).unwrap();
        archive.put_untold(EMMA, &ids[..1]).unwrap();
        assert!(archive.has_untold(EMMA).unwrap());
        assert_eq!(archive.take_untold(EMMA).unwrap(), ids);
        assert!(!archive.has_untold(EMMA).unwrap());
    }

    #[test]
    fn marks_follow_a_person_from_the_privacy_id_to_the_number() {
        let archive = Archive::in_memory().unwrap();
        const LID: &str = "77@lid";
        archive.ensure_chat(LID, "Emma").unwrap();
        put(&archive, message(LID, "a", 10, LID, "at six"));
        archive.put_mark(&Mark { id: "1".into(), name: "Plans".into(), colour: "#00f".into() }).unwrap();
        archive.mark_message("1", LID, "a", true, 11).unwrap();
        archive.put_reminder(LID, "a", 99).unwrap();
        archive.put_reminder(LID, "", 100).unwrap();
        archive.keep_version(LID, "a", &Content::text("at seven"), &[], 20).unwrap();
        archive.put_untold(LID, &[("a".into(), LID.into())]).unwrap();
        archive.put_lid("77", "447700900101").unwrap();
        assert_eq!(archive.marked().unwrap(), [(EMMA.to_owned(), "a".to_owned(), "1".to_owned())]);
        let reminders: Vec<_> = archive.reminders().unwrap().into_iter().map(|one| (one.chat, one.at)).collect();
        assert_eq!(reminders, [(EMMA.to_owned(), 99), (EMMA.to_owned(), 100)]);
        assert_eq!(archive.versions(EMMA, "a").unwrap().len(), 2);
        assert!(archive.has_untold(EMMA).unwrap());
    }
}
