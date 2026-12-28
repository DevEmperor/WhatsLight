//! Finds the messages a search has to read. Without it every search reads the whole archive.
//!
//! For every three letters in a row the index knows the messages they appear in. It only narrows the search down: what
//! it names is still compared with the words, so an answer is never wrong because of it. Fewer than three letters read
//! everything, as before.

use rusqlite::{Connection, OptionalExtension};

use super::{Batch, Result, SEARCHED_TEXT};

/// Goes up when the text of [`SEARCHED_TEXT`] or the way it is folded changes, so older archives are read again.
const VERSION: &str = "2";
const VERSION_KEY: &str = "message_search";
/// More tell nothing new
const MOST: usize = 24;

/// Nothing of the text is in the index, and no place where the letters stood.
const TABLE: &str = "
CREATE VIRTUAL TABLE IF NOT EXISTS message_search USING fts5(
    text, content = '', contentless_delete = 1, detail = none, tokenize = 'trigram case_sensitive 1'
);";

/// Lets the triggers fold text as [`crate::util::search_key`] does. Archives of before know the function by this name.
pub(super) fn register(connection: &Connection) -> Result<()> {
    use rusqlite::functions::FunctionFlags;
    connection.create_scalar_function(
        "search_key",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            let text = context.get_raw(0).as_str_or_null();
            let text = text.map_err(|error| rusqlite::Error::UserFunctionError(error.into()))?;
            Ok(text.map(crate::util::search_key))
        },
    )
}

/// Keeps the index right whoever writes. A transcript belongs to the text of its message.
fn triggers() -> String {
    let read = |which: &str| {
        format!(
            "INSERT INTO message_search (rowid, text) SELECT rowid, search_key({SEARCHED_TEXT}) FROM messages
             WHERE {which} AND json_valid(content);"
        )
    };
    let row = read("rowid = NEW.rowid");
    let mut sql = format!(
        "CREATE TRIGGER IF NOT EXISTS search_added AFTER INSERT ON messages BEGIN {row} END;
         CREATE TRIGGER IF NOT EXISTS search_changed AFTER UPDATE OF content, chat, id ON messages BEGIN
             DELETE FROM message_search WHERE rowid = OLD.rowid;
             {row}
         END;
         CREATE TRIGGER IF NOT EXISTS search_removed AFTER DELETE ON messages BEGIN
             DELETE FROM message_search WHERE rowid = OLD.rowid;
         END;"
    );
    for (name, when, which) in [("told", "INSERT", "NEW"), ("retold", "UPDATE", "NEW"), ("untold", "DELETE", "OLD")] {
        sql += &format!(
            "CREATE TRIGGER IF NOT EXISTS search_{name} AFTER {when} ON transcripts BEGIN
                 DELETE FROM message_search WHERE rowid =
                     (SELECT rowid FROM messages WHERE chat = {which}.chat AND id = {which}.id);
                 {}
             END;",
            read(&format!("chat = {which}.chat AND id = {which}.id"))
        );
    }
    sql
}

const TRIGGERS: [&str; 6] = ["added", "changed", "removed", "told", "retold", "untold"];

/// Whether a table is the index or one of those it keeps its words in.
pub(super) fn owns(table: &str) -> bool {
    table == "message_search" || table.starts_with("message_search_")
}

/// Takes the index out of an attached archive, or of "main".
pub(super) fn remove(connection: &Connection, archive: &str) -> Result<()> {
    for name in TRIGGERS {
        connection.execute_batch(&format!("DROP TRIGGER IF EXISTS {archive}.search_{name}"))?;
    }
    connection.execute_batch(&format!("DROP TABLE IF EXISTS {archive}.message_search"))
}

/// Creates the index and reads the archive into it once.
pub(super) fn prepare(connection: &Connection) -> Result<()> {
    let known: Option<String> =
        connection.query_row("SELECT value FROM meta WHERE key = ?1", [VERSION_KEY], |row| row.get(0)).optional()?;
    if known.as_deref() == Some(VERSION) {
        return Ok(());
    }
    let batch = Batch::begin(connection)?;
    remove(&batch, "main")?;
    batch.execute_batch(TABLE)?;
    batch.execute_batch(&triggers())?;
    batch.execute(
        &format!(
            "INSERT INTO message_search (rowid, text)
             SELECT rowid, search_key({SEARCHED_TEXT}) FROM messages WHERE json_valid(content)"
        ),
        [],
    )?;
    batch.execute("INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)", [VERSION_KEY, VERSION])?;
    batch.commit()
}

