//! One file with all chats, locked with a password of its own. It is made from the archive and can be put back into an
//! archive of the same account, on this computer or another one.
//!
//! The file is an SQLCipher database like the archive. Putting it back only adds what is missing: nothing that is here
//! already changes, and what was deleted here since stays deleted.

use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, params};

use super::Archive;
use super::{encryption, index};

/// What only means something to the computer it comes from: messages that still have to go out, changes the phone or
/// others have not heard of, marks of deleted messages, and status updates, which last a day.
const LEFT_OUT: &[&str] = &[
    "chat_removals",
    "favorite_changes",
    "message_removals",
    "outbox",
    "pending_message_removals",
    "scheduled",
    "status_views",
    "statuses",
    "untold",
];
/// Is not put back, but says whose backup it is.
const META: &str = "meta";
/// Says that a file is a backup at all.
const MARK: &str = "whatslight_backup";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Added {
    pub chats: u64,
    pub messages: u64,
}

/// Writes the archive at `path` into `target`. An older file there is only replaced once the new one is complete.
pub(crate) fn write(path: &Path, target: &Path, password: &str) -> Result<()> {
    ensure!(path.is_file(), "The archive is unavailable");
    write_from(&encryption::unlocked(path, &*encryption::key_for(path)?)?, target, password)
}

impl Archive {
    /// Adds everything from `source` that is missing here. It takes the archive for itself meanwhile.
    pub(crate) fn restore(&self, source: &Path, password: &str) -> Result<Added> {
        ensure!(!self.in_batch(), "Messages are being loaded right now, try again in a moment");
        restore_into(&self.connection, source, password)
    }
}

fn write_from(archive: &Connection, target: &Path, password: &str) -> Result<()> {
    ensure!(!password.is_empty(), "A backup needs a password");
    ensure!(account(archive, "main")?.is_some(), "This account is not linked yet");
    let folder = target.parent().context("Choose a folder for the backup")?;
    // Only readable for the user, like the archive
    let file = tempfile::NamedTempFile::new_in(folder).context("Could not write into this folder")?;
    let name = file.path().to_str().context("The name of the folder cannot be read")?;
    archive.execute("ATTACH DATABASE ?1 AS backup KEY ?2", params![name, password])?;
    let written = (|| -> Result<()> {
        // Everything as it is at one moment, while messages keep coming in
        let copy = archive.unchecked_transaction()?;
        copy.query_row("SELECT sqlcipher_export('backup')", [], |_| Ok(()))?;
        for table in tables(&copy, "backup")?.iter().filter(|table| LEFT_OUT.contains(&table.as_str())) {
            copy.execute(&format!("DELETE FROM backup.\"{table}\""), [])?;
        }
        copy.execute_batch(&format!("CREATE TABLE backup.{MARK} (version INTEGER NOT NULL, at INTEGER NOT NULL)"))?;
        copy.execute(&format!("INSERT INTO backup.{MARK} VALUES (1, ?1)"), [crate::util::now()])?;
        copy.commit()?;
        // Every archive makes its own index from the messages. SQLite knows the copied one after opening the file again.
        archive.execute_batch("DETACH DATABASE backup")?;
        archive.execute("ATTACH DATABASE ?1 AS backup KEY ?2", params![name, password])?;
        index::remove(archive, "backup")?;
        archive.execute_batch("VACUUM backup")?;
        let whole: String = archive.query_row("PRAGMA backup.integrity_check", [], |row| row.get(0))?;
        ensure!(whole == "ok", "The backup could not be read again");
        Ok(())
    })();
    archive.execute_batch("DETACH DATABASE backup")?;
    written?;
    file.as_file().sync_all()?;
    file.persist(target).context("Could not write the backup")?;
    Ok(())
}

fn restore_into(archive: &Connection, source: &Path, password: &str) -> Result<Added> {
    ensure!(source.is_file(), "This file is not there any more");
    let name = source.to_str().context("The name of this file cannot be read")?;
    // Attaching does not look at the password, but reads the first page
    let attached = archive.execute("ATTACH DATABASE ?1 AS backup KEY ?2", params![name, password]);
    let opened = attached.and_then(|_| tables(archive, "backup"));
    let Ok(there) = opened else {
        let _ = archive.execute_batch("DETACH DATABASE backup");
        bail!("The password is wrong, or this file is no backup");
    };
    let added = add(archive, &there);
    archive.execute_batch("DETACH DATABASE backup")?;
    added
}

