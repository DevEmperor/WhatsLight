//! Pictures people and groups had before the one they have now. They lie in the archive and not beside it, so they are
//! encrypted like the messages.

use rusqlite::{OptionalExtension, params};

use super::{Archive, Result};
use crate::more::Portrait;

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS portraits (
    id INTEGER PRIMARY KEY,
    person TEXT NOT NULL,
    at INTEGER NOT NULL,
    side INTEGER NOT NULL,
    look BLOB NOT NULL,
    picture BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS portraits_of ON portraits (person, at);
";

/// Emptied with the account.
pub(super) const CLEAR: &str = "DELETE FROM portraits;";

/// Of one person. The oldest go first.
const MOST: i64 = 60;
/// The look of a picture is as many points long and wide
const POINTS: u32 = 16;

/// How long a picture is, and what it looks like from far away. Two sizes of the same one look alike, although no byte of
/// their files is the same.
fn look(picture: &[u8]) -> Option<(u32, Vec<u8>)> {
    let image = image::load_from_memory(picture).ok()?;
    let side = image.width().max(image.height());
    let small = image.resize_exact(POINTS, POINTS, image::imageops::FilterType::Triangle).to_rgb8();
    Some((side, small.into_raw()))
}

fn alike(one: &[u8], other: &[u8]) -> bool {
    let apart: u32 = one.iter().zip(other).map(|(&one, &other)| u32::from(one.abs_diff(other))).sum();
    one.len() == other.len() && apart < 6 * one.len() as u32
}

impl Archive {
    /// Keeps the picture somebody had until `at`. One that is known already is not kept twice, only the larger of the two.
    /// False if nothing is new.
    pub fn keep_portrait(&self, person: &str, picture: &[u8], at: i64) -> Result<bool> {
        let Some((side, look)) = look(picture) else { return Ok(false) };
        let known = self.looks(person)?.into_iter().find(|(_, _, known)| alike(known, &look));
        if let Some((id, before, _)) = known {
            self.connection.execute("UPDATE portraits SET at = MAX(at, ?2) WHERE id = ?1", params![id, at])?;
            if side <= before {
                return Ok(false);
            }
            self.connection.execute(
                "UPDATE portraits SET side = ?2, look = ?3, picture = ?4 WHERE id = ?1",
                params![id, side, look, picture],
            )?;
            return Ok(true);
        }
        self.connection.execute(
            "INSERT INTO portraits (person, at, side, look, picture) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![person, at, side, look, picture],
        )?;
        self.connection.execute(
            "DELETE FROM portraits WHERE person = ?1 AND id NOT IN
             (SELECT id FROM portraits WHERE person = ?1 ORDER BY at DESC, id DESC LIMIT ?2)",
            params![person, MOST],
        )?;
        Ok(true)
    }

    fn looks(&self, person: &str) -> Result<Vec<(i64, u32, Vec<u8>)>> {
        self.connection
            .prepare("SELECT id, side, look FROM portraits WHERE person = ?1")?
            .query_map([person], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
    }

    /// The pictures somebody had before, the latest first. The one they have now is not among them, even if they had it
    /// before.
    pub fn portraits(&self, person: &str, now: Option<&[u8]>) -> Result<Vec<Portrait>> {
        let now = now.and_then(look).map(|(_, look)| look);
        self.connection
            .prepare("SELECT id, at, look, picture FROM portraits WHERE person = ?1 ORDER BY at DESC, id DESC")?
            .query_map([person], |row| {
                Ok((row.get::<_, Vec<u8>>(2)?, Portrait { id: row.get(0)?, at: row.get(1)?, picture: row.get(3)? }))
            })?
            .filter(|row| !matches!((row, &now), (Ok((look, _)), Some(now)) if alike(look, now)))
            .map(|row| row.map(|(_, portrait)| portrait))
            .collect()
    }

    /// Whose picture it was.
    pub fn remove_portrait(&self, id: i64) -> Result<Option<String>> {
        self.connection
            .query_row("DELETE FROM portraits WHERE id = ?1 RETURNING person", [id], |row| row.get(0))
            .optional()
    }
}

/// The pictures of a privacy id go to the person with the phone number.
pub(super) fn follow(transaction: &super::Batch<'_>, source: &str, target: &str) -> Result<()> {
    transaction.execute("UPDATE portraits SET person = ?2 WHERE person = ?1", params![source, target])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMMA: &str = "447700900101@s.whatsapp.net";

    /// A made-up picture whose upper half has one colour and the lower half another.
    fn picture(above: [u8; 3], below: [u8; 3], side: u32) -> Vec<u8> {
        let image = image::RgbImage::from_fn(side, side, |_, y| image::Rgb(if y < side / 2 { above } else { below }));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Jpeg).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn earlier_pictures_are_kept_once_and_as_large_as_possible() {
        let archive = Archive::in_memory().unwrap();
        let (sea, wood) = (([20, 60, 200], [230, 210, 150]), ([20, 120, 40], [90, 60, 30]));
        assert!(archive.keep_portrait(EMMA, &picture(sea.0, sea.1, 96), 1000).unwrap());
        assert!(archive.keep_portrait(EMMA, &picture(wood.0, wood.1, 96), 2000).unwrap());
        // The same again, and then in its full size
        assert!(!archive.keep_portrait(EMMA, &picture(sea.0, sea.1, 96), 1000).unwrap());
        assert!(archive.keep_portrait(EMMA, &picture(sea.0, sea.1, 640), 1000).unwrap());
        assert!(!archive.keep_portrait(EMMA, b"no picture", 3000).unwrap());
        let list = archive.portraits(EMMA, None).unwrap();
        assert_eq!(list.iter().map(|one| one.at).collect::<Vec<_>>(), [2000, 1000]);
        assert_eq!(image::load_from_memory(&list[1].picture).unwrap().width(), 640);

        // Back to the first one: only the other is an earlier one then
        let now = picture(sea.0, sea.1, 320);
        let list = archive.portraits(EMMA, Some(&now)).unwrap();
        assert_eq!(list.iter().map(|one| one.at).collect::<Vec<_>>(), [2000]);

        assert_eq!(archive.remove_portrait(list[0].id).unwrap().as_deref(), Some(EMMA));
        assert!(archive.portraits(EMMA, Some(&now)).unwrap().is_empty());
        assert_eq!(archive.remove_portrait(list[0].id).unwrap(), None);
        archive.clear().unwrap();
        assert!(archive.portraits(EMMA, None).unwrap().is_empty());
    }

    #[test]
    fn only_the_latest_stay() {
        let archive = Archive::in_memory().unwrap();
        for at in 0..MOST + 5 {
            let shade = |step: i64| (at * step % 256) as u8;
            archive.keep_portrait(EMMA, &picture([shade(97), shade(31), shade(53)], [shade(11), shade(71), shade(5)], 32), at).unwrap();
        }
        let list = archive.portraits(EMMA, None).unwrap();
        assert_eq!(list.len() as i64, MOST);
        assert_eq!(list[0].at, MOST + 4);
    }
}
