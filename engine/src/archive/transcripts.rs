//! Voice messages as text, made on this computer. A transcript goes with its message.

use rusqlite::params;

use super::{Archive, Result};
use crate::more::Spoken;

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS transcripts (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    text TEXT NOT NULL,
    times TEXT NOT NULL DEFAULT '[]',
    PRIMARY KEY (chat, id)
);
CREATE TRIGGER IF NOT EXISTS delete_transcript AFTER DELETE ON messages BEGIN
    DELETE FROM transcripts WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS revoke_transcript AFTER UPDATE OF content ON messages
    WHEN json_extract(NEW.content, '$.kind') = 'revoked' BEGIN
    DELETE FROM transcripts WHERE chat = OLD.chat AND id = OLD.id;
END;
";

impl Archive {
    /// Keeps a transcript, unless the message is gone by now.
    pub fn save_transcript(&self, chat: &str, id: &str, spoken: &Spoken) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO transcripts (chat, id, text, times)
             SELECT ?1, ?2, ?3, ?4 WHERE EXISTS (SELECT 1 FROM messages WHERE chat = ?1 AND id = ?2)",
            params![chat, id, spoken.text, serde_json::to_string(&spoken.times).unwrap_or_default()],
        )?;
        Ok(())
    }

    /// Every transcript by the id of its message.
    pub fn transcripts(&self) -> Result<Vec<(String, Spoken)>> {
        let mut statement = self.connection.prepare("SELECT id, text, times FROM transcripts")?;
        let rows = statement.query_map([], |row| {
            let times: String = row.get(2)?;
            Ok((row.get(0)?, Spoken { text: row.get(1)?, times: serde_json::from_str(&times).unwrap_or_default() }))
        })?;
        rows.collect()
    }

    pub fn clear_transcripts(&self) -> Result<()> {
        self.connection.execute("DELETE FROM transcripts", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Archive;
    use super::Spoken;
    use crate::model::{Content, Delivery, Message};

    const CHAT: &str = "1@s.whatsapp.net";

    fn message(id: &str, content: Content) -> Message {
        Message {
            id: id.into(),
            chat: CHAT.into(),
            sender: CHAT.into(),
            sender_name: None,
            from_me: false,
            timestamp: 100,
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

    #[test]
    fn a_transcript_is_found_and_goes_with_its_message() {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        let spoken = |id: &str| Spoken { text: format!("Über den Hügel {id}"), times: vec![0, 4, 9, 15] };
        for id in ["one", "two"] {
            archive.insert_message(&message(id, Content::text("…")), None).unwrap();
            archive.save_transcript(CHAT, id, &spoken(id)).unwrap();
        }
        archive.save_transcript(CHAT, "unknown", &spoken("nobody")).unwrap();
        assert_eq!(archive.transcripts().unwrap().len(), 2);
        assert_eq!(archive.search_messages("two hugel", 10).unwrap().len(), 1);

        archive.execute_for_tests("DELETE FROM messages WHERE id = 'one'");
        assert_eq!(archive.transcripts().unwrap(), [("two".to_owned(), spoken("two"))]);
        archive.execute_for_tests("UPDATE messages SET content = '{\"kind\":\"revoked\"}' WHERE id = 'two'");
        assert!(archive.transcripts().unwrap().is_empty());
    }

    #[test]
    fn a_revoked_message_is_stored_with_the_kind_the_trigger_looks_for() {
        let json = serde_json::to_value(Content::Revoked).unwrap();
        assert_eq!(json["kind"], "revoked");
    }
}
