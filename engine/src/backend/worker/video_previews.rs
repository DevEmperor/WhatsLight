//! Pictures of videos that were not downloaded.
//!
//! A video brings a picture of a few pixels along, and one from the history often none at all. WhatsApp Web therefore
//! fetches about a second of it, at least 128 KiB, and shows a frame out of that. The same happens here. The streaming
//! sidecar of the message holds a checksum for every 64 KiB, so a part of the file can be checked without the rest.

use std::io::Read;

use super::*;
use whatsapp_rust::wacore::download::{DownloadUtils, MediaRoute, MediaType as Kind};

/// What a sidecar has a checksum for
const PIECE: usize = 64 * 1024;
const LEAST: u64 = 128 * 1024;
const MOST: u64 = 2 * 1024 * 1024;
const BLOCK: usize = 16;
const CHECKSUM: usize = 10;
const TIME: Duration = Duration::from_secs(20);
/// Longer side of the picture, as large as a message shows it
const SIDE: u32 = 480;
/// At the same time
const FETCHES: usize = 4;

/// Which videos were asked for, so that each is fetched once however often it comes on the screen.
#[derive(Default)]
pub(super) struct VideoPreviews {
    asked: HashSet<(ChatId, String)>,
    waiting: VecDeque<(ChatId, String)>,
    running: usize,
}

impl VideoPreviews {
    /// Another account comes. What is still running finds no message any more.
    pub(super) fn forget(&mut self) {
        self.asked.clear();
        self.waiting.clear();
    }
}

/// How many bytes of a video of this size and length to fetch for its picture.
fn first_bytes(size: u64, seconds: u32) -> u64 {
    let second = size / u64::from(seconds.max(1));
    second.clamp(LEAST, MOST).next_multiple_of(PIECE as u64)
}

/// Opens the first bytes of an encrypted video, of which only whole pieces count unless it is all of the file.
fn open_start(key: &[u8], sidecar: Option<&[u8]>, sealed: &[u8], size: u64) -> Option<Vec<u8>> {
    use aes::cipher::{BlockModeDecrypt, KeyInit, KeyIvInit, block_padding::NoPadding};
    use hmac::{Hmac, Mac};
    let keys = DownloadUtils::get_media_keys(key, Kind::Video).ok()?;
    let (iv, cipher, check) = (keys.iv.into_bytes(), keys.cipher_key.into_bytes(), keys.mac_key.into_bytes());
    // Padded to whole blocks, with a checksum of its own at the end
    let all = (size / BLOCK as u64 + 1) * BLOCK as u64 + CHECKSUM as u64;
    let whole = sealed.len() as u64 >= all;
    let used = if whole { all as usize } else { sealed.len() / PIECE * PIECE };
    let sealed = &sealed[..used];
    if let Some(sidecar) = sidecar.filter(|sidecar| !sidecar.is_empty()) {
        let sums = sidecar.chunks_exact(CHECKSUM);
        if sums.len() < sealed.len().div_ceil(PIECE) {
            return None;
        }
        for (number, (piece, sum)) in sealed.chunks(PIECE).zip(sums).enumerate() {
            let at = number * PIECE;
            let mut mac = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(&check).ok()?;
            mac.update(if at == 0 { &iv } else { &sealed[at - BLOCK..at] });
            mac.update(piece);
            mac.verify_truncated_left(sum).ok()?;
        }
    }
    let blocks = sealed.len().saturating_sub(if whole { CHECKSUM } else { 0 }) / BLOCK * BLOCK;
    let mut clear = cbc::Decryptor::<aes::Aes256>::new(&cipher.into(), &iv.into())
        .decrypt_padded_vec::<NoPadding>(&sealed[..blocks])
        .ok()?;
    clear.truncate(usize::try_from(size).unwrap_or(usize::MAX));
    (!clear.is_empty()).then_some(clear)
}

/// Whether what a message brought along is already as sharp as what would be fetched.
fn sharp(thumbnail: &[u8]) -> bool {
    image::ImageReader::new(io::Cursor::new(thumbnail))
        .with_guessed_format()
        .ok()
        .and_then(|reader| reader.into_dimensions().ok())
        .is_some_and(|(width, height)| width.max(height) >= SIDE / 2)
}

/// Fetches the start of the video and makes a JPEG out of it. It blocks. The error says whether it may work later.
fn fetch(video: &wa::message::VideoMessage) -> Result<Vec<u8>, (String, bool)> {
    let size = video.file_length.unwrap_or_default();
    let count = first_bytes(size, video.seconds.unwrap_or_default());
    let hosts = MediaRoute::default_hosts().hosts;
    let requests = DownloadUtils::prepare_download_requests_with_hosts(video, &hosts)
        .map_err(|error| (error.to_string(), false))?;
    let mut failure = ("no address".to_owned(), false);
    for request in requests {
        let answer = crate::proxy::agent()
            .get(&request.url)
            .header("Range", &format!("bytes=0-{}", count - 1))
            .config()
            .timeout_global(Some(TIME))
            .build()
            .call()
            .and_then(|mut response| {
                let mut bytes = Vec::new();
                // A server that ignores the range sends everything
                response.body_mut().as_reader().take(count).read_to_end(&mut bytes)?;
                Ok(bytes)
            });
        match answer {
            Ok(sealed) => {
                let clear = match video.media_key.as_deref() {
                    Some(key) => open_start(key, video.streaming_sidecar.as_deref(), &sealed, size)
                        .ok_or(("the start cannot be opened".to_owned(), false))?,
                    None => sealed,
                };
                let still = crate::animation::still_of_start(&clear, SIDE)
                    .ok_or(("nothing to see at the start".to_owned(), false))?;
                return encode_jpeg(&image::DynamicImage::ImageRgba8(still), 75).map_err(|error| (error, false));
            }
            // WhatsApp deletes files after some weeks
            Err(ureq::Error::StatusCode(code)) => failure = (format!("status {code}"), code >= 500),
            Err(error) => failure = (error.to_string(), true),
        }
    }
    Err(failure)
}

