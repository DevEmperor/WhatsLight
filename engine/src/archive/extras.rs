//! What WhatsLight keeps beside ZapFast's tables: what happened in a chat, answers to events, messages that wait for
//! their time, who saw a status update, and the numbers channels give their posts.

use rusqlite::{OptionalExtension, params};

use super::{Archive, Result};
use crate::model::{Label, Message};
use crate::more::{Answer, Hunt, Notice, Scheduled, StatusView, StoredFile};

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS notices (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    kind TEXT NOT NULL,
    who TEXT NOT NULL,
    whom TEXT NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (chat, id)
);
CREATE TABLE IF NOT EXISTS event_creators (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    creator TEXT NOT NULL,
    PRIMARY KEY (chat, id)
);
CREATE TABLE IF NOT EXISTS event_answers (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    person TEXT NOT NULL,
    answer TEXT NOT NULL,
    guests INTEGER NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (chat, id, person)
);
CREATE TABLE IF NOT EXISTS scheduled (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    text TEXT NOT NULL,
    reveal TEXT,
    PRIMARY KEY (chat, id)
);
CREATE TABLE IF NOT EXISTS muted_status (person TEXT PRIMARY KEY);
CREATE TABLE IF NOT EXISTS status_views (
    id TEXT NOT NULL,
    person TEXT NOT NULL,
    at INTEGER NOT NULL,
    reaction TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (id, person)
);
CREATE TABLE IF NOT EXISTS status_reads (
    id TEXT PRIMARY KEY,
    at INTEGER NOT NULL,
    address TEXT NOT NULL DEFAULT '',
    elsewhere INTEGER NOT NULL DEFAULT 0,
    waits INTEGER NOT NULL DEFAULT 0,
    tell INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS channel_posts (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    server INTEGER NOT NULL,
    views INTEGER,
    reactions TEXT NOT NULL DEFAULT '[]',
    mine TEXT NOT NULL DEFAULT '',
    votes TEXT NOT NULL DEFAULT '[]',
    vote TEXT NOT NULL DEFAULT '[]',
    PRIMARY KEY (chat, id)
);
CREATE TABLE IF NOT EXISTS member_tags (
    chat TEXT NOT NULL,
    person TEXT NOT NULL,
    tag TEXT NOT NULL,
    PRIMARY KEY (chat, person)
);
CREATE TRIGGER IF NOT EXISTS delete_extras AFTER DELETE ON messages BEGIN
    DELETE FROM event_creators WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM event_answers WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM kept_messages WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM channel_posts WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS delete_chat_extras AFTER DELETE ON chats BEGIN
    DELETE FROM notices WHERE chat = OLD.id;
    DELETE FROM scheduled WHERE chat = OLD.id;
END;
";

/// Tables without a chat of their own, emptied with the account.
pub(super) const CLEAR: &str = "
DELETE FROM outbox; DELETE FROM kept_messages; DELETE FROM notices; DELETE FROM event_creators;
DELETE FROM event_answers; DELETE FROM scheduled; DELETE FROM muted_status; DELETE FROM status_views;
DELETE FROM status_reads; DELETE FROM channel_posts; DELETE FROM member_tags;
";

/// More than anybody scrolls through.
const NOTICE_LIMIT: i64 = 1000;

/// An answer to an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventAnswer {
    pub person: String,
    pub answer: Answer,
    pub guests: i32,
    pub at: i64,
}

/// A status update seen here, of which WhatsApp has not heard yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusRead {
    pub id: String,
    /// Whose it is, as it is filed here
    pub person: String,
    /// Whose it is, as WhatsApp said. Empty if it came before this was kept.
    pub address: String,
    /// Whether they are to know as well, and not only our other devices
    pub tell: bool,
}

/// What a channel counts for one post.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelPost {
    pub server: u64,
    pub views: Option<u64>,
    pub reactions: Vec<(String, u64)>,
    /// Our own reaction
    pub mine: String,
    /// How often each answer of a poll was chosen, by the hash of its text
    pub votes: Vec<(String, u64)>,
    /// The answers we chose
    pub vote: Vec<String>,
}

