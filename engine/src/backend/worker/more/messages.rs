//! Messages WhatsLight writes itself: contact cards, quizzes, events, places, and what waits for its time.

use super::*;
use crate::archive::EventAnswer;
use crate::model::{PollDraft, PollState};
use crate::more::{Answer, Card, Hunt, PAGE, Plan, Poll, Scheduled};

impl Worker {
    /// Files a message of our own and sends it, now or with the next connection. Returns its id.
    pub(super) fn send_own(&mut self, chat: &str, mut message: wa::Message, content: Content) -> Option<String> {
        if !self.destination_writable(chat) {
            self.sorry("Message not sent", "You can't send messages to this chat");
            return None;
        }
        let Some((client, jid)) = self.client.clone().zip(Self::jid_of(chat)) else {
            self.voice().offline();
            return None;
        };
        let expiration = self.apply_ephemeral(chat, &mut message);
        let id = client.generate_message_id().into_string();
        let row = Message {
            id: id.clone(),
            chat: chat.to_owned(),
            sender: self.me(),
            sender_name: None,
            from_me: true,
            timestamp: crate::util::now(),
            content,
            status: Delivery::Pending,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            history_order: None,
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        };
        self.dispatch(client, jid, row, message.encode_to_vec(), message, expiration, None);
        Some(id)
    }

    /// Sends a message whose content is what we would read from it.
    pub(super) fn send_as_read(&mut self, chat: &str, message: wa::Message) -> Option<String> {
        let content = classify(&message)?;
        self.send_own(chat, message, content)
    }

    pub(super) fn send_cards(&mut self, chat: &str, people: &[Card]) {
        let mut cards: Vec<wa::message::ContactMessage> = people
            .iter()
            .map(|person| {
                let mut card = wa::message::ContactMessage::default();
                card.display_name = Some(person.name.clone());
                card.vcard = Some(vcard(person));
                card
            })
            .collect();
        let mut message = wa::Message::default();
        match cards.len() {
            0 => return,
            1 => message.contact_message = MessageField::some(cards.remove(0)),
            count => {
                let mut list = wa::message::ContactsArrayMessage::default();
                list.display_name = Some(format!("{count} contacts"));
                list.contacts = cards;
                message.contacts_array_message = MessageField::some(list);
            }
        }
        self.send_as_read(chat, message);
    }

    pub(super) fn send_place(&mut self, chat: &str, at: (f64, f64), name: String, address: String) {
        let mut message = outgoing_location(at.0, at.1, None);
        if let Some(location) = message.location_message.as_option_mut() {
            location.name = Some(name).filter(|name| !name.is_empty());
            location.address = Some(address).filter(|address| !address.is_empty());
        }
        self.send_as_read(chat, message);
    }

    pub(super) fn send_poll_with(&mut self, chat: &str, poll: Poll) {
        let draft = PollDraft { question: poll.question, options: poll.options, multiple: poll.several && poll.correct.is_none() };
        let draft = match draft.validated() {
            Ok(draft) => draft,
            Err(error) => return self.emit(Event::PollCreated { chat: chat.to_owned(), error: Some(error.to_string()) }),
        };
        let Some(creator) = self.client.as_ref().and_then(|client| client.pn()).map(|jid| jid.to_non_ad_string()) else {
            let error = Some(crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned());
            return self.emit(Event::PollCreated { chat: chat.to_owned(), error });
        };
        let option = |name: &String| {
            let mut option = wa::message::poll_creation_message::Option::default();
            option.option_name = Some(name.clone());
            option
        };
        let mut creation = wa::message::PollCreationMessage::default();
        creation.name = Some(draft.question.clone());
        creation.options = draft.options.iter().map(option).collect();
        creation.selectable_options_count = Some(draft.selectable() as u32);
        creation.poll_content_type = Some(wa::message::PollContentType::TEXT);
        creation.end_time = poll.until;
        creation.hide_participant_name = poll.hide_voters.then_some(true);
        if let Some(name) = poll.correct.and_then(|index| draft.options.get(index)) {
            let mut correct = option(name);
            let hash = whatsapp_rust::wacore::poll::compute_option_hash(name);
            correct.option_hash = Some(super::channels::hexed(hash.as_slice()));
            creation.correct_answer = MessageField::some(correct);
            creation.poll_type = Some(wa::message::PollType::QUIZ);
        }
        let secret = secret();
        let mut message = with_secret(&secret);
        // The slots tell older apps which polls they do not know yet
        let creation = MessageField::some(creation);
        if poll.until.is_some() || poll.hide_voters {
            message.poll_creation_message_v6 = creation;
        } else if poll.correct.is_some() {
            message.poll_creation_message_v5 = creation;
        } else if draft.multiple {
            message.poll_creation_message = creation;
        } else {
            message.poll_creation_message_v3 = creation;
        }
        let state = PollState { selectable: draft.selectable(), ..PollState::default() };
        let content = Content::Poll { question: draft.question, options: draft.options, state };
        let Some(id) = self.send_own(chat, message, content) else { return };
        if let Err(error) = self.archive.save_poll(chat, &id, &creator, &secret) {
            log::warn!("could not keep the key of a poll: {error}");
        }
        let _ = self.archive.mark_poll_history(chat, &id);
        self.poll_history.finish(chat, &id);
        self.emit(Event::PollCreated { chat: chat.to_owned(), error: None });
        self.emit_message(chat, &id);
    }

