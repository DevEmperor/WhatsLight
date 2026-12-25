//! Status updates beyond text and pictures: videos, voice, fonts, answers, reactions, who saw what, and for whom they
//! are.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use wa::sync_action_value::status_privacy_action::StatusDistributionMode as Mode;
use whatsapp_rust::StatusSendOptions;

use super::*;
use crate::model::StatusUpdate;

/// WhatsApp cuts longer videos into pieces of this length.
const VIDEO_SECONDS: u32 = 90;

impl Worker {
    /// Sends a status update and files it like one of the phone.
    fn post_status(&mut self, attempt: u64, message: wa::Message, content: Content, background: Option<u32>) {
        let Some((client, people, privacy)) = self.status_send_target(attempt) else { return };
        let voice = self.voice();
        let session = self.account_session;
        tokio::spawn(async move {
            let raw = message.encode_to_vec();
            let options = StatusSendOptions::default().with_privacy(privacy);
            match client.status().send_raw(message, &people, options).await {
                Ok(sent) => voice.ask(Ask::StatusSent {
                    attempt,
                    id: sent.message_id.to_string(),
                    content: Box::new(content),
                    background,
                    raw,
                }),
                Err(error) => {
                    let _ = voice.commands.send(Command::StatusFailed { session, attempt, error: error.to_string() });
                }
            }
        });
    }

    pub(super) fn status_sent(
        &mut self,
        attempt: u64,
        id: String,
        content: Content,
        background: Option<u32>,
        raw: &[u8],
    ) {
        self.status_posted(attempt, id.clone(), content, background);
        let _ = self.archive.set_status_raw(&id, raw);
        self.emit_statuses();
    }

    pub(super) fn status_text(&mut self, attempt: u64, text: String, background: u32, font: i32) {
        use wa::message::extended_text_message::FontType;
        let mut words = wa::message::ExtendedTextMessage::default();
        words.text = Some(text.clone());
        words.background_argb = Some(background);
        words.text_argb = Some(0xffff_ffff);
        words.font = Some(match font {
            1 => FontType::SYSTEM_TEXT,
            2 => FontType::FB_SCRIPT,
            6 => FontType::SYSTEM_BOLD,
            7 => FontType::MORNINGBREEZE_REGULAR,
            8 => FontType::CALISTOGA_REGULAR,
            9 => FontType::EXO2_EXTRABOLD,
            10 => FontType::COURIERPRIME_BOLD,
            _ => FontType::SYSTEM,
        }
        .into());
        let mut message = wa::Message::default();
        message.extended_text_message = MessageField::some(words);
        self.post_status(attempt, message, Content::Text { text, preview: None }, Some(background));
    }

    pub(super) fn status_video(&mut self, attempt: u64, path: PathBuf, caption: &str) {
        let Some((client, _, _)) = self.status_send_target(attempt) else { return };
        let voice = self.voice();
        let session = self.account_session;
        let caption = Some(caption.trim().to_owned()).filter(|caption| !caption.is_empty());
        tokio::spawn(async move {
            let prepared = async {
                let bytes = tokio::fs::read(&path).await.map_err(|error| error.to_string())?;
                let mut video = prepare_media(&client, bytes, "video/mp4", None, false, None).await?;
                if let Content::Video { caption: slot, media, seconds, .. } = &mut video.content {
                    if seconds.is_some_and(|seconds| seconds > VIDEO_SECONDS) {
                        return Err(format!("A status video can last {VIDEO_SECONDS} seconds"));
                    }
                    slot.clone_from(&caption);
                    media.path = Some(path);
                }
                if let Some(proto) = video.message.video_message.as_option_mut() {
                    proto.caption = caption;
                }
                Ok(video)
            }
            .await;
            match prepared {
                Ok(video) => voice.ask(Ask::StatusReady {
                    attempt,
                    message: Box::new(video.message),
                    content: Box::new(video.content),
                    background: None,
                }),
                Err(error) => {
                    let _ = voice.commands.send(Command::StatusFailed { session, attempt, error });
                }
            }
        });
    }

