//! Messages on their way: written here, not yet accepted by WhatsApp. They survive a lost connection and a restart.

use rusqlite::params;

use super::{Archive, Result};

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS outbox (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    expiration INTEGER,
    PRIMARY KEY (chat, id)
);
CREATE TRIGGER IF NOT EXISTS delete_outbox AFTER DELETE ON messages BEGIN
    DELETE FROM outbox WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TABLE IF NOT EXISTS kept_messages (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (chat, id)
);
";

/// A message that still has to go out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub chat: String,
    pub id: String,
    /// The disappearing timer it was written under
    pub expiration: Option<u32>,
}

impl Archive {
    pub fn put_outbox(&self, chat: &str, id: &str, expiration: Option<u32>) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO outbox (chat, id, expiration) VALUES (?1, ?2, ?3)",
            params![chat, id, expiration],
        )?;
        Ok(())
    }

    pub fn take_outbox(&self, chat: &str, id: &str) -> Result<bool> {
        Ok(self.connection.execute("DELETE FROM outbox WHERE chat = ?1 AND id = ?2", params![chat, id])? > 0)
    }

    /// Everything that waits, in the order it was written.
    pub fn outbox(&self) -> Result<Vec<Waiting>> {
        let mut statement = self.connection.prepare(
            "SELECT o.chat, o.id, o.expiration FROM outbox o JOIN messages m ON m.chat = o.chat AND m.id = o.id
             ORDER BY m.timestamp, m.rowid",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Waiting { chat: row.get(0)?, id: row.get(1)?, expiration: row.get(2)? })
        })?;
        rows.collect()
    }

    /// Shows a failed message as waiting again. False if it did not fail.
    pub fn unfail(&self, chat: &str, id: &str) -> Result<bool> {
        let changed = self.connection.execute(
            "UPDATE messages SET status = 1 WHERE chat = ?1 AND id = ?2 AND from_me = 1 AND status IN (1, 6)",
            params![chat, id],
        )?;
        Ok(changed > 0)
    }

    pub fn set_kept(&self, chat: &str, id: &str, on: bool) -> Result<()> {
        let sql = if on {
            "INSERT OR IGNORE INTO kept_messages (chat, id) VALUES (?1, ?2)"
        } else {
            "DELETE FROM kept_messages WHERE chat = ?1 AND id = ?2"
        };
        self.connection.execute(sql, params![chat, id])?;
        Ok(())
    }

    pub fn kept(&self, chat: &str) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare("SELECT id FROM kept_messages WHERE chat = ?1")?;
        let rows = statement.query_map([chat], |row| row.get(0))?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Archive;
    use crate::model::{Content, Delivery, Message};

    const CHAT: &str = "1@s.whatsapp.net";

    fn written(archive: &Archive, id: &str, at: i64) {
        let message = Message {
            id: id.into(),
            chat: CHAT.into(),
            sender: "2@s.whatsapp.net".into(),
            sender_name: None,
            from_me: true,
            timestamp: at,
            history_order: None,
            content: Content::text("made up"),
            status: Delivery::Pending,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        };
        archive.insert_message(&message, None).unwrap();
    }

    #[test]
    fn waiting_messages_go_out_in_the_order_they_were_written() {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        for (id, at) in [("late", 30), ("early", 10), ("middle", 20)] {
            written(&archive, id, at);
            archive.put_outbox(CHAT, id, Some(60)).unwrap();
        }
        let ids = |archive: &Archive| archive.outbox().unwrap().into_iter().map(|one| one.id).collect::<Vec<_>>();
        assert_eq!(ids(&archive), ["early", "middle", "late"]);
        assert_eq!(archive.outbox().unwrap()[0].expiration, Some(60));
        assert!(archive.take_outbox(CHAT, "early").unwrap());
        archive.delete_message(CHAT, "middle").unwrap();
        assert_eq!(ids(&archive), ["late"]);
    }

    #[test]
    fn only_a_failed_message_waits_again() {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        written(&archive, "a", 10);
        archive.set_status(CHAT, "a", Delivery::Failed, 11).unwrap();
        assert!(archive.unfail(CHAT, "a").unwrap());
        assert_eq!(archive.message(CHAT, "a").unwrap().unwrap().status, Delivery::Pending);
        archive.set_status(CHAT, "a", Delivery::Read, 12).unwrap();
        assert!(!archive.unfail(CHAT, "a").unwrap());
    }
}