impl Worker {
    /// Fetches the picture of a video that is on the screen and not downloaded.
    pub(super) fn fetch_video_preview(&mut self, chat: ChatId, id: String) {
        if self.client.is_some() && self.video_previews.asked.insert((chat.clone(), id.clone())) {
            self.video_previews.waiting.push_back((chat, id));
            self.next_video_preview();
        }
    }

    fn next_video_preview(&mut self) {
        while self.video_previews.running < FETCHES {
            // What was asked for last is most likely still on the screen
            let Some((chat, id)) = self.video_previews.waiting.pop_back() else { return };
            let known = self.archive.message(&chat, &id).ok().flatten().and_then(|message| message.thumbnail);
            if known.is_some_and(|thumbnail| sharp(&thumbnail)) {
                continue;
            }
            let raw = self.archive.raw(&chat, &id).ok().flatten();
            let video = raw.and_then(|raw| wa::Message::decode_from_slice(&raw).ok()).and_then(|message| {
                let base = message.base_message();
                base.video_message.as_option().or(base.ptv_message.as_option()).cloned()
            });
            let Some(video) = video else { continue };
            self.video_previews.running += 1;
            let commands = self.commands.clone();
            tokio::task::spawn_blocking(move || {
                let (picture, again) = match fetch(&video) {
                    Ok(picture) => (Some(picture), false),
                    Err((error, again)) => {
                        log::debug!("no picture of a video: {error}");
                        (None, again)
                    }
                };
                let _ = commands.send(Command::VideoPreviewFetched { chat, id, picture, again });
            });
        }
    }

    pub(super) fn video_preview_fetched(&mut self, chat: ChatId, id: String, picture: Option<Vec<u8>>, again: bool) {
        self.video_previews.running = self.video_previews.running.saturating_sub(1);
        match picture.map(|picture| self.archive.put_thumbnail(&chat, &id, &picture)) {
            Some(Ok(true)) => self.emit_message(&chat, &id),
            Some(Err(error)) => log::warn!("could not keep the picture of a video: {error}"),
            _ => {}
        }
        if again {
            self.video_previews.asked.remove(&(chat, id));
        }
        self.next_video_preview();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatsapp_rust::wacore::upload::MediaEncryptor;

    fn seal(clear: &[u8]) -> (Vec<u8>, [u8; 32], Vec<u8>) {
        let mut encryptor = MediaEncryptor::new_with_sidecar(Kind::Video, true).unwrap();
        let mut sealed = Vec::new();
        encryptor.update(clear, &mut sealed);
        let info = encryptor.finalize(&mut sealed).unwrap();
        (sealed, *info.media_key.as_bytes(), info.streaming_sidecar.unwrap().into_vec())
    }

    #[test]
    fn a_second_of_the_video_is_enough() {
        assert_eq!(first_bytes(1_000_000, 10), LEAST);
        assert_eq!(first_bytes(10_000_000, 10), (1_000_000u64).next_multiple_of(PIECE as u64));
        assert_eq!(first_bytes(500_000_000, 10), MOST);
        assert_eq!(first_bytes(0, 0), LEAST);
    }

    #[test]
    fn opens_the_start_and_the_whole() {
        let clear: Vec<u8> = (0..400_000u32).map(|number| (number * 7 % 251) as u8).collect();
        let (sealed, key, sidecar) = seal(&clear);
        let size = clear.len() as u64;
        let start = open_start(&key, Some(&sidecar), &sealed[..150_000], size).expect("two pieces");
        assert_eq!(start, clear[..2 * PIECE]);
        assert_eq!(open_start(&key, None, &sealed[..150_000], size).unwrap(), start);
        assert_eq!(open_start(&key, Some(&sidecar), &sealed, size).expect("everything"), clear);
    }

    #[test]
    fn refuses_what_was_changed() {
        let clear = vec![7u8; 200_000];
        let (mut sealed, key, sidecar) = seal(&clear);
        sealed[70_000] ^= 1;
        assert!(open_start(&key, Some(&sidecar), &sealed[..2 * PIECE], 200_000).is_none());
        assert!(open_start(&key, Some(&sidecar), &sealed[..PIECE], 200_000).is_some());
        assert!(open_start(&key, Some(&sidecar[..CHECKSUM]), &sealed, 200_000).is_none());
        assert!(open_start(&key, None, &[], 200_000).is_none());
    }
}
