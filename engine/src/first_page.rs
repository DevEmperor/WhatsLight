//! The first page of a PDF as a small picture, for the card a document gets in a chat.
//!
//! Poppler's command line tools draw it. Without them the document goes out without a picture.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// A JPEG of the first page and the number of pages
pub struct FirstPage {
    pub picture: Vec<u8>,
    pub pages: u32,
}

/// Larger files are not worth the wait.
const LIMIT: u64 = 64 * 1024 * 1024;

#[must_use]
pub fn read(path: &Path) -> Option<FirstPage> {
    let is_pdf = path.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("pdf"));
    if !is_pdf || path.metadata().ok()?.len() > LIMIT {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.read_to_end(&mut bytes).ok()?;
    draw(&bytes)
}

#[must_use]
pub fn draw(pdf: &[u8]) -> Option<FirstPage> {
    if !pdf.starts_with(b"%PDF") || pdf.len() as u64 > LIMIT {
        return None;
    }
    let facts = run("pdfinfo", &["-"], pdf)?;
    let pages = String::from_utf8_lossy(&facts)
        .lines()
        .find_map(|line| line.strip_prefix("Pages:")?.trim().parse().ok())?;
    let size = ["-jpeg", "-jpegopt", "quality=70", "-singlefile", "-f", "1", "-scale-to-x", "480", "-scale-to-y", "-1", "-"];
    let picture = run("pdftoppm", &size, pdf)?;
    picture.starts_with(&[0xff, 0xd8]).then_some(FirstPage { picture, pages })
}

fn run(program: &str, arguments: &[&str], input: &[u8]) -> Option<Vec<u8>> {
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    std::thread::scope(|scope| {
        // It may stop reading early, which is no error
        scope.spawn(move || stdin.write_all(input).ok());
        child.wait_with_output().ok().filter(|output| output.status.success()).map(|output| output.stdout)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn something_else_is_not_drawn() {
        assert!(super::draw(b"PK\x03\x04").is_none());
        assert!(super::draw(b"%PDF-1.7 and nothing else").is_none());
    }
}