fn add(archive: &Connection, there: &[String]) -> Result<Added> {
    ensure!(there.iter().any(|table| table == MARK), "This file is no backup of WhatsLight");
    let whose = account(archive, "backup")?;
    ensure!(whose.is_some() && whose == account(archive, "main")?, "This backup belongs to another account");
    let here = tables(archive, "main")?;
    let copy = archive.unchecked_transaction()?;
    let mut added = Added::default();
    // The messages and chats first, the rest depends on them
    const FIRST: [&str; 2] = ["messages", "chats"];
    let first = FIRST.iter().filter_map(|name| there.iter().find(|table| table == name));
    let order = first.chain(there.iter().filter(|table| !FIRST.contains(&table.as_str())));
    for table in order.filter(|table| here.contains(table)) {
        if table == META || LEFT_OUT.contains(&table.as_str()) || index::owns(table) {
            continue;
        }
        let known = columns(&copy, "main", table)?;
        let both: Vec<_> = columns(&copy, "backup", table)?.into_iter().filter(|column| known.contains(column)).collect();
        let values: Vec<_> = both
            .iter()
            .map(|column| match (table.as_str(), column.as_str()) {
                // Whatever was unread back then is long read
                ("chats", "unread" | "marked_unread") => "0".to_owned(),
                ("chats", "pending_read" | "pending_unread") => "NULL".to_owned(),
                _ => format!("t.\"{column}\""),
            })
            .collect();
        let names: Vec<_> = both.iter().map(|column| format!("\"{column}\"")).collect();
        let has = |column: &str| both.iter().any(|known| known == column);
        let which = match table.as_str() {
            "messages" => {
                "NOT EXISTS (SELECT 1 FROM main.message_removals r WHERE r.chat = t.chat AND r.id = t.id)
                 AND t.timestamp > COALESCE((SELECT through FROM main.chat_removals WHERE chat = t.chat), -1)"
            }
            "chats" => {
                "t.last_activity > COALESCE((SELECT through FROM main.chat_removals WHERE chat = t.id), -1)
                 OR NOT EXISTS (SELECT 1 FROM main.chat_removals WHERE chat = t.id)"
            }
            "motion_clips" => "EXISTS (SELECT 1 FROM main.messages m WHERE m.chat = t.chat AND m.id = t.parent)",
            "poll_votes" => "EXISTS (SELECT 1 FROM main.messages m WHERE m.chat = t.chat AND m.id = t.poll)",
            "notices" => "TRUE",
            // The others were ticked off long ago
            "reminders" => {
                "t.at > CAST(strftime('%s', 'now') AS INTEGER)
                 AND (EXISTS (SELECT 1 FROM main.messages m WHERE m.chat = t.chat AND m.id = t.id)
                      OR t.id = '' AND EXISTS (SELECT 1 FROM main.chats c WHERE c.id = t.chat))"
            }
            // Stars, transcripts, receipts and the like of a message that is gone
            _ if has("chat") && has("id") => "EXISTS (SELECT 1 FROM main.messages m WHERE m.chat = t.chat AND m.id = t.id)",
            _ => "TRUE",
        };
        let count = copy.execute(
            &format!(
                "INSERT OR IGNORE INTO main.\"{table}\" ({}) SELECT {} FROM backup.\"{table}\" t WHERE {which}",
                names.join(", "),
                values.join(", ")
            ),
            [],
        )?;
        match table.as_str() {
            "messages" => added.messages = count as u64,
            "chats" => added.chats = count as u64,
            _ => {}
        }
    }
    copy.execute(
        "UPDATE main.chats SET last_activity = MAX(last_activity,
            COALESCE((SELECT MAX(timestamp) FROM main.messages m WHERE m.chat = main.chats.id), 0))",
        [],
    )?;
    copy.commit()?;
    Ok(added)
}

/// The phone number the archive belongs to.
fn account(connection: &Connection, database: &str) -> Result<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(connection
        .query_row(&format!("SELECT value FROM {database}.meta WHERE key = 'me_pn'"), [], |row| row.get(0))
        .optional()?)
}

