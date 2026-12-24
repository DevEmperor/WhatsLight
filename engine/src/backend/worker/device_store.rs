//! Opens the database with the keys of the linked device.
//!
//! ZapFast leaves this file readable for every program. Whoever copies it can
//! act as the linked device, so here it is encrypted like the archive.

use std::path::Path;

use anyhow::{Context, Result};
use diesel::RunQueryDsl;
use whatsapp_rust::store::{SqliteDatabase, SqliteDatabaseConfig, SqliteStore};
use zeroize::Zeroizing;

pub(super) async fn open(locale: crate::i18n::Locale, path: &Path) -> Result<SqliteStore> {
    let file = path.to_owned();
    // The keyring may ask for a password, which must not hold up the runtime.
    let key = tokio::task::spawn_blocking(move || crate::archive::session_key(&file))
        .await
        .context("the keyring task failed")??;
    open_with_key(path, &key)
        .await
        .context(crate::i18n::gettext(
            locale,
            "Could not open the device store",
        ))
}

pub(super) async fn open_with_key(path: &Path, key: &[u8; 32]) -> Result<SqliteStore> {
    let statement = Zeroizing::new(format!(
        "PRAGMA key = \"{}\";",
        *crate::archive::key_literal(key)
    ));
    let config = SqliteDatabaseConfig::default().with_connection_init(move |connection| {
        diesel::sql_query(statement.as_str()).execute(connection)?;
        // The key itself is never checked, only reading a page tells.
        diesel::sql_query("SELECT count(*) FROM sqlite_master;").execute(connection)?;
        Ok(())
    });
    private_file(path)?;
    Ok(SqliteDatabase::open(&path.to_string_lossy(), config)
        .await?
        .store(1))
}

/// Creates the file before SQLite does, readable only for its owner.
fn private_file(path: &Path) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    match options.open(path) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatsapp_rust::wacore::store::traits::DeviceStore as _;

    #[tokio::test]
    async fn the_session_is_unreadable_without_its_key() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.db");
        let store = open_with_key(&path, &[3; 32]).await.unwrap();
        let mut device = store.load().await.unwrap().unwrap_or_default();
        device.pn = Some("15550001111@s.whatsapp.net".parse().unwrap());
        store.save(&device).await.unwrap();
        drop(store);

        for file in std::fs::read_dir(directory.path()).unwrap() {
            let bytes = std::fs::read(file.unwrap().path()).unwrap();
            assert!(!bytes.starts_with(b"SQLite format 3"));
            assert!(!bytes.windows(11).any(|part| part == b"15550001111"));
        }
        assert!(open_with_key(&path, &[4; 32]).await.is_err());

        let store = open_with_key(&path, &[3; 32]).await.unwrap();
        let device = store.load().await.unwrap().unwrap();
        assert_eq!(device.pn.unwrap().user, "15550001111");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn only_the_owner_may_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.db");
        let _store = open_with_key(&path, &[3; 32]).await.unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
