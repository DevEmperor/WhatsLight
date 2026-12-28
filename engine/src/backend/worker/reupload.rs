//! Files that WhatsApp's servers do not have any more. They stay there for some weeks, after that only the phone can send
//! its copy again.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::Semaphore;
use whatsapp_rust::download::DownloadParams;
use whatsapp_rust::prelude::{Client, Jid};
use whatsapp_rust::wacore::download::Downloadable;
use whatsapp_rust::{MediaKey, MediaReuploadError, MediaReuploadRequest, MediaRetryResult, MessageId, MessageRef};

pub(super) const GONE: &str = "No longer available on WhatsApp's servers or on your phone";
pub(super) const SILENT: &str = "Your phone did not answer. Open WhatsApp there and try again";
pub(super) const UNREADABLE: &str = "Your phone sent a copy that only it can open. Open this message there";
pub(super) const BUSY: &str = "Still fetching from your phone. Try again in a moment";

/// How long the phone gets when nobody clicked, and when somebody did
const PATIENCE: Duration = Duration::from_secs(25);
const CLICKED: Duration = Duration::from_secs(45);
/// After it did not answer, files on the screen do not ask it again for a while
const SILENCE: Duration = Duration::from_secs(180);
/// Files that ask at the same time. A chat full of old pictures would flood the phone otherwise
const AT_ONCE: usize = 3;

/// A file of a message that has to come from the phone.
pub(super) struct Lost<'a> {
    pub chat: &'a Jid,
    pub id: &'a str,
    /// Who wrote it, in a group
    pub author: Option<&'a Jid>,
    pub from_me: bool,
    pub file: &'a dyn Downloadable,
}

/// The phone of this account, as far as it helps with files.
#[derive(Clone)]
pub(super) struct Phone {
    silent: Arc<Mutex<Option<Instant>>>,
    turns: Arc<Semaphore>,
}

impl Default for Phone {
    fn default() -> Self {
        Self { silent: Arc::default(), turns: Arc::new(Semaphore::new(AT_ONCE)) }
    }
}

/// Whether a failed download means that the servers do not have the file any more, or only a damaged copy.
pub(super) fn is_lost(error: &str) -> bool {
    ["403", "404", "410", "media_validation: true", "Missing direct_path"].iter().any(|sign| error.contains(sign))
}

/// Why the copy of the phone could not be used. Some phones encrypt it with a key they never tell, no other device can
/// open such a file, not even WhatsApp Web.
pub(super) fn reason(error: String) -> String {
    if error.contains("media_validation: true") { UNREADABLE.to_owned() } else { error }
}

impl Phone {
    fn is_silent(&self) -> bool {
        let silent = self.silent.lock().unwrap_or_else(PoisonError::into_inner);
        silent.is_some_and(|since| since.elapsed() < SILENCE)
    }

    fn answered(&self, answered: bool) {
        *self.silent.lock().unwrap_or_else(PoisonError::into_inner) = (!answered).then(Instant::now);
    }

