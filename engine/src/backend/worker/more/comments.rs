//! Comments below the announcements of a community, where only admins write messages. They stand in the chat as answers
//! to their announcement.

use super::*;

/// The comment with its announcement quoted, the way an answer carries it.
fn answering(message: &wa::Message, id: &str, author: &str, quoted: Option<wa::Message>) -> wa::Message {
    let mut message = message.clone();
    if let Some(text) = message.conversation.take() {
        let mut long = wa::message::ExtendedTextMessage::default();
        long.text = Some(text);
        message.extended_text_message = MessageField::some(long);
    }
    let mut context = wa::ContextInfo::default();
    context.stanza_id = Some(id.to_owned());
    context.participant = Some(author.to_owned());
    if let Some(quoted) = quoted {
        context.quoted_message = MessageField::some(quoted);
    }
    let context = MessageField::some(context);
    if let Some(text) = message.extended_text_message.as_option_mut() {
        text.context_info = context;
    } else if let Some(picture) = message.image_message.as_option_mut() {
        picture.context_info = context;
    } else if let Some(sticker) = message.sticker_message.as_option_mut() {
        sticker.context_info = context;
    }
    message
}

impl Worker {
    fn original(&self, chat: &str, id: &str) -> Option<wa::Message> {
        wa::Message::decode_from_slice(&self.archive.raw(chat, id).ok().flatten()?).ok()
    }

    /// What a comment is filed as.
    pub(in crate::backend::worker) fn comment(&self, message: &wa::Message, info: &MessageInfo, target: &wa::MessageKey) -> wa::Message {
        let chat = self.canonical(&info.source.chat);
        let id = target.id.as_deref().unwrap_or_default();
        let author = target.participant.as_deref().unwrap_or_default();
        answering(message, id, author, self.original(&chat, id))
    }

    pub(super) fn send_comment(&mut self, chat: ChatId, id: String, text: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let Some(sender) = self.archive.message(&chat, &id).ok().flatten().and_then(|known| Self::jid_of(&known.sender)) else {
            return self.sorry("Could not comment", "The announcement is not stored on this computer");
        };
        // Groups know people by their private id
        let author = self.alt_jid(&sender).filter(Jid::is_lid).unwrap_or(sender);
        let mut key = wa::MessageKey::default();
        key.remote_jid = Some(jid.to_string());
        key.from_me = Some(false);
        key.id = Some(id.clone());
        key.participant = Some(author.to_non_ad_string());
        let voice = self.voice();
        self.in_background("Could not comment", async move {
            let sent = client.comments().send_text_raw(jid, key, &text).await?;
            voice.ask(Ask::Commented { chat, id, text, comment: sent.message_id.to_string() });
            Ok::<_, whatsapp_rust::send::SendError>(())
        });
    }

    /// Our own comment arrived at WhatsApp, which does not send it back to this computer.
    pub(super) fn commented(&mut self, chat: &str, id: &str, text: &str, comment: &str) {
        let author = self.archive.message(chat, id).ok().flatten().map(|known| known.sender).unwrap_or_default();
        let message = answering(&wa::Message::text(text), id, &author, self.original(chat, id));
        let (Some(jid), Some(me)) = (Self::jid_of(chat), Self::jid_of(&self.me())) else { return };
        let mut info = MessageInfo::default();
        info.id = comment.to_owned().into();
        info.source.chat = jid;
        info.source.sender = me;
        info.source.is_from_me = true;
        info.source.is_group = true;
        info.timestamp = whatsapp_rust::wacore::time::from_millis_or_now(crate::util::now() * 1000);
        self.ingest(&Arc::new(message), &info);
    }

    /// Somebody passed older messages of the group on to new members. Only their phones can open them.
    pub(in crate::backend::worker) fn history_shared(&mut self, message: &wa::Message, info: &MessageInfo) {
        let base = message.base_message();
        let Some(facts) = base.message_history_notice.as_option().and_then(|notice| notice.message_history_metadata.as_option()) else {
            return;
        };
        let chat = self.canonical(&info.source.chat);
        let notice = crate::more::Notice {
            id: info.id.to_string(),
            at: info.timestamp.as_millis() / 1000,
            kind: "history".into(),
            who: self.canonical(&info.source.sender),
            whom: facts.history_receivers.clone(),
            text: String::new(),
        };
        self.history_notices(&chat, vec![notice]);
    }
}