/// The question for the index, or nothing if all words are too short for it. The words may stand in any order.
pub(super) fn question(needle: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for word in crate::util::search_terms(needle) {
        let letters: Vec<char> = word.chars().collect();
        for three in letters.windows(3) {
            // SQLite ends a text at a zero
            if three.contains(&'\0') {
                return None;
            }
            let part = format!("\"{}\"", three.iter().collect::<String>().replace('"', "\"\""));
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
    }
    // Spread over all of the words, neighbours say almost the same
    let step = parts.len().div_ceil(MOST).max(1);
    let parts: Vec<String> = parts.into_iter().step_by(step).collect();
    (!parts.is_empty()).then(|| parts.join(" AND "))
}

/// A condition for messages, with the number of the value that holds the [`question`].
pub(super) fn condition(question: &Option<String>, value: usize) -> String {
    match question {
        Some(_) => format!("messages.rowid IN (SELECT rowid FROM message_search WHERE message_search MATCH ?{value})"),
        None => format!("?{value} IS NULL"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::Archive;
    use super::*;
    use crate::model::{Content, Delivery, Message};
    use crate::more::{Hunt, Spoken};

    const CHAT: &str = "1@s.whatsapp.net";
    const OTHER: &str = "2@s.whatsapp.net";

    fn message(chat: &str, id: &str, at: i64, text: &str) -> Message {
        Message {
            id: id.into(),
            chat: chat.into(),
            sender: chat.into(),
            sender_name: None,
            from_me: false,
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
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        archive.ensure_chat(OTHER, "Other").unwrap();
        archive
    }

    fn found(archive: &Archive, needle: &str) -> Vec<String> {
        archive.search_messages(needle, 100).unwrap().into_iter().map(|message| message.id).collect()
    }

    /// The messages the index names, whatever they are compared with afterwards.
    fn named(archive: &Archive, needle: &str) -> i64 {
        let question = question(needle).unwrap();
        let sql = "SELECT COUNT(*) FROM message_search WHERE message_search MATCH ?1";
        archive.connection.query_row(sql, [question], |row| row.get(0)).unwrap()
    }

    #[test]
    fn the_question_holds_every_three_letters() {
        assert_eq!(question("ab"), None);
        assert_eq!(question("  Über "), Some("\"ube\" AND \"ber\"".into()));
        assert_eq!(question("aaaaa"), Some("\"aaa\"".into()));
        assert_eq!(question("a\"b"), Some("\"a\"\"b\"".into()));
        assert_eq!(question("a\0bcd"), None);
        let long: String = ('a'..='z').chain('0'..='9').cycle().take(400).collect();
        assert!(question(&long).unwrap().split(" AND ").count() <= MOST);
    }

    #[test]
    fn words_are_found_as_without_an_index() {
        let archive = archive();
        for (id, text) in [
            ("a", "Über den Hügel"),
            ("b", "50% off_today \"now\" OR NOT"),
            ("c", "日本語のテキスト"),
            ("d", "👍🏽 great ❤️"),
            ("e", "line one\nline two"),
        ] {
            archive.insert_message(&message(CHAT, id, 100, text), None).unwrap();
        }
        for (needle, id) in [
            ("ÜBER", "a"),
            ("hugel", "a"),
            ("en hü", "a"),
            ("50%", "b"),
            ("off_t", "b"),
            ("\"now\"", "b"),
            ("or not", "b"),
            ("本語の", "c"),
            ("👍🏽 g", "d"),
            ("e two", "e"),
            ("hu", "a"),
        ] {
            assert_eq!(found(&archive, needle), [id], "{needle}");
        }
        // Words in any order, letters not
        assert_eq!(found(&archive, "today 50%"), ["b"]);
        assert_eq!(found(&archive, "gel hu"), ["a"]);
        assert!(found(&archive, "gelhu").is_empty());
        // Every one of them has to be there
        assert!(found(&archive, "hugel today").is_empty());
    }

    #[test]
    fn the_index_follows_every_change() {
        let archive = archive();
        archive.insert_message(&message(CHAT, "a", 100, "first words"), None).unwrap();
        archive.insert_message(&message(CHAT, "a", 100, "other lines"), None).unwrap();
        assert_eq!((named(&archive, "first words"), named(&archive, "other lines")), (0, 1));

        let spoken = |text: &str| Spoken { text: text.into(), times: Vec::new() };
        archive.save_transcript(CHAT, "a", &spoken("said aloud")).unwrap();
        archive.save_transcript(CHAT, "a", &spoken("heard better")).unwrap();
        assert_eq!((named(&archive, "said aloud"), named(&archive, "heard better")), (0, 1));
        assert_eq!(found(&archive, "other lines"), ["a"]);
        archive.clear_transcripts().unwrap();
        assert_eq!((named(&archive, "heard better"), named(&archive, "other lines")), (0, 1));

        archive.save_transcript(CHAT, "a", &spoken("gone with it")).unwrap();
        archive.execute_for_tests("DELETE FROM messages");
        let left: i64 = archive.connection.query_row("SELECT COUNT(*) FROM message_search", [], |row| row.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn an_older_archive_is_read_into_the_index_once() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("archive.db");
        let open = || Archive::open_encrypted_for_test(&path, &[7; 32]).unwrap();
        let archive = open();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        archive.insert_message(&message(CHAT, "a", 100, "from before"), None).unwrap();
        remove(&archive.connection, "main").unwrap();
        archive.execute_for_tests("DELETE FROM meta WHERE key = 'message_search'");
        drop(archive);
        for _ in 0..2 {
            let archive = open();
            assert_eq!((found(&archive, "from before"), named(&archive, "from before")), (vec!["a".to_owned()], 1));
        }
        open().insert_message(&message(CHAT, "b", 101, "from now on"), None).unwrap();
        assert_eq!(named(&open(), "from now"), 1);
    }

    #[test]
    fn every_search_uses_the_index() {
        let archive = archive();
        for at in 0..50 {
            archive.insert_message(&message(CHAT, &format!("c{at}"), at, "nothing to see here"), None).unwrap();
        }
        archive.insert_message(&message(CHAT, "x", 60, "the needle"), None).unwrap();
        archive.insert_message(&message(OTHER, "y", 61, "the needle too"), None).unwrap();
        assert_eq!(found(&archive, "needle"), ["y", "x"]);
        let ids = |messages: Vec<Message>| messages.into_iter().map(|message| message.id).collect::<Vec<_>>();
        assert_eq!(ids(archive.search_chat_messages(CHAT, "needle", None, None, 9).unwrap()), ["x"]);
        assert_eq!(ids(archive.search_chat_messages(CHAT, "", Some(55), None, 9).unwrap()), ["x"]);
        let hunt = |chat: &str, text: &str| Hunt { chat: chat.into(), text: text.into(), ..Hunt::default() };
        assert_eq!(ids(archive.hunt(&hunt("", "needle"), &[], 9).unwrap()), ["y", "x"]);
        assert_eq!(ids(archive.hunt(&hunt(OTHER, "needle"), &[], 9).unwrap()), ["y"]);
        // An index that names nobody finds nothing
        archive.execute_for_tests("DELETE FROM message_search");
        assert!(found(&archive, "needle").is_empty());
        assert!(archive.hunt(&hunt("", "needle"), &[], 9).unwrap().is_empty());
        assert!(archive.search_chat_messages(CHAT, "needle", None, None, 9).unwrap().is_empty());
    }

    /// `cargo test … -- --ignored --nocapture how_long_a_search_takes`
    #[test]
    #[ignore = "takes a while and only prints numbers"]
    fn how_long_a_search_takes() {
        use std::time::Instant;
        const WORDS: [&str; 24] = [
            "morning", "tomorrow", "coffee", "Straße", "weekend", "meeting", "photo", "later", "zusammen", "vielleicht", "train",
            "house", "question", "music", "garden", "Schlüssel", "dinner", "holiday", "ticket", "letter", "running", "window",
            "yellow", "seven",
        ];
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("archive.db");
        let archive = Archive::open_encrypted_for_test(&path, &[7; 32]).unwrap();
        archive.ensure_chat(CHAT, "Fixture").unwrap();
        let start = Instant::now();
        archive.begin_batch().unwrap();
        for at in 0..100_000_usize {
            let text: Vec<&str> = (0..8).map(|word| WORDS[(at * 7 + word * word * 5 + at / 24) % 24]).collect();
            let text = if at == 777 { "the hidden pineapple".to_owned() } else { text.join(" ") };
            archive.insert_message(&message(CHAT, &at.to_string(), at as i64, &text), None).unwrap();
        }
        archive.end_batch().unwrap();
        println!("written in {:?}, {} MB", start.elapsed(), std::fs::metadata(&path).unwrap().len() / 1_000_000);
        for needle in ["pineapple", "coffee", "schlussel", "co"] {
            let start = Instant::now();
            let hunt = Hunt { text: needle.into(), ..Hunt::default() };
            let count = archive.hunt(&hunt, &[], 60).unwrap().len();
            println!("{needle}: {count} in {:?}", start.elapsed());
        }
    }
}
