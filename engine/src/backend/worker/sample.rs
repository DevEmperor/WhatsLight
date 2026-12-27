//! Fills the folder of an installed app with a made-up linked account, so the way from the encrypted archive to the
//! window can be tried without a phone. Used by `tools/sample.sh`, never by the normal tests.

use std::path::PathBuf;

use whatsapp_rust::wacore::store::traits::DeviceStore as _;

use crate::archive::Archive;
use crate::model::{Chat, Content, Delivery, Media, MediaState, Message};

const EMMA: &str = "447700900101@s.whatsapp.net";
const NOAH: &str = "447700900102@s.whatsapp.net";
const HIKE: &str = "120363000000000001@g.us";
const ME: &str = "447700900100@s.whatsapp.net";

fn message(chat: &str, id: String, sender: &str, timestamp: i64, content: Content) -> Message {
    Message {
        id,
        chat: chat.into(),
        sender: sender.into(),
        sender_name: None,
        from_me: sender == ME,
        timestamp,
        history_order: None,
        content,
        status: if sender == ME { Delivery::Read } else { Delivery::None },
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

fn text(text: impl Into<String>) -> Content {
    Content::Text { text: text.into(), preview: None }
}

#[tokio::test]
#[ignore = "needs a folder to fill, see tools/sample.sh"]
async fn fill() {
    let folder = PathBuf::from(std::env::var_os("WHATSLIGHT_SAMPLE").expect("WHATSLIGHT_SAMPLE names the folder"));
    let hex = std::env::var("WHATSLIGHT_SAMPLE_KEY").expect("WHATSLIGHT_SAMPLE_KEY is the key of the archive");
    let key: [u8; 32] =
        std::array::from_fn(|at| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap());

    let store = super::device_store::open_with_key(&folder.join("session.db"), &key).await.unwrap();
    let mut device = store.load().await.unwrap().unwrap_or_default();
    device.pn = Some(ME.parse().unwrap());
    device.lid = Some("100000000000001@lid".parse().unwrap());
    store.save(&device).await.unwrap();

    let archive = Archive::open_encrypted_for_test(&folder.join("archive.db"), &key).unwrap();
    let now = crate::util::now();
    // Set by the first sync. Without it, chats stay hidden until the phone says which ones are locked.
    archive.set_meta("chat_privacy_ready_v1", "complete").unwrap();
    archive.set_meta("me_pn", ME).unwrap();
    archive.begin_batch().unwrap();
    for (id, name) in [(EMMA, "Emma Clarke"), (NOAH, "Noah Bennett"), (HIKE, "Weekend hike")] {
        archive.upsert_chat(&Chat::new(id.into(), name.into())).unwrap();
    }
    archive.set_participants(HIKE, &[EMMA.into(), NOAH.into(), ME.into()]).unwrap();
    for number in 0..5000_i64 {
        let sender = if number % 3 == 0 { ME } else { EMMA };
        let words = format!("Message {number} of a long chat, sent to see how loading older ones feels");
        let at = now - (5000 - number) * 600;
        archive.insert_message(&message(EMMA, format!("LONG{number}"), sender, at, text(words)), None).unwrap();
        archive.touch_activity(EMMA, at).unwrap();
    }
    for (number, (sender, words)) in
        [(EMMA, "Shall we take the early train?"), (NOAH, "Yes, the one at ten past eight"), (ME, "I'll bring coffee ☕")]
            .into_iter()
            .enumerate()
    {
        let at = now - 300 + number as i64 * 60;
        archive.insert_message(&message(HIKE, format!("HIKE{number}"), sender, at, text(words)), None).unwrap();
        archive.touch_activity(HIKE, at).unwrap();
    }
    let voice = |path: Option<PathBuf>| Content::Audio {
        media: Media {
            mime: "audio/ogg; codecs=opus".into(),
            size: 9000,
            width: None,
            height: None,
            album: None,
            path,
            state: MediaState::Idle,
        },
        seconds: Some(12),
        voice_note: true,
        waveform: (0..64).map(|at| (at * 7 % 100) as u8).collect(),
    };
    archive.insert_message(&message(NOAH, "VOICE".into(), NOAH, now - 7200, voice(None)), None).unwrap();
    // For tests/speech.sh, which puts a file there
    if let Some(path) = std::env::var_os("WHATSLIGHT_SAMPLE_VOICE") {
        archive.insert_message(&message(EMMA, "SPOKEN".into(), EMMA, now - 100, voice(Some(path.into()))), None).unwrap();
    }
    let spoken = crate::more::Spoken { text: "The lighthouse opens at nine.".into(), times: vec![4, 9, 21, 30, 34] };
    archive.save_transcript(NOAH, "VOICE", &spoken).unwrap();
    archive.touch_activity(NOAH, now - 7200).unwrap();
    archive.set_unread(NOAH, 1).unwrap();
    archive.set_pinned(HIKE, true).unwrap();
    archive.end_batch().unwrap();
}