fn answer(name: &str) -> Answer {
    match name {
        "going" => Answer::Going,
        "maybe" => Answer::Maybe,
        _ => Answer::NotGoing,
    }
}

impl Archive {
    /// The first message of a chat from this moment on, or its last one if nothing came after that. With its time, and
    /// whether the chat begins with it.
    pub fn message_of_day(&self, chat: &str, from: i64) -> Result<Option<(String, i64, bool)>> {
        let one = |query: &str, from: i64| {
            self.connection
                .query_row(query, params![chat, from], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))
                .optional()
        };
        let after = "SELECT id, timestamp FROM messages WHERE chat = ?1 AND timestamp >= ?2
             ORDER BY timestamp ASC, COALESCE(history_order, 9223372036854775807) ASC, rowid ASC LIMIT 1";
        let before = "SELECT id, timestamp FROM messages WHERE chat = ?1 AND timestamp < ?2
             ORDER BY timestamp DESC, COALESCE(history_order, 9223372036854775807) DESC, rowid DESC LIMIT 1";
        let earlier = one(before, from)?;
        let first = one(after, from)?.map(|(id, at)| (id, at, earlier.is_none()));
        Ok(first.or(earlier.map(|(id, at)| (id, at, false))))
    }

    /// Keeps a notice. False if it is known already.
    pub fn put_notice(&self, chat: &str, notice: &Notice) -> Result<bool> {
        let added = self.connection.execute(
            "INSERT OR IGNORE INTO notices (chat, id, at, kind, who, whom, text) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![chat, notice.id, notice.at, notice.kind, notice.who, notice.whom.join(" "), notice.text],
        )?;
        Ok(added > 0)
    }

    /// The newest notices of a chat, oldest first.
    pub fn notices(&self, chat: &str) -> Result<Vec<Notice>> {
        let mut statement = self.connection.prepare(
            "SELECT id, at, kind, who, whom, text FROM notices WHERE chat = ?1 ORDER BY at DESC, rowid DESC LIMIT ?2",
        )?;
        let rows = statement.query_map(params![chat, NOTICE_LIMIT], |row| {
            let whom: String = row.get(4)?;
            Ok(Notice {
                id: row.get(0)?,
                at: row.get(1)?,
                kind: row.get(2)?,
                who: row.get(3)?,
                whom: whom.split_whitespace().map(str::to_owned).collect(),
                text: row.get(5)?,
            })
        })?;
        let mut notices = rows.collect::<Result<Vec<_>>>()?;
        notices.reverse();
        Ok(notices)
    }

    /// Notices go with the messages they stood between.
    pub fn clear_notices(&self, chat: &str, through: i64) -> Result<()> {
        self.connection.execute("DELETE FROM notices WHERE chat = ?1 AND at <= ?2", params![chat, through])?;
        Ok(())
    }

    /// Empties a chat except for its starred messages. Returns the files nobody needs any more.
    pub fn clear_unstarred(&self, chat: &str, through: i64) -> Result<Vec<std::path::PathBuf>> {
        const GONE: &str = "timestamp <= ?2 AND NOT EXISTS (SELECT 1 FROM stars
            WHERE stars.chat = messages.chat AND stars.id = messages.id AND stars.starred = 1)";
        let transaction = super::Batch::begin(&self.connection)?;
        self.connection.execute(
            "INSERT INTO chat_removals (chat, through) VALUES (?1, ?2)
             ON CONFLICT(chat) DO UPDATE SET through = MAX(through, excluded.through)",
            params![chat, through],
        )?;
        let media = self.cached_media(
            "m.chat = ?1 AND m.timestamp <= ?2 AND NOT EXISTS (SELECT 1 FROM stars
                WHERE stars.chat = m.chat AND stars.id = m.id AND stars.starred = 1)",
            params![chat, through],
        )?;
        self.connection.execute(&format!("DELETE FROM messages WHERE chat = ?1 AND {GONE}"), params![chat, through])?;
        self.connection.execute(
            "UPDATE chats SET unread = 0, marked_unread = 0, pending_read = NULL, pending_unread = NULL WHERE id = ?1",
            params![chat],
        )?;
        self.clear_notices(chat, through)?;
        transaction.commit()?;
        Ok(media)
    }

    /// Under which address an event was made. Answers are encrypted for it.
    pub fn put_event_creator(&self, chat: &str, id: &str, creator: &str) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO event_creators (chat, id, creator) VALUES (?1, ?2, ?3)",
            params![chat, id, creator],
        )?;
        Ok(())
    }

    pub fn event_creator(&self, chat: &str, id: &str) -> Result<Option<String>> {
        self.connection
            .query_row("SELECT creator FROM event_creators WHERE chat = ?1 AND id = ?2", params![chat, id], |row| {
                row.get(0)
            })
            .optional()
    }

    /// Keeps the newest answer of a person.
    pub fn put_event_answer(&self, chat: &str, id: &str, given: &EventAnswer) -> Result<()> {
        self.connection.execute(
            "INSERT INTO event_answers (chat, id, person, answer, guests, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (chat, id, person) DO UPDATE SET answer = excluded.answer, guests = excluded.guests,
                at = excluded.at WHERE excluded.at >= at",
            params![chat, id, given.person, given.answer.name(), given.guests, given.at],
        )?;
        Ok(())
    }

    pub fn event_answers(&self, chat: &str, id: &str) -> Result<Vec<EventAnswer>> {
        let mut statement = self
            .connection
            .prepare("SELECT person, answer, guests, at FROM event_answers WHERE chat = ?1 AND id = ?2 ORDER BY at")?;
        let rows = statement.query_map(params![chat, id], |row| {
            let name: String = row.get(1)?;
            Ok(EventAnswer { person: row.get(0)?, answer: answer(&name), guests: row.get(2)?, at: row.get(3)? })
        })?;
        rows.collect()
    }

    pub fn put_scheduled(&self, message: &Scheduled) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO scheduled (chat, id, at, text, reveal) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![message.chat, message.id, message.at, message.text, message.reveal],
        )?;
        Ok(())
    }

    pub fn take_scheduled(&self, chat: &str, id: &str) -> Result<bool> {
        Ok(self.connection.execute("DELETE FROM scheduled WHERE chat = ?1 AND id = ?2", params![chat, id])? > 0)
    }

    /// Messages that wait for their time, the next one first.
    pub fn scheduled(&self) -> Result<Vec<Scheduled>> {
        let mut statement =
            self.connection.prepare("SELECT chat, id, at, text, reveal FROM scheduled ORDER BY at, rowid")?;
        let rows = statement.query_map([], |row| {
            Ok(Scheduled { chat: row.get(0)?, id: row.get(1)?, at: row.get(2)?, text: row.get(3)?, reveal: row.get(4)? })
        })?;
        rows.collect()
    }

    pub fn mute_status(&self, person: &str, on: bool) -> Result<()> {
        let sql = if on {
            "INSERT OR IGNORE INTO muted_status (person) VALUES (?1)"
        } else {
            "DELETE FROM muted_status WHERE person = ?1"
        };
        self.connection.execute(sql, params![person])?;
        Ok(())
    }

    pub fn muted_status(&self) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare("SELECT person FROM muted_status")?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    }

    /// Notes who saw one of our own status updates. False if it is not ours or known already.
    pub fn put_status_view(&self, id: &str, person: &str, at: i64) -> Result<bool> {
        let added = self.connection.execute(
            "INSERT OR IGNORE INTO status_views (id, person, at)
             SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM statuses WHERE id = ?1 AND from_me = 1)",
            params![id, person, at],
        )?;
        Ok(added > 0)
    }

    pub fn react_status_view(&self, id: &str, person: &str, emoji: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE status_views SET reaction = ?3 WHERE id = ?1 AND person = ?2",
            params![id, person, emoji],
        )?;
        Ok(())
    }

    pub fn status_views(&self, id: &str) -> Result<Vec<StatusView>> {
        // Updates live for a day, so do their viewers
        self.connection.execute("DELETE FROM status_views WHERE id NOT IN (SELECT id FROM statuses)", [])?;
        let mut statement =
            self.connection.prepare("SELECT person, at, reaction FROM status_views WHERE id = ?1 ORDER BY at DESC")?;
        let rows = statement
            .query_map([id], |row| Ok(StatusView { person: row.get(0)?, at: row.get(1)?, reaction: row.get(2)? }))?;
        rows.collect()
    }

    /// Keeps the address an update came from, which its receipt has to go back to.
    pub fn put_status_address(&self, id: &str, address: &str, at: i64) -> Result<()> {
        self.connection.execute(
            "INSERT INTO status_reads (id, at, address) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET address = excluded.address",
            params![id, at, address],
        )?;
        Ok(())
    }

    /// Notes that WhatsApp is to hear of an update that was seen here.
    pub fn queue_status_read(&self, id: &str, tell: bool, at: i64) -> Result<()> {
        self.connection.execute(
            "INSERT INTO status_reads (id, at, waits, tell) VALUES (?1, ?2, 1, ?3)
             ON CONFLICT (id) DO UPDATE SET waits = 1, tell = excluded.tell",
            params![id, at, tell],
        )?;
        Ok(())
    }

    /// Updates that were seen here and of which WhatsApp has not heard yet, the oldest first.
    pub fn waiting_status_reads(&self) -> Result<Vec<StatusRead>> {
        let mut statement = self.connection.prepare_cached(
            "SELECT status_reads.id, statuses.sender, address, tell FROM status_reads
             JOIN statuses ON statuses.id = status_reads.id WHERE waits = 1 AND from_me = 0 ORDER BY timestamp, status_reads.id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(StatusRead { id: row.get(0)?, person: row.get(1)?, address: row.get(2)?, tell: row.get(3)? })
        })?;
        rows.collect()
    }

    pub fn status_read_sent(&self, id: &str) -> Result<()> {
        self.connection.execute("UPDATE status_reads SET waits = 0 WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Another device of ours has shown an update. True if it was new here. One that has not arrived yet is known to be
    /// seen as soon as it does.
    pub fn status_read_elsewhere(&self, id: &str, at: i64) -> Result<bool> {
        self.connection.execute(
            "INSERT INTO status_reads (id, at, elsewhere) VALUES (?1, ?2, 1)
             ON CONFLICT (id) DO UPDATE SET elsewhere = 1, waits = 0",
            params![id, at],
        )?;
        let changed = self
            .connection
            .execute("UPDATE statuses SET viewed = 1 WHERE id = ?1 AND viewed = 0 AND from_me = 0", [id])?;
        Ok(changed > 0)
    }

    pub fn was_status_read_elsewhere(&self, id: &str) -> Result<bool> {
        self.connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM status_reads WHERE id = ?1 AND elsewhere = 1)",
            [id],
            |row| row.get(0),
        )
    }

    /// Updates are gone after a day, and with them what was kept about seeing them.
    pub fn prune_status_reads(&self, before: i64) -> Result<()> {
        self.connection.execute(
            "DELETE FROM status_reads WHERE at < ?1 AND id NOT IN (SELECT id FROM statuses)",
            [before],
        )?;
        Ok(())
    }

    /// Forgets the name somebody had in the address book.
    pub fn forget_contact_name(&self, id: &str) -> Result<()> {
        self.connection.execute("UPDATE contacts SET full_name = NULL, saved = 0 WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Keeps what a channel says about a post, but not our own reaction, which it does not name.
    pub fn put_channel_post(&self, chat: &str, id: &str, post: &ChannelPost) -> Result<()> {
        self.connection.execute(
            "INSERT INTO channel_posts (chat, id, server, views, reactions, votes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (chat, id) DO UPDATE SET server = excluded.server,
                views = coalesce(excluded.views, views), reactions = excluded.reactions,
                votes = CASE excluded.votes WHEN '[]' THEN votes ELSE excluded.votes END",
            params![
                chat,
                id,
                post.server as i64,
                post.views.map(|views| views as i64),
                serde_json::to_string(&post.reactions).unwrap_or_default(),
                serde_json::to_string(&post.votes).unwrap_or_default()
            ],
        )?;
        Ok(())
    }

    pub fn react_channel_post(&self, chat: &str, id: &str, emoji: &str) -> Result<()> {
        self.connection
            .execute("UPDATE channel_posts SET mine = ?3 WHERE chat = ?1 AND id = ?2", params![chat, id, emoji])?;
        Ok(())
    }

    pub fn vote_channel_post(&self, chat: &str, id: &str, vote: &[String]) -> Result<()> {
        self.connection.execute(
            "UPDATE channel_posts SET vote = ?3 WHERE chat = ?1 AND id = ?2",
            params![chat, id, serde_json::to_string(vote).unwrap_or_default()],
        )?;
        Ok(())
    }

    pub fn channel_post(&self, chat: &str, id: &str) -> Result<Option<ChannelPost>> {
        self.connection
            .query_row(
                "SELECT server, views, reactions, mine, votes, vote FROM channel_posts WHERE chat = ?1 AND id = ?2",
                params![chat, id],
                |row| {
                    let reactions: String = row.get(2)?;
                    let votes: String = row.get(4)?;
                    let vote: String = row.get(5)?;
                    Ok(ChannelPost {
                        votes: serde_json::from_str(&votes).unwrap_or_default(),
                        vote: serde_json::from_str(&vote).unwrap_or_default(),
                        server: row.get::<_, i64>(0)? as u64,
                        views: row.get::<_, Option<i64>>(1)?.map(|views| views as u64),
                        reactions: serde_json::from_str(&reactions).unwrap_or_default(),
                        mine: row.get(3)?,
                    })
                },
            )
            .optional()
    }

    /// The message behind the number a channel gave a post.
    pub fn channel_post_id(&self, chat: &str, server: u64) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT id FROM channel_posts WHERE chat = ?1 AND server = ?2",
                params![chat, server as i64],
                |row| row.get(0),
            )
            .optional()
    }

    /// The smallest number of a post we have, to ask for older ones.
    pub fn oldest_channel_post(&self, chat: &str) -> Result<Option<u64>> {
        self.connection
            .query_row("SELECT min(server) FROM channel_posts WHERE chat = ?1", params![chat], |row| {
                Ok(row.get::<_, Option<i64>>(0)?.map(|server| server as u64))
            })
    }

    /// The tag somebody has in a group, none if it is empty.
    pub fn put_member_tag(&self, chat: &str, person: &str, tag: &str) -> Result<()> {
        if tag.trim().is_empty() {
            self.connection
                .execute("DELETE FROM member_tags WHERE chat = ?1 AND person = ?2", params![chat, person])?;
        } else {
            self.connection.execute(
                "INSERT INTO member_tags (chat, person, tag) VALUES (?1, ?2, ?3)
                 ON CONFLICT (chat, person) DO UPDATE SET tag = excluded.tag",
                params![chat, person, tag.trim()],
            )?;
        }
        Ok(())
    }

    pub fn member_tags(&self, chat: &str) -> Result<Vec<(String, String)>> {
        let mut statement = self.connection.prepare("SELECT person, tag FROM member_tags WHERE chat = ?1")?;
        let rows = statement.query_map([chat], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    }

    /// Adds or changes a list of chats under the id WhatsApp knows it by.
    pub fn put_list(&self, id: &str, name: &str, order: Option<i64>) -> Result<()> {
        self.connection.execute(
            "INSERT INTO local_labels (id, name, color, created_at)
             VALUES (?1, ?2, ?3, coalesce(?4, (SELECT coalesce(max(created_at), 0) + 1 FROM local_labels)))
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, created_at = coalesce(?4, created_at)",
            params![id, name, super::labels::DEFAULT_COLOR, order],
        )?;
        Ok(())
    }

    pub fn put_in_list(&self, id: &str, chat: &str, on: bool) -> Result<bool> {
        let sql = if on {
            "INSERT OR IGNORE INTO local_chat_labels (chat, label) VALUES (?1, ?2)"
        } else {
            "DELETE FROM local_chat_labels WHERE chat = ?1 AND label = ?2"
        };
        Ok(self.connection.execute(sql, params![chat, id])? > 0)
    }

    pub fn list_members(&self, id: &str) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare("SELECT chat FROM local_chat_labels WHERE label = ?1")?;
        let rows = statement.query_map([id], |row| row.get(0))?;
        rows.collect()
    }

    /// The next free number for a list. WhatsApp numbers them all, and the first twenty are its own.
    pub fn next_list(&self) -> Result<String> {
        let highest = self.labels()?.iter().filter_map(|Label { id, .. }| id.parse::<u32>().ok()).max();
        Ok(highest.map_or(21, |highest| highest.max(20) + 1).to_string())
    }

    /// Finds messages by their words, kind, sender and time, the newest first.
    pub fn hunt(&self, hunt: &Hunt, me: &[String], limit: usize) -> Result<Vec<Message>> {
        let kind = match hunt.kind.as_str() {
            "image" => "json_extract(content, '$.kind') = 'image'",
            "video" => "json_extract(content, '$.kind') = 'video' AND NOT json_extract(content, '$.gif')",
            "gif" => "json_extract(content, '$.kind') = 'video' AND json_extract(content, '$.gif')",
            "audio" => "json_extract(content, '$.kind') = 'audio' AND NOT json_extract(content, '$.voice_note')",
            "voice" => "json_extract(content, '$.kind') = 'audio' AND json_extract(content, '$.voice_note')",
            "document" => "json_extract(content, '$.kind') = 'document'",
            "poll" => "json_extract(content, '$.kind') = 'poll'",
            "sticker" => "json_extract(content, '$.kind') = 'sticker'",
            "contact" => "json_extract(content, '$.kind') = 'contact'",
            "location" => "json_extract(content, '$.kind') IN ('location', 'livelocation')",
            "event" => "json_extract(content, '$.kind') = 'unsupported' AND json_extract(content, '$.what') = 'event'",
            "link" => {
                "json_extract(content, '$.kind') = 'text' AND (json_extract(content, '$.preview') IS NOT NULL
                    OR json_extract(content, '$.text') LIKE '%http://%'
                    OR json_extract(content, '$.text') LIKE '%https://%' OR json_extract(content, '$.text') LIKE '%www.%')"
            }
            _ => "json_extract(content, '$.kind') NOT IN ('disappearing_timer', 'call')",
        };
        let kind = if hunt.kind == "media" {
            "json_extract(content, '$.kind') IN ('image', 'video') AND NOT coalesce(json_extract(content, '$.gif'), 0)"
        } else {
            kind
        };
        let order = match hunt.order.as_str() {
            "old" => "timestamp, COALESCE(history_order, 9223372036854775807), rowid",
            "big" => "coalesce(json_extract(content, '$.media.size'), 0) DESC, timestamp DESC, rowid DESC",
            _ => "timestamp DESC, COALESCE(history_order, 9223372036854775807) DESC, rowid DESC",
        };
        let mine = hunt.sender == "me" || me.contains(&hunt.sender);
        let needle = super::search_pattern(&hunt.text);
        let question = super::index::question(&hunt.text);
        let sql = format!(
            "SELECT {} FROM messages
             WHERE {} AND (?1 = '' OR chat = ?1) AND timestamp >= ?2 AND timestamp < ?3 AND json_valid(content)
               AND (?4 = '' OR (?5 AND from_me = 1) OR (NOT ?5 AND from_me = 0 AND sender = ?4))
               AND {kind}
               AND (?6 IS NULL OR {} LIKE ?6 ESCAPE '\\')
               AND (?1 != '' OR NOT EXISTS (SELECT 1 FROM chats c WHERE c.id = messages.chat AND c.locked = 1))
             ORDER BY {order} LIMIT ?7 OFFSET ?8",
            super::SEARCH_COLUMNS,
            super::index::condition(&question, 9),
            super::SEARCHED_TEXT
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(
            params![
                hunt.chat,
                hunt.from.unwrap_or(i64::MIN),
                hunt.until.unwrap_or(i64::MAX),
                hunt.sender,
                mine,
                needle,
                limit as i64,
                hunt.skip as i64,
                question
            ],
            super::searched_message,
        )?;
        rows.collect()
    }

    /// Every message with a file on this computer, newest first. The size is what the sender said.
    pub fn stored_files(&self) -> Result<Vec<StoredFile>> {
        let mut statement = self.connection.prepare(
            "SELECT chat, id, timestamp, json_extract(content, '$.kind'), json_extract(content, '$.media.path') AS path,
                    coalesce(json_extract(content, '$.file_name'), ''), rowid AS place
             FROM messages WHERE json_valid(content) AND path IS NOT NULL
             UNION ALL
             SELECT chat, id, timestamp, json_extract(content, '$.kind'), json_extract(content, '$.media.path') AS path,
                    coalesce(json_extract(content, '$.file_name'), ''), rowid AS place
             FROM deleted_messages WHERE path IS NOT NULL
             ORDER BY timestamp DESC, place DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let kind: Option<String> = row.get(3)?;
            Ok(StoredFile {
                chat: row.get(0)?,
                id: row.get(1)?,
                at: row.get(2)?,
                kind: kind.unwrap_or_default(),
                path: row.get::<_, String>(4)?.into(),
                name: row.get(5)?,
                size: 0,
            })
        })?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Content, Delivery};

    const CHAT: &str = "1@g.us";

    fn message(id: &str, at: i64, sender: &str, content: Content) -> Message {
        Message {
            id: id.into(),
            chat: CHAT.into(),
            sender: sender.into(),
            sender_name: None,
            from_me: sender == "me@lid",
            timestamp: at,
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
            thumbnail: None,
        }
    }

    fn archive() -> Archive {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        archive
    }

    #[test]
    fn a_member_has_one_tag_in_a_group() {
        let archive = archive();
        archive.put_member_tag(CHAT, "a@lid", "Tenor").unwrap();
        archive.put_member_tag(CHAT, "a@lid", " Treasurer ").unwrap();
        archive.put_member_tag("2@g.us", "a@lid", "Goalkeeper").unwrap();
        assert_eq!(archive.member_tags(CHAT).unwrap(), [("a@lid".to_owned(), "Treasurer".to_owned())]);
        archive.put_member_tag(CHAT, "a@lid", "").unwrap();
        assert!(archive.member_tags(CHAT).unwrap().is_empty());
    }

    #[test]
    fn a_day_is_found_by_its_first_message_or_the_nearest() {
        let archive = archive();
        assert_eq!(archive.message_of_day(CHAT, 5).unwrap(), None);
        for (id, at) in [("1", 10), ("2", 20), ("3", 20), ("4", 30)] {
            archive.insert_message(&message(id, at, "a@lid", Content::text(id)), None).unwrap();
        }
        let found = |from: i64| archive.message_of_day(CHAT, from).unwrap().unwrap();
        assert_eq!(found(20), ("2".to_owned(), 20, false));
        assert_eq!(found(21), ("4".to_owned(), 30, false), "nothing on that day, so the next one");
        assert_eq!(found(3), ("1".to_owned(), 10, true), "the chat begins later");
        assert_eq!(found(99), ("4".to_owned(), 30, false), "nothing came after that");
    }

    #[test]
    fn a_hunt_looks_at_kind_sender_and_time() {
        let archive = archive();
        let poll = Content::Poll { question: "Lunch?".into(), options: vec!["Yes".into()], state: Default::default() };
        for one in [
            message("1", 10, "a@lid", Content::text("lunch at https://example.org")),
            message("2", 20, "me@lid", Content::text("Lunch sounds good")),
            message("3", 30, "b@lid", poll),
        ] {
            archive.insert_message(&one, None).unwrap();
        }
        let me = ["me@lid".to_owned()];
        let ids = |hunt: Hunt| -> Vec<String> {
            archive.hunt(&hunt, &me, 10).unwrap().into_iter().map(|found| found.id).collect()
        };
        let chat = || CHAT.to_owned();
        assert_eq!(ids(Hunt { chat: chat(), text: "lunch".into(), ..Hunt::default() }), ["3", "2", "1"]);
        assert_eq!(ids(Hunt { kind: "link".into(), ..Hunt::default() }), ["1"]);
        assert_eq!(ids(Hunt { kind: "poll".into(), text: "lunch".into(), ..Hunt::default() }), ["3"]);
        assert_eq!(ids(Hunt { sender: "me".into(), ..Hunt::default() }), ["2"]);
        assert_eq!(ids(Hunt { sender: "a@lid".into(), ..Hunt::default() }), ["1"]);
        assert_eq!(ids(Hunt { from: Some(15), until: Some(30), ..Hunt::default() }), ["2"]);
        archive.set_locked_at(CHAT, true, 1).unwrap();
        assert!(ids(Hunt { text: "lunch".into(), ..Hunt::default() }).is_empty());
        assert_eq!(ids(Hunt { chat: chat(), text: "lunch".into(), ..Hunt::default() }).len(), 3);
    }

    #[test]
    fn the_newest_answer_to_an_event_counts() {
        let archive = archive();
        let give = |answer, at| {
            archive.put_event_answer(CHAT, "e", &EventAnswer { person: "a@lid".into(), answer, guests: 1, at }).unwrap()
        };
        give(Answer::Maybe, 20);
        give(Answer::Going, 30);
        give(Answer::NotGoing, 10);
        assert_eq!(archive.event_answers(CHAT, "e").unwrap()[0].answer, Answer::Going);
        archive.insert_message(&message("e", 1, "a@lid", Content::text("…")), None).unwrap();
        archive.delete_message(CHAT, "e").unwrap();
        assert!(archive.event_answers(CHAT, "e").unwrap().is_empty());
    }

    #[test]
    fn notices_are_kept_once_and_in_order() {
        let archive = archive();
        let notice = |id: &str, at| Notice {
            id: id.into(),
            at,
            kind: "add".into(),
            who: "a@lid".into(),
            whom: vec!["b@lid".into(), "c@lid".into()],
            ..Notice::default()
        };
        assert!(archive.put_notice(CHAT, &notice("x", 20)).unwrap());
        assert!(archive.put_notice(CHAT, &notice("y", 10)).unwrap());
        assert!(!archive.put_notice(CHAT, &notice("x", 20)).unwrap());
        let notices = archive.notices(CHAT).unwrap();
        assert_eq!(notices.iter().map(|one| one.id.as_str()).collect::<Vec<_>>(), ["y", "x"]);
        assert_eq!(notices[0].whom.len(), 2);
        archive.clear_notices(CHAT, 10).unwrap();
        assert_eq!(archive.notices(CHAT).unwrap().len(), 1);
    }

    #[test]
    fn lists_get_numbers_of_their_own() {
        let archive = archive();
        assert_eq!(archive.next_list().unwrap(), "21");
        archive.put_list("21", "Work", None).unwrap();
        archive.put_list("22", "Family", None).unwrap();
        assert_eq!(archive.next_list().unwrap(), "23");
        assert!(archive.put_in_list("22", CHAT, true).unwrap());
        assert_eq!(archive.list_members("22").unwrap(), [CHAT]);
        archive.put_list("21", "Office", Some(9)).unwrap();
        let names: Vec<_> = archive.labels().unwrap().into_iter().map(|list| list.name).collect();
        assert_eq!(names, ["Family", "Office"]);
    }

    #[test]
    fn a_channel_post_keeps_our_reaction() {
        let archive = archive();
        let post = ChannelPost {
            server: 7,
            views: Some(10),
            reactions: vec![("👍".into(), 3)],
            votes: vec![("ab".into(), 5)],
            ..ChannelPost::default()
        };
        archive.put_channel_post(CHAT, "p", &post).unwrap();
        archive.react_channel_post(CHAT, "p", "👍").unwrap();
        archive.vote_channel_post(CHAT, "p", &["Yes".into()]).unwrap();
        archive.put_channel_post(CHAT, "p", &ChannelPost { views: None, votes: Vec::new(), ..post }).unwrap();
        let known = archive.channel_post(CHAT, "p").unwrap().unwrap();
        assert_eq!((known.views, known.mine.as_str()), (Some(10), "👍"));
        assert_eq!((known.votes, known.vote), (vec![("ab".to_owned(), 5)], vec!["Yes".to_owned()]));
        assert_eq!(archive.channel_post_id(CHAT, 7).unwrap().as_deref(), Some("p"));
        assert_eq!(archive.oldest_channel_post(CHAT).unwrap(), Some(7));
    }
}