    /// Posts a recording from a WAV or Ogg file.
    pub(super) fn status_voice(&mut self, attempt: u64, path: PathBuf, background: u32) {
        let Some((client, _, _)) = self.status_send_target(attempt) else { return };
        let voice = self.voice();
        let session = self.account_session;
        let dir = self.dirs.media_cache_dir();
        tokio::spawn(async move {
            let prepared = async {
                let bytes = tokio::fs::read(&path).await.map_err(|error| error.to_string())?;
                let (bytes, seconds, waveform) = tokio::task::spawn_blocking(move || {
                    let mut samples = crate::voice::decode(&bytes)?;
                    crate::voice::normalize(&mut samples);
                    let seconds = (samples.len() as f64 / f64::from(crate::voice::RATE)).round().max(1.0) as u32;
                    let waveform = crate::voice::waveform(&samples);
                    crate::voice::encode(&samples).map(|bytes| (bytes, seconds, waveform))
                })
                .await
                .map_err(|error| error.to_string())??;
                let mut note = prepare_voice(&client, bytes, seconds, waveform, None).await?;
                let file = dir.join(format!("status-{attempt}.ogg"));
                tokio::fs::create_dir_all(&dir).await.map_err(|error| error.to_string())?;
                tokio::fs::write(&file, &note.bytes).await.map_err(|error| error.to_string())?;
                if let Content::Audio { media, .. } = &mut note.content {
                    media.path = Some(file);
                }
                if let Some(audio) = note.message.audio_message.as_option_mut() {
                    audio.background_argb = Some(background);
                }
                Ok::<_, String>(note)
            }
            .await;
            match prepared {
                Ok(note) => voice.ask(Ask::StatusReady {
                    attempt,
                    message: Box::new(note.message),
                    content: Box::new(note.content),
                    background: Some(background),
                }),
                Err(error) => {
                    let _ = voice.commands.send(Command::StatusFailed { session, attempt, error });
                }
            }
        });
    }

    pub(super) fn status_ready(
        &mut self,
        attempt: u64,
        message: wa::Message,
        content: Content,
        background: Option<u32>,
    ) {
        self.post_status(attempt, message, content, background);
    }

    /// An update of somebody else with its protobuf, as answers quote it.
    fn status_of(&self, id: &str) -> Option<(StatusUpdate, wa::Message)> {
        let status = self.archive.status(id).ok().flatten()?;
        let raw = self.archive.status_raw(id).ok().flatten()?;
        Some((status, wa::Message::decode_from_slice(&raw).ok()?))
    }

    /// Answers an update in the chat with the person who posted it.
    pub(super) fn reply_status(&mut self, id: &str, text: String) {
        let Some((status, original)) = self.status_of(id) else {
            return self.sorry("Could not answer", "This status update is no longer there");
        };
        let Some(author) = Self::jid_of(&status.sender) else { return };
        self.ensure_chat(&status.sender, status.sender_name.as_deref());
        let mut context = wa::ContextInfo::default();
        context.stanza_id = Some(id.to_owned());
        context.participant = Some(author.to_non_ad_string());
        context.remote_jid = Some(Jid::status_broadcast().to_string());
        context.quoted_message = MessageField::some(original);
        let mut words = wa::message::ExtendedTextMessage::default();
        words.text = Some(text.clone());
        words.context_info = MessageField::some(context);
        let mut message = wa::Message::default();
        message.extended_text_message = MessageField::some(words);
        self.send_own(&status.sender, message, Content::Text { text, preview: None });
    }