    /// Sends an event, after fetching the link of its call if it has one.
    pub(super) fn send_event(&mut self, chat: ChatId, plan: Plan, link: Option<String>) {
        if !plan.call.is_empty() && link.is_none() {
            let Some((client, _)) = self.line_to(&chat) else { return };
            let media = link_media(plan.call == "video");
            let voice = self.voice();
            return self.in_background("Could not create the call link", async move {
                let link = client.voip().create_call_link(media).await.map_err(|error| error.to_string())?.url();
                voice.ask(Ask::EventReady { chat, plan, link });
                Ok::<_, String>(())
            });
        }
        let mut event = wa::message::EventMessage::default();
        event.name = Some(plan.name);
        event.description = Some(plan.text).filter(|text| !text.is_empty());
        event.start_time = Some(plan.start);
        event.end_time = plan.end;
        event.extra_guests_allowed = Some(plan.guests);
        event.is_schedule_call = link.is_some().then_some(true);
        event.join_link = link;
        if !plan.place.is_empty() {
            let mut place = wa::message::LocationMessage::default();
            place.name = Some(plan.place);
            event.location = MessageField::some(place);
        }
        let mut message = with_secret(&secret());
        message.event_message = MessageField::some(event);
        let Some(id) = self.send_as_read(&chat, message) else { return };
        let me = self.me();
        let _ = self.archive.put_event_creator(&chat, &id, &me);
        // Whoever plans an event takes part in it
        self.answered_here(&chat, &id, EventAnswer { person: me, answer: Answer::Going, guests: 0, at: 0 });
    }

    pub(super) fn answer_event(&mut self, chat: ChatId, id: String, answer: Answer, guests: i32) {
        use wa::message::event_response_message::EventResponseType as Kind;
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let known = self.archive.event_creator(&chat, &id).ok().flatten();
        let creator = known.and_then(|creator| Self::jid_of(&creator)).or_else(|| {
            let sender = Self::jid_of(&self.archive.message(&chat, &id).ok().flatten()?.sender)?;
            // Groups know people by their private id
            self.alt_jid(&sender).filter(|other| jid.is_group() && other.is_lid()).or(Some(sender))
        });
        let secret = self.archive.raw(&chat, &id).ok().flatten().and_then(|raw| message_secret_from_raw(&raw));
        let secret = secret.and_then(|secret| whatsapp_rust::MessageSecret::try_from(secret).ok());
        let Some((creator, secret)) = creator.zip(secret) else {
            return self.sorry("Could not answer", "The original event is not stored on this computer");
        };
        let response = match answer {
            Answer::Going => Kind::GOING,
            Answer::NotGoing => Kind::NOT_GOING,
            Answer::Maybe => Kind::MAYBE,
        };
        let voice = self.voice();
        self.in_background("Could not answer", async move {
            client.events().respond_raw(jid, &id, &creator, &secret, response, (guests > 0).then_some(guests)).await?;
            voice.ask(Ask::AnsweredHere { chat, id, answer, guests });
            Ok::<_, whatsapp_rust::send::SendError>(())
        });
    }

