//! Messages written without a connection wait and go out later, and failed ones can be sent again.
//!
//! WhatsApp recognises a message by its id, so sending one twice after a lost answer shows it only once.

use super::*;

#[derive(Default)]
pub(in crate::backend::worker) struct Outbox {
    /// Counts the connections, to tell whether one was lost while a message was on its way
    connection: u64,
    sending: HashMap<(ChatId, String), u64>,
}

impl Outbox {
    pub(super) fn connected(&mut self) {
        self.connection += 1;
    }
}

impl Worker {
    /// Files an outgoing message, and sends it now or as soon as there is a connection. False if it could not be filed,
    /// and then it is not sent either.
    pub(in crate::backend::worker) fn dispatch(
        &mut self,
        client: Arc<Client>,
        jid: Jid,
        row: Message,
        raw: Vec<u8>,
        message: wa::Message,
        expiration: Option<u32>,
        done: Option<oneshot::Sender<()>>,
    ) -> bool {
        let (chat, id) = (row.chat.clone(), row.id.clone());
        if !self.store_message(row, Some(raw), None) {
            return false;
        }
        if let Err(error) = self.archive.put_outbox(&chat, &id, expiration) {
            log::warn!("could not note a message as waiting: {error}");
        }
        if !client.is_socket_connected() {
            log::info!("outbox: a message waits for the connection");
            return true;
        }
        self.more.outbox.sending.insert((chat.clone(), id.clone()), self.more.outbox.connection);
        tokio::spawn(send_outgoing(client, self.commands.clone(), chat, jid, id, message, expiration, done));
        true
    }

    /// Takes the answer to a message. True if it failed only because the connection was lost, so it goes on waiting.
    pub(in crate::backend::worker) fn outbox_settled(&mut self, chat: &str, id: &str, failed: bool) -> bool {
        let began = self.more.outbox.sending.remove(&(chat.to_owned(), id.to_owned()));
        let connected = self.connected_client().is_some();
        if failed && let Some(began) = began && (!connected || began != self.more.outbox.connection) {
            if connected {
                self.flush_outbox();
            }
            return true;
        }
        if let Err(error) = self.archive.take_outbox(chat, id) {
            log::warn!("could not take a message off the waiting list: {error}");
        }
        false
    }

    /// Sends everything that waits, one after the other.
    pub(in crate::backend::worker) fn flush_outbox(&mut self) {
        if !self.privacy_ready {
            return;
        }
        let Some(client) = self.connected_client() else { return };
        let mut jobs = Vec::new();
        for waiting in self.archive.outbox().unwrap_or_default() {
            let key = (waiting.chat.clone(), waiting.id.clone());
            if self.more.outbox.sending.contains_key(&key) {
                continue;
            }
            let raw = self.archive.raw(&waiting.chat, &waiting.id).ok().flatten();
            let message = raw.and_then(|raw| wa::Message::decode_from_slice(&raw).ok());
            let jid = Self::jid_of(&waiting.chat).filter(|_| self.destination_writable(&waiting.chat));
            let (Some(message), Some(jid)) = (message, jid) else {
                let _ = self.archive.take_outbox(&waiting.chat, &waiting.id);
                let _ = self.archive.set_status(&waiting.chat, &waiting.id, Delivery::Failed, crate::util::now());
                self.emit_message(&waiting.chat, &waiting.id);
                self.emit_chat(&waiting.chat);
                continue;
            };
            self.awaiting_ack.insert(waiting.id.clone(), AwaitingAck::Message(waiting.chat.clone()));
            self.more.outbox.sending.insert(key, self.more.outbox.connection);
            jobs.push((waiting, jid, message));
        }
        if jobs.is_empty() {
            return;
        }
        log::info!("outbox: sending {} waiting messages", jobs.len());
        let commands = self.commands.clone();
        tokio::spawn(async move {
            for (waiting, jid, message) in jobs {
                let crate::archive::Waiting { chat, id, expiration } = waiting;
                send_outgoing(client.clone(), commands.clone(), chat, jid, id, message, expiration, None).await;
            }
        });
    }

    /// What to say when a file or recording does not reach WhatsApp. The window can then ask for the same command again.
    pub(in crate::backend::worker) fn upload_failed(
        &self,
        again: Command,
        name: String,
    ) -> impl FnOnce(String) + Send + 'static {
        let voice = self.voice();
        move |error| {
            let chat = match &again {
                Command::SendFiles { chat, .. }
                | Command::SendVoice { chat, .. }
                | Command::SendGif { chat, .. }
                | Command::SendSticker { chat, .. } => chat.clone(),
                _ => ChatId::new(),
            };
            let error = failure_text(voice.locale, &error);
            voice.tell(Tell::UploadFailed { files: Box::new(again), chat, name, error });
        }
    }

    /// Sends a failed message again.
    pub(super) fn retry(&mut self, chat: &str, id: &str) {
        let raw = self.archive.raw(chat, id).ok().flatten();
        let message = raw.and_then(|raw| wa::Message::decode_from_slice(&raw).ok());
        if message.as_ref().is_some_and(never_uploaded) {
            return self.send_sticker_again(chat, id);
        }
        let expiration =
            message.map(|message| message.base_message().get_ephemeral_expiration().filter(|seconds| *seconds > 0));
        let Some(expiration) = expiration else {
            return self.sorry("Message not sent", "The original message is not stored on this computer");
        };
        if !self.archive.unfail(chat, id).unwrap_or(false) {
            return;
        }
        if let Err(error) = self.archive.put_outbox(chat, id, expiration) {
            log::warn!("could not note a message as waiting: {error}");
        }
        self.emit_message(chat, id);
        self.emit_chat(chat);
        self.flush_outbox();
    }

    /// The new one takes the place of the one that failed.
    fn send_sticker_again(&mut self, chat: &str, id: &str) {
        if self.connected_client().is_none() {
            return self.sorry("Message not sent", "Not connected to WhatsApp");
        }
        let Some(row) = self.archive.message(chat, id).ok().flatten() else { return };
        let Some(path) = row.content.media().and_then(|media| media.path.clone()).filter(|path| path.exists()) else {
            return self.sorry("Message not sent", "The sticker is not stored on this computer");
        };
        if !self.archive.delete_message(chat, id).unwrap_or(false) {
            return;
        }
        self.emit(Event::MessageDeleted { chat: chat.to_owned(), id: id.to_owned() });
        self.emit_chat(chat);
        let quoting = row.quoted.map(|quoted| crate::model::ReplyTarget { id: quoted.id, chat: quoted.chat });
        self.send_sticker(chat.to_owned(), path, quoting);
    }
}

/// Stickers are filed before their upload, so one that failed has no address yet that others could load it from.
fn never_uploaded(message: &wa::Message) -> bool {
    message.base_message().sticker_message.as_option().is_some_and(|sticker| sticker.media_key.is_none())
}