    /// Reacts to an update. Only the person who posted it learns about it.
    pub(super) fn react_status(&mut self, id: String, emoji: String) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let Some((status, _)) = self.status_of(&id) else { return };
        let Some(author) = Self::jid_of(&status.sender) else { return };
        let voice = self.voice();
        self.in_background("Could not send the reaction", async move {
            let mut key = wa::MessageKey::default();
            key.remote_jid = Some(Jid::status_broadcast().to_string());
            key.from_me = Some(false);
            key.id = Some(id.clone());
            key.participant = Some(author.to_non_ad_string());
            let mut reaction = wa::message::ReactionMessage::default();
            reaction.key = MessageField::some(key);
            reaction.text = Some(emoji.clone());
            reaction.sender_timestamp_ms = Some(crate::util::now() * 1000);
            let mut message = wa::Message::default();
            message.reaction_message = MessageField::some(reaction);
            client.status().send_raw(message, &[author], StatusSendOptions::default()).await?;
            voice.tell(Tell::Event("status_reacted", json!({"id": id, "emoji": emoji})));
            Ok::<_, whatsapp_rust::SendError>(())
        });
    }

    pub(super) fn delete_status(&mut self, id: String) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let (people, privacy) = match self.status_recipients(&client) {
            Ok(target) => target,
            Err(error) => return self.sorry("Could not delete the status update", error),
        };
        let voice = self.voice();
        self.in_background("Could not delete the status update", async move {
            let message = whatsapp_rust::MessageId::new(&id).map_err(|error| error.to_string())?;
            let options = StatusSendOptions::default().with_privacy(privacy);
            client.status().revoke(message, &people, options).await.map_err(|error| error.to_string())?;
            voice.ask(Ask::StatusGone { id });
            Ok::<_, String>(())
        });
    }

    pub(super) fn status_gone(&mut self, id: &str) {
        let _ = self.archive.remove_status(id);
        self.emit_statuses();
    }

    pub(super) fn mute_status(&mut self, person: &str, on: bool) {
        let _ = self.archive.mute_status(person, on);
        self.emit_muted_status();
        let Some((client, jid)) = self.connected_client().zip(Self::jid_of(person)) else { return };
        self.in_background("Could not mute the updates on your phone", async move {
            client.chat_actions().set_user_status_mute(&jid, on).await
        });
    }

    pub(super) fn emit_muted_status(&self) {
        self.tell(Tell::MutedStatus(self.archive.muted_status().unwrap_or_default()));
    }

    /// What updates have beside their content: the font of a text, our reactions, how many saw our own.
    pub(in crate::backend::worker) fn emit_status_details(&self, statuses: &[StatusUpdate]) {
        let mut details = BTreeMap::new();
        for status in statuses {
            let mut about = serde_json::Map::new();
            if let Some((_, message)) = self.status_of(&status.id) {
                if let Some(font) = message.extended_text_message.as_option().and_then(|text| text.font) {
                    about.insert("font".into(), json!(font as i32));
                }
            }
            if status.from_me {
                let views = self.archive.status_views(&status.id).unwrap_or_default();
                about.insert("views".into(), json!(views.len()));
                about.insert("reactions".into(), json!(views.iter().filter(|view| !view.reaction.is_empty()).count()));
            }
            if !about.is_empty() {
                details.insert(status.id.clone(), Value::Object(about));
            }
        }
        self.tell(Tell::Event("status_details", json!(details)));
    }

    pub(super) fn emit_status_viewers(&self, id: String) {
        let people = self.archive.status_views(&id).unwrap_or_default();
        self.tell(Tell::StatusViewers { id, people });
    }

    /// Somebody saw one of our updates, or an audience or mute was changed on the phone.
    pub(super) fn status_event(&mut self, event: &wa_events::Event) {
        match event {
            wa_events::Event::Receipt(receipt)
                if receipt.source.chat.is_status_broadcast()
                    && matches!(receipt.r#type, ReceiptType::Read | ReceiptType::Played) =>
            {
                let person = self.canonical(&receipt.source.sender);
                if self.is_me(&person) {
                    return;
                }
                let at = receipt.timestamp.as_secs();
                let mut seen = false;
                for id in &receipt.message_ids {
                    seen |= self.archive.put_status_view(id, &person, at).unwrap_or(false);
                }
                if seen {
                    self.emit_statuses();
                }
            }
            wa_events::Event::UserStatusMuteUpdate(update) => {
                let person = self.canonical(&update.jid);
                let _ = self.archive.mute_status(&person, update.muted);
                self.emit_muted_status();
            }
            wa_events::Event::StatusPrivacyUpdate(_) => self.emit_status_audience(),
            _ => {}
        }
    }

    /// Somebody reacted to one of our updates.
    pub(in crate::backend::worker) fn status_reaction(&mut self, base: &wa::Message, info: &MessageInfo) {
        let Some(reaction) = base.reaction_message.as_option() else { return };
        let Some(id) = reaction.key.as_option().and_then(|key| key.id.clone()) else { return };
        let person = self.canonical(&info.source.sender);
        let _ = self.archive.put_status_view(&id, &person, info.timestamp.as_secs());
        let _ = self.archive.react_status_view(&id, &person, reaction.text.as_deref().unwrap_or_default());
        self.emit_statuses();
    }

    /// For whom our updates are.
    pub(super) fn emit_status_audience(&self) {
        let audience = self.client.as_ref().and_then(|client| client.status().audience());
        let mode = audience.as_ref().and_then(|audience| audience.mode).and_then(|mode| mode.as_known());
        let mode = match mode {
            Some(Mode::CONTACTS) => "contacts",
            Some(Mode::DENY_LIST) => "except",
            Some(Mode::ALLOW_LIST) => "only",
            Some(_) => "list",
            None => "",
        };
        let people = audience.map(|audience| audience.user_jid.clone()).unwrap_or_default();
        let people: Vec<ChatId> =
            people.iter().filter_map(|id| id.parse::<Jid>().ok()).map(|jid| self.canonical(&jid)).collect();
        self.tell(Tell::Event("status_audience", json!({"mode": mode, "people": people})));
    }

    pub(super) fn status_audience(&mut self, mode: &str, people: &[ChatId]) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let mode = match mode {
            "contacts" => Mode::CONTACTS,
            "except" => Mode::DENY_LIST,
            "only" => Mode::ALLOW_LIST,
            _ => return,
        };
        let mut action = wa::sync_action_value::StatusPrivacyAction::default();
        action.mode = Some(mode.into());
        action.user_jid = people.iter().filter_map(|id| Self::jid_of(id)).map(|jid| jid.to_string()).collect();
        if let Some(current) = client.status().audience() {
            action.custom_lists.clone_from(&current.custom_lists);
        }
        let voice = self.voice();
        self.in_background("Could not change who sees your updates", async move {
            let mut value = wa::SyncActionValue::default();
            value.status_privacy = MessageField::some(action);
            value.timestamp = Some(crate::util::now() * 1000);
            let schema = &whatsapp_rust::wacore::appstate::schemas::STATUS_PRIVACY;
            client.send_app_state_action(schema, &[], &value).await?;
            voice.ask(Ask::LoadStatusAudience);
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }
}