    /// Changes the words under a picture, video or document that was sent already.
    pub(super) fn edit_caption(&mut self, chat: ChatId, id: String, text: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let row = self.archive.message(&chat, &id).ok().flatten();
        let raw = self.archive.raw(&chat, &id).ok().flatten();
        let whole = raw.and_then(|raw| wa::Message::decode_from_slice(&raw).ok());
        let Some((row, whole)) = row.zip(whole) else {
            return self.sorry("Could not change the caption", "The original message is not stored on this computer");
        };
        let said = Some(text.trim().to_owned()).filter(|text| !text.is_empty());
        let mut message = whole.base_message().clone();
        if let Some(image) = message.image_message.as_option_mut() {
            image.caption = said.clone();
        } else if let Some(video) = message.video_message.as_option_mut() {
            video.caption = said.clone();
        } else if let Some(document) = message.document_message.as_option_mut() {
            document.caption = said.clone();
        }
        let mut content = row.content;
        match &mut content {
            Content::Image { caption, .. } | Content::Video { caption, .. } | Content::Document { caption, .. } => {
                *caption = said;
            }
            _ => return,
        }
        let generation = self.begin_edit(&chat, &id);
        let session = self.account_session;
        let (commands, locale) = (self.commands.clone(), self.locale);
        tokio::spawn(async move {
            let sent = client.edit_message_raw(jid, id.clone(), message, whatsapp_rust::EditOptions::default()).await;
            let accepted = sent
                .map(|sent| {
                    let edit = sent.message_id.to_string();
                    let _ = commands.send(Command::EditSent { chat: chat.clone(), id: id.clone(), edit, session });
                    (content, Vec::new())
                })
                .map_err(|error| {
                    let what = crate::i18n::told(locale, "Could not change the caption");
                    format!("{what}: {}", failure_text(locale, &error.to_string()))
                });
            let _ = commands.send(Command::EditSettled { chat, id, generation, text, accepted });
        });
    }

    pub(super) fn hunt(&mut self, hunt: Hunt) {
        let me: Vec<String> = self.me_pn.iter().chain(&self.me_lid).cloned().collect();
        match self.archive.hunt(&hunt, &me, PAGE) {
            Ok(mut messages) => {
                for message in &mut messages {
                    self.polish(message);
                }
                self.tell(Tell::Found { hunt, messages });
            }
            Err(error) => self.sorry("Could not search", error),
        }
    }

