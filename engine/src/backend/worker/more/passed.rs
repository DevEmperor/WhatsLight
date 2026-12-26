//! Older messages of a group that a member passes on to somebody who just joined. They come as one packed file.
//!
//! WhatsApp cannot tell whether that member changed them. So only what the messages say is taken over, and nothing that
//! is here already changes because of them.

use std::io::Read;

use whatsapp_rust::download::DownloadLimits;

use super::*;

/// Far more than the hundred messages a phone passes on
const MOST: u64 = 64 * 1024 * 1024;
const TRIES: u64 = 3;
/// How many messages the window gets anew, which is more than one page
const SHOWN: usize = 200;

fn unpack(packed: &[u8], most: u64) -> Result<Vec<wa::WebMessageInfo>, String> {
    let mut plain = Vec::new();
    let mut unpacked = flate2::read::ZlibDecoder::new(packed).take(most + 1);
    unpacked.read_to_end(&mut plain).map_err(|error| error.to_string())?;
    if plain.len() as u64 > most {
        return Err("it is too large".into());
    }
    let history = wa::GroupHistory::decode_from_slice(&plain).map_err(|error| error.to_string())?;
    Ok(history.messages.into_iter().chain(history.out_of_window_pinned_messages).collect())
}

/// The message itself, when it was written and by whom. Reactions, receipts and the like are left out.
fn told(message: wa::WebMessageInfo, group: &str) -> Option<wa::HistorySyncMsg> {
    let from = message.key.as_option()?;
    let author = message.participant.clone().or_else(|| from.participant.clone()).filter(|author| !author.is_empty())?;
    if from.remote_jid.as_deref() != Some(group) {
        return None;
    }
    let mut key = wa::MessageKey::default();
    key.remote_jid = from.remote_jid.clone();
    key.from_me = Some(false);
    key.id = from.id.clone();
    key.participant = Some(author.clone());
    let mut kept = wa::WebMessageInfo::default();
    kept.key = MessageField::some(key);
    kept.participant = Some(author);
    kept.message_timestamp = message.message_timestamp;
    kept.message_secret = message.message_secret;
    kept.message = message.message;
    let mut entry = wa::HistorySyncMsg::default();
    entry.message = MessageField::some(kept);
    Some(entry)
}

impl Worker {
    /// Fetches what a member passed on to us.
    pub(in crate::backend::worker) fn history_passed_on(&mut self, message: &wa::Message, info: &MessageInfo) {
        let Some(bundle) = message.base_message().message_history_bundle.as_option().cloned() else { return };
        let receivers = bundle.message_history_metadata.as_option().map_or(&[][..], |facts| &facts.history_receivers);
        let for_us = receivers.is_empty() || receivers.iter().any(|id| self.is_me(&self.canonical_str(id)));
        if info.source.is_from_me || !for_us {
            return;
        }
        let Some(client) = self.connected_client() else { return };
        let chat = self.canonical(&info.source.chat);
        let until = info.timestamp.as_millis() / 1000;
        let voice = self.voice();
        tokio::spawn(async move {
            for attempt in 1..=TRIES {
                match client.download(&bundle, DownloadLimits::new(MOST, MOST)).await {
                    Ok(packed) => {
                        return match tokio::task::spawn_blocking(move || unpack(&packed, MOST)).await {
                            Ok(Ok(messages)) => voice.ask(Ask::PassedOn { chat, until, messages }),
                            Ok(Err(error)) => log::warn!("passed on messages could not be read: {error}"),
                            Err(_) => log::warn!("passed on messages could not be read"),
                        };
                    }
                    Err(error) => log::warn!("passed on messages could not be loaded: {error}"),
                }
                tokio::time::sleep(Duration::from_secs(10 * attempt)).await;
            }
        });
    }

    /// Files them. They must be from the time before we came into the group, as we know the rest ourselves.
    pub(super) fn file_passed_on(&mut self, chat: ChatId, until: i64, messages: Vec<wa::WebMessageInfo>) {
        let mut conversation = wa::Conversation::default();
        conversation.id = chat.clone();
        conversation.messages = messages.into_iter().filter_map(|message| told(message, &chat)).collect();
        let mut parsed = parse_conversation(conversation);
        parsed.revoked.clear();
        parsed.poll_updates.clear();
        parsed.reactions.clear();
        parsed.clips.clear();
        parsed.pins.clear();
        parsed.notices.clear();
        let before = self.came_into(&chat).unwrap_or(until).min(until);
        parsed.messages.retain(|message| {
            let ours = message.sender.as_deref().is_none_or(|sender| self.is_me(&self.canonical_str(sender)));
            let known = !matches!(self.archive.message(&chat, &message.id), Ok(None));
            (1..=before).contains(&message.timestamp) && !ours && !known && message.sealed_edit.is_none()
        });
        if parsed.messages.is_empty() {
            return;
        }
        log::info!("filing {} messages somebody passed on", parsed.messages.len());
        let history = ParsedHistory { chats: vec![parsed], push_names: Vec::new(), lids: Vec::new(), stickers: Vec::new() };
        self.apply_history(history, false);
        let mut messages = self.archive.messages(&chat, None, SHOWN).unwrap_or_default();
        for message in &mut messages {
            self.polish(message);
        }
        self.emit(Event::Messages { chat: chat.clone(), messages, older: false, complete: false });
        self.emit(Event::OlderFetched { chat, more: true, silent: true });
        self.emit_chats();
    }

    /// When we joined a group, as far as it is known. Without a word about it, that is before the first message here.
    fn came_into(&self, chat: &str) -> Option<i64> {
        let notices = self.archive.notices(chat).unwrap_or_default();
        let joined = notices.iter().filter(|notice| match notice.kind.as_str() {
            "add" => notice.whom.iter().any(|id| self.is_me(id)),
            "join" => notice.whom.iter().chain([&notice.who]).any(|id| self.is_me(id)),
            _ => false,
        });
        joined.map(|notice| notice.at).max().or_else(|| Some(self.archive.oldest(chat).ok()??.timestamp))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn a_packed_history_is_read_up_to_a_size() {
        let mut history = wa::GroupHistory::default();
        history.messages = vec![wa::WebMessageInfo::default(); 3];
        let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        packer.write_all(&history.encode_to_vec()).unwrap();
        let packed = packer.finish().unwrap();
        assert_eq!(unpack(&packed, MOST).unwrap().len(), 3);
        assert!(unpack(&packed, 2).is_err());
        assert!(unpack(b"nothing", MOST).is_err());
    }
}