    /// Asks for the file. What comes back can be downloaded, one after the other until one opens.
    pub async fn ask(&self, client: &Client, lost: &Lost<'_>, clicked: bool) -> Result<Vec<DownloadParams>, String> {
        let gone = || GONE.to_owned();
        let media_key = &MediaKey::try_from(lost.file.media_key().unwrap_or_default()).map_err(|_| gone())?;
        let id = MessageId::new(lost.id).map_err(|_| gone())?;
        if self.is_silent() && !clicked {
            return Err(SILENT.to_owned());
        }
        let _turn = self.turns.acquire().await;
        let mut failure = gone();
        for author in names(client, lost.author).await {
            // The one before may have found out while this one waited for its turn
            if self.is_silent() && !clicked {
                return Err(SILENT.to_owned());
            }
            let Ok(target) = MessageRef::new(lost.chat, id.clone(), author.as_ref(), lost.from_me) else { break };
            let request = MediaReuploadRequest { target, media_key };
            let patience = if clicked { CLICKED } else { PATIENCE };
            match tokio::time::timeout(patience, client.media_reupload().request(&request)).await {
                Ok(Ok(MediaRetryResult::Success { direct_path, message_secret })) => {
                    self.answered(true);
                    let key = media_key.as_bytes().as_slice();
                    let secret = message_secret.as_deref().filter(|secret| *secret != key);
                    let copies: Vec<_> =
                        [Some(key), secret].into_iter().flatten().filter_map(|key| copy(lost.file, &direct_path, key)).collect();
                    return if copies.is_empty() { Err(gone()) } else { Ok(copies) };
                }
                // It may know the message by the other name of its author
                Ok(Ok(result)) => {
                    log::info!("the phone does not have a file: {result:?}");
                    self.answered(true);
                    failure = gone();
                }
                // It already sends another file of this message, such as a sticker's picture beside its sound
                Ok(Err(MediaReuploadError::Conflict(_))) => return Err(BUSY.to_owned()),
                Ok(Err(MediaReuploadError::Timeout { .. })) | Err(_) => {
                    log::info!("the phone did not answer the request for a file");
                    self.answered(false);
                    failure = SILENT.to_owned();
                    if !clicked {
                        break;
                    }
                }
                Ok(Err(error)) => {
                    log::info!("the request for a file failed: {error:?}");
                    failure = gone();
                }
            }
        }
        Err(failure)
    }
}

/// The file at its new place. The phone encrypts it again, so the old hash of the encrypted bytes means nothing. The
/// hash of the file itself still has to be right.
fn copy(file: &dyn Downloadable, direct_path: &str, key: &[u8]) -> Option<DownloadParams> {
    let hash = file.file_sha256()?;
    DownloadParams::reupload(direct_path, key, hash, file.file_length().unwrap_or(0), file.app_info()).ok()
}

/// Everybody has two names since groups hide numbers. The phone looks for the message by one of them.
async fn names(client: &Client, author: Option<&Jid>) -> Vec<Option<Jid>> {
    let Some(author) = author else { return vec![None] };
    match client.get_lid_pn_entry(author).await {
        Ok(Some(entry)) => vec![Some(Jid::lid(entry.lid.as_ref())), Some(Jid::pn(entry.phone_number.as_ref()))],
        _ => vec![Some(author.clone())],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatsapp_rust::waproto::whatsapp as wa;

    #[test]
    fn a_file_that_is_gone_or_damaged_is_asked_for() {
        assert!(is_lost("the CDN rejected the media reference: MediaFailure { http_status: Some(410), .. }"));
        assert!(is_lost("every media host failed: MediaFailure { media_validation: true, .. }"));
        assert!(!is_lost("Download timed out"));
        assert!(!is_lost("every media host failed: MediaFailure { http_status: Some(503), media_validation: false, .. }"));
    }

    #[test]
    fn a_new_copy_keeps_everything_but_the_hash_of_its_encrypted_bytes() {
        let mut voice = wa::message::AudioMessage::default();
        voice.media_key = Some(vec![7; 32]);
        voice.file_sha256 = Some(vec![1; 32]);
        voice.file_enc_sha256 = Some(vec![2; 32]);
        voice.file_length = Some(4000);
        voice.direct_path = Some("/old".into());
        let again = copy(&voice, "/new", &[7; 32]).unwrap();
        assert_eq!(again.direct_path(), Some("/new"));
        assert_eq!((again.file_sha256(), again.file_length()), (voice.file_sha256(), Some(4000)));
        assert!(!again.requires_encrypted_hash());
        assert!(copy(&voice, "/new", &[7; 4]).is_none());
    }

    #[test]
    fn a_silent_phone_is_left_alone_for_a_while() {
        let phone = Phone::default();
        assert!(!phone.is_silent());
        phone.answered(false);
        assert!(phone.is_silent());
        phone.answered(true);
        assert!(!phone.is_silent());
    }
}