    pub(super) fn report_to_admins(&mut self, chat: &str, messages: Vec<String>) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        self.in_background("Could not report to the admins", async move {
            client.groups().report_messages_to_admins(jid, &messages).await?;
            voice.done("Reported to the group admins");
            Ok::<_, whatsapp_rust::features::GroupError>(())
        });
    }

    /// Hands a text to WhatsApp for later. Accounts without that function get it sent by WhatsLight.
    pub(super) fn schedule(&mut self, chat: ChatId, text: String, at: i64) {
        let text = text.trim().to_owned();
        if text.is_empty() || !self.destination_writable(&chat) {
            return;
        }
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let (message, ..) = self.compose_text(text.clone(), None, &[], None);
        let local = client.generate_message_id().into_string();
        let voice = self.voice();
        tokio::spawn(async move {
            let mut waiting = Scheduled { chat, id: local, at, text, reveal: None };
            let planned = async {
                let mut prepared = client.scheduled().prepare(jid, message, at.max(0) as u64)?;
                let reveal = prepared.reveal_key_id().to_owned();
                Ok::<_, whatsapp_rust::features::ScheduledError>((prepared.publish().await?, reveal))
            };
            match planned.await {
                Ok((sent, reveal)) => {
                    waiting.id = sent.send.message_id.to_string();
                    waiting.reveal = Some(reveal);
                }
                Err(error) => log::info!("WhatsApp does not keep a scheduled message, WhatsLight will: {error}"),
            }
            voice.ask(Ask::ScheduledHere(Box::new(waiting)));
        });
    }

    pub(super) fn scheduled_here(&mut self, message: &Scheduled) {
        if let Err(error) = self.archive.put_scheduled(message) {
            return self.sorry("Could not schedule the message", error);
        }
        self.wait_for_scheduled();
        self.emit_scheduled();
    }

    pub(super) fn unschedule(&mut self, chat: ChatId, id: String) {
        let waiting = self.archive.scheduled().unwrap_or_default().into_iter().find(|one| one.chat == chat && one.id == id);
        let Some(waiting) = waiting else { return self.emit_scheduled() };
        let Some(reveal) = waiting.reveal else { return self.unscheduled_here(&chat, &id) };
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        let me = client.pn().map(|jid| jid.to_non_ad());
        self.in_background("Could not cancel the message", async move {
            let target = whatsapp_rust::MessageId::new(&id).map_err(|error| error.to_string())?;
            let author = me.filter(|_| jid.is_group());
            let target = whatsapp_rust::MessageRef::new(&jid, target, author.as_ref(), true).map_err(|error| error.to_string())?;
            client.scheduled().unschedule(&target, &reveal).await.map_err(|error| error.to_string())?;
            voice.ask(Ask::UnscheduledHere { chat, id });
            Ok::<_, String>(())
        });
    }

    pub(super) fn unscheduled_here(&mut self, chat: &str, id: &str) {
        let _ = self.archive.take_scheduled(chat, id);
        self.wait_for_scheduled();
        self.emit_scheduled();
    }

    pub(super) fn emit_scheduled(&self) {
        self.tell(Tell::Scheduled(self.archive.scheduled().unwrap_or_default()));
    }

    /// Wakes up for the next scheduled message.
    pub(super) fn wait_for_scheduled(&mut self) {
        if let Some(alarm) = self.more.alarm.take() {
            alarm.abort();
        }
        let next = self.archive.scheduled().unwrap_or_default().first().map(|next| next.at);
        let Some(next) = next else { return };
        let voice = self.voice();
        self.more.alarm = Some(tokio::spawn(async move {
            // In steps, so that a computer that slept does not stay late by as much
            while next > crate::util::now() {
                tokio::time::sleep(Duration::from_secs((next - crate::util::now()).clamp(1, 30) as u64)).await;
            }
            voice.ask(Ask::Due);
        }));
    }

    /// Sends what has reached its time, or shows it as sent if WhatsApp did that.
    pub(super) fn scheduled_due(&mut self) {
        let now = crate::util::now();
        if !self.privacy_ready || self.client.is_none() {
            return;
        }
        for waiting in self.archive.scheduled().unwrap_or_default().into_iter().filter(|one| one.at <= now) {
            let _ = self.archive.take_scheduled(&waiting.chat, &waiting.id);
            if waiting.reveal.is_none() {
                self.send_text(waiting.chat, waiting.text, None, Vec::new(), None);
            } else if self.archive.message(&waiting.chat, &waiting.id).ok().flatten().is_none() {
                let (message, content, _) = self.compose_text(waiting.text, None, &[], None);
                let row = Message {
                    id: waiting.id,
                    chat: waiting.chat,
                    sender: self.me(),
                    sender_name: None,
                    from_me: true,
                    timestamp: waiting.at,
                    content,
                    status: Delivery::Sent,
                    delivered_at: None,
                    read_at: None,
                    quoted: None,
                    reactions: Vec::new(),
                    history_order: None,
                    edited: false,
                    mentions: Vec::new(),
                    forwarded: false,
                    thumbnail: None,
                };
                self.store_message(row, Some(message.encode_to_vec()), None);
            }
        }
        self.wait_for_scheduled();
        self.emit_scheduled();
    }
}

pub(super) fn link_media(video: bool) -> whatsapp_rust::types::group_call::CallLinkMedia {
    use whatsapp_rust::types::group_call::CallLinkMedia;
    if video { CallLinkMedia::Video } else { CallLinkMedia::Audio }
}

/// The key that answers and votes are encrypted with.
fn secret() -> [u8; 32] {
    rand::random()
}

fn with_secret(secret: &[u8]) -> wa::Message {
    let mut context = wa::MessageContextInfo::default();
    context.message_secret = Some(secret.to_vec());
    let mut message = wa::Message::default();
    message.message_context_info = MessageField::some(context);
    message
}

/// A contact card as phones write it. `waid` lets the other side open a chat at once.
fn vcard(person: &Card) -> String {
    let name = person.name.replace(['\n', '\r'], " ").replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,");
    let digits: String = person.phone.chars().filter(char::is_ascii_digit).collect();
    let shown = crate::util::phone(&digits);
    format!("BEGIN:VCARD\nVERSION:3.0\nN:;{name};;;\nFN:{name}\nTEL;type=CELL;type=VOICE;waid={digits}:{shown}\nEND:VCARD")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_card_can_be_read_again() {
        let card = vcard(&Card { name: "Mia, Work".into(), phone: "+49 151 23456789".into() });
        assert!(card.contains("FN:Mia\\, Work\n"));
        assert!(card.contains("waid=4915123456789:"));
    }
}