fn tables(connection: &Connection, database: &str) -> rusqlite::Result<Vec<String>> {
    connection
        .prepare(&format!("SELECT name FROM {database}.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'"))?
        .query_map([], |row| row.get(0))?
        .collect()
}

fn columns(connection: &Connection, database: &str, table: &str) -> rusqlite::Result<Vec<String>> {
    connection
        .prepare(&format!("PRAGMA {database}.table_info(\"{table}\")"))?
        .query_map([], |row| row.get(1))?
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMMA: &str = "447700900101@s.whatsapp.net";

    /// SQLCipher is not ready for a second thread while the first one still starts it, which then misses
    /// `sqlcipher_export`. WhatsLight opens its archive before anything else, but tests all begin at once.
    extern "C" fn start_sqlcipher() {
        // SAFETY: Runs before `main`, with no other thread, and only prepares SQLite.
        unsafe { rusqlite::ffi::sqlite3_initialize() };
    }
    #[used]
    #[unsafe(link_section = ".init_array")]
    static FIRST: extern "C" fn() = start_sqlcipher;

    /// An archive like the real one, encrypted, with a chat and two messages.
    fn archive(folder: &Path, name: &str, account: &str) -> Archive {
        let archive = Archive::open_encrypted_for_test(&folder.join(name), &[7; 32]).unwrap();
        archive.set_meta("me_pn", account).unwrap();
        archive
    }

    fn chat(archive: &Archive, id: &str, at: i64) {
        archive
            .connection
            .execute("INSERT INTO chats (id, name, kind, last_activity, unread) VALUES (?1, ?1, 'direct', ?2, 3)", params![id, at])
            .unwrap();
    }

    fn message(archive: &Archive, chat: &str, id: &str, at: i64) {
        archive
            .connection
            .execute(
                "INSERT INTO messages (chat, id, sender, from_me, timestamp, content) VALUES (?1, ?2, ?1, 0, ?3, ?4)",
                params![chat, id, at, r#"{"kind":"text","text":"from the backup"}"#],
            )
            .unwrap();
    }

    fn count(archive: &Archive, table: &str) -> i64 {
        archive.connection.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn a_backup_fills_an_empty_archive() {
        let folder = tempfile::tempdir().unwrap();
        let old = archive(folder.path(), "old.db", "me");
        chat(&old, EMMA, 20);
        message(&old, EMMA, "a", 10);
        message(&old, EMMA, "b", 20);
        old.connection.execute("INSERT INTO stars VALUES (?1, 'a', 1, 5)", [EMMA]).unwrap();
        old.connection.execute("INSERT INTO outbox VALUES (?1, 'b', NULL)", [EMMA]).unwrap();
        old.set_meta("search_key", "of the old computer").unwrap();
        let file = folder.path().join("chats.backup");
        write_from(&old.connection, &file, "a long password").unwrap();
        // The archive goes on without the backup
        message(&old, EMMA, "c", 30);

        let new = archive(folder.path(), "new.db", "me");
        let added = restore_into(&new.connection, &file, "a long password").unwrap();
        assert_eq!(added, Added { chats: 1, messages: 2 });
        assert_eq!((count(&new, "messages"), count(&new, "stars")), (2, 1));
        // The index is made here and not taken from the backup
        assert_eq!(new.search_messages("from the backup", 9).unwrap().len(), 2);
        message(&new, EMMA, "d", 40);
        assert_eq!(new.search_messages("from the backup", 9).unwrap().len(), 3);
        new.execute_for_tests("DELETE FROM messages WHERE id = 'd'");
        assert_eq!(count(&new, "message_search"), 2);
        let attach = "ATTACH DATABASE ?1 AS copy KEY 'a long password'";
        new.connection.execute(attach, [file.to_str().unwrap()]).unwrap();
        assert!(!tables(&new.connection, "copy").unwrap().iter().any(|table| index::owns(table)));
        new.execute_for_tests("DETACH DATABASE copy");
        assert_eq!(count(&new, "outbox"), 0, "nothing is sent a second time");
        assert_ne!(new.meta("search_key").unwrap().as_deref(), Some("of the old computer"));
        let unread: i64 = new.connection.query_row("SELECT unread FROM chats", [], |row| row.get(0)).unwrap();
        assert_eq!(unread, 0);
        // Once more adds nothing
        assert_eq!(restore_into(&new.connection, &file, "a long password").unwrap(), Added::default());
    }

    #[test]
    fn what_is_here_wins_and_what_was_deleted_stays_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let old = archive(folder.path(), "old.db", "me");
        chat(&old, EMMA, 20);
        chat(&old, "gone", 9);
        message(&old, EMMA, "a", 10);
        message(&old, EMMA, "b", 20);
        message(&old, EMMA, "c", 21);
        message(&old, "gone", "d", 9);
        old.connection.execute("INSERT INTO stars VALUES (?1, 'b', 1, 5)", [EMMA]).unwrap();
        let file = folder.path().join("chats.backup");
        write_from(&old.connection, &file, "password").unwrap();

        let new = archive(folder.path(), "new.db", "me");
        chat(&new, EMMA, 40);
        message(&new, EMMA, "a", 10);
        new.connection.execute("UPDATE messages SET content = '{\"kind\":\"text\",\"text\":\"edited\"}'", []).unwrap();
        new.connection.execute("INSERT INTO message_removals (chat, id) VALUES (?1, 'b')", [EMMA]).unwrap();
        new.connection.execute("INSERT INTO chat_removals (chat, through) VALUES ('gone', 9)", []).unwrap();
        assert_eq!(restore_into(&new.connection, &file, "password").unwrap(), Added { chats: 0, messages: 1 });
        let text: String =
            new.connection.query_row("SELECT content FROM messages WHERE id = 'a'", [], |row| row.get(0)).unwrap();
        assert!(text.contains("edited"));
        assert_eq!(count(&new, "stars"), 0, "a star without its message");
        let (at, unread): (i64, i64) = new
            .connection
            .query_row("SELECT last_activity, unread FROM chats", [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!((at, unread), (40, 3));
    }

    #[test]
    fn only_the_password_and_the_same_account_open_it() {
        let folder = tempfile::tempdir().unwrap();
        let old = archive(folder.path(), "old.db", "me");
        chat(&old, EMMA, 20);
        message(&old, EMMA, "a", 10);
        let file = folder.path().join("chats.backup");
        write_from(&old.connection, &file, "password").unwrap();
        let bytes = std::fs::read(&file).unwrap();
        assert!(!bytes.windows(15).any(|part| part == b"from the backup"));

        let new = archive(folder.path(), "new.db", "somebody else");
        let refused = |password: &str, file: &Path| restore_into(&new.connection, file, password).unwrap_err().to_string();
        assert!(refused("Password", &file).contains("password is wrong"));
        assert!(refused("password", &file).contains("another account"));
        let other = folder.path().join("holiday.jpg");
        std::fs::write(&other, vec![1; 9000]).unwrap();
        assert!(refused("password", &other).contains("no backup"));
        assert_eq!(std::fs::read(&other).unwrap(), vec![1; 9000]);
        std::fs::write(&other, b"").unwrap();
        assert!(refused("password", &other).contains("no backup"));
        assert_eq!(count(&new, "messages"), 0);
        // After every refusal the archive is ready for the next try
        new.set_meta("me_pn", "me").unwrap();
        assert_eq!(restore_into(&new.connection, &file, "password").unwrap().messages, 1);
    }

    #[test]
    fn a_failed_backup_leaves_the_one_before() {
        let folder = tempfile::tempdir().unwrap();
        let old = archive(folder.path(), "old.db", "me");
        let file = folder.path().join("chats.backup");
        write_from(&old.connection, &file, "password").unwrap();
        let before = std::fs::read(&file).unwrap();
        assert!(write_from(&old.connection, &file, "").is_err());
        old.connection.execute("DELETE FROM meta WHERE key = 'me_pn'", []).unwrap();
        assert!(write_from(&old.connection, &file, "password").is_err());
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert!(write_from(&old.connection, &folder.path().join("missing/chats.backup"), "password").is_err());
        let left = std::fs::read_dir(folder.path()).unwrap().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(".tmp"));
        assert_eq!(left.count(), 0);
    }
}
