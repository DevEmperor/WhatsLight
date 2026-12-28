//! What messages carry beyond the content ZapFast reads from them: events, group invitations, products, planned
//! calls, and the rules of a poll.

use serde_json::{Value, json};

use super::*;
use crate::archive::EventAnswer;
use crate::more::Answer;

impl Worker {
    /// More about the messages that are just going to the window, by their ids.
    pub(in crate::backend::worker) fn details_of(&self, messages: &[Message]) -> Vec<(String, Value)> {
        messages.iter().filter_map(|message| Some((message.id.clone(), self.details(message)?))).collect()
    }

    fn details(&self, message: &Message) -> Option<Value> {
        let channel = message.chat.ends_with("@newsletter");
        let wanted = message.forwarded
            || channel
            || matches!(message.content, Content::Unsupported { .. } | Content::GroupInvitation { .. } | Content::Poll { .. });
        if !wanted {
            return None;
        }
        let mut found = serde_json::Map::new();
        if channel && let Ok(Some(post)) = self.archive.channel_post(&message.chat, &message.id) {
            found.insert("views".into(), json!(post.views));
            found.insert("reactions".into(), json!(post.reactions));
            found.insert("mine".into(), json!(post.mine));
            if let Content::Poll { options, .. } = &message.content {
                let count = |option: &String| {
                    let hash = channels::hexed(whatsapp_rust::wacore::poll::compute_option_hash(option).as_slice());
                    post.votes.iter().find(|(known, _)| *known == hash).map_or(0, |(_, count)| *count)
                };
                found.insert("votes".into(), json!(options.iter().map(count).collect::<Vec<_>>()));
                found.insert("vote".into(), json!(post.vote));
            }
        }
        let raw = self.archive.raw(&message.chat, &message.id).ok().flatten();
        if let Some(whole) = raw.and_then(|raw| wa::Message::decode_from_slice(&raw).ok()) {
            let base = whole.base_message();
            if message.forwarded && frequently_forwarded(base) {
                found.insert("often".into(), json!(true));
            }
            if let Some((kind, value)) = card(base) {
                found.insert(kind.into(), value);
            }
            if base.event_message.is_set() {
                self.add_answers(message, &mut found);
            }
        }
        (!found.is_empty()).then_some(Value::Object(found))
    }

    fn add_answers(&self, message: &Message, found: &mut serde_json::Map<String, Value>) {
        let answers = self.archive.event_answers(&message.chat, &message.id).unwrap_or_default();
        let me = self.me();
        let mine = answers.iter().find(|given| given.person == me).map(|given| (given.answer, given.guests));
        if let Some(Value::Object(event)) = found.get_mut("event") {
            event.insert("mine".into(), json!(mine.map(|(answer, _)| answer)));
            event.insert("my_guests".into(), json!(mine.map_or(0, |(_, guests)| guests)));
            event.insert(
                "answers".into(),
                answers
                    .iter()
                    .map(|given| json!({"id": given.person, "answer": given.answer, "guests": given.guests, "at": given.at}))
                    .collect(),
            );
        }
    }

    /// Takes the encrypted answer of somebody to an event. True if the message was one.
    pub(super) fn event_answer(&mut self, chat: &str, sender: &str, base: &wa::Message, info: &MessageInfo) -> bool {
        use wa::message::event_response_message::EventResponseType as Kind;
        let Some(sealed) = base.enc_event_response_message.as_option() else { return false };
        let Some(id) = sealed.event_creation_message_key.as_option().and_then(|key| key.id.clone()) else { return true };
        let secret = self.archive.raw(chat, &id).ok().flatten().and_then(|raw| message_secret_from_raw(&raw));
        let secret = secret.and_then(|secret| whatsapp_rust::MessageSecret::try_from(secret).ok());
        let event = self.archive.message(chat, &id).ok().flatten();
        let (Some(secret), Some(event), Some(payload), Some(iv)) =
            (secret, event, sealed.enc_payload.as_deref(), sealed.enc_iv.as_deref())
        else {
            log::debug!("an answer to an unknown event was dropped");
            return true;
        };
        let creators = self.both_addresses(self.archive.event_creator(chat, &id).ok().flatten().or(Some(event.sender)));
        let people = self.both_addresses(Some(info.source.sender.to_non_ad_string()));
        let opened = creators.iter().flat_map(|creator| people.iter().map(move |person| (creator, person))).find_map(
            |(creator, person)| {
                whatsapp_rust::wacore::event::decrypt_event_response_with_secret(
                    payload, iv, &secret, &id, creator, person,
                )
                .ok()
            },
        );
        let Some(opened) = opened else {
            log::warn!("an answer to an event could not be read");
            return true;
        };
        let answer = match opened.response {
            Some(Kind::GOING) => Answer::Going,
            Some(Kind::MAYBE) => Answer::Maybe,
            _ => Answer::NotGoing,
        };
        self.answered_here(
            chat,
            &id,
            EventAnswer {
                person: sender.to_owned(),
                answer,
                guests: opened.extra_guest_count.unwrap_or(0),
                at: opened.timestamp_ms.unwrap_or_else(|| info.timestamp.as_secs() * 1000),
            },
        );
        true
    }

    pub(super) fn answered_here(&mut self, chat: &str, id: &str, given: EventAnswer) {
        if let Err(error) = self.archive.put_event_answer(chat, id, &given) {
            log::warn!("could not store the answer to an event: {error}");
        }
        self.emit_message(chat, id);
    }

    /// The phone number and the private id of a person. Encrypted answers name one of the two.
    pub(super) fn both_addresses(&self, id: Option<String>) -> Vec<String> {
        let Some(jid) = id.as_deref().and_then(Self::jid_of) else { return Vec::new() };
        let mut found = vec![jid.to_non_ad_string()];
        found.extend(self.alt_jid(&jid).map(|other| other.to_non_ad_string()));
        found
    }
}

/// What a message shows as a card of its own.
fn card(base: &wa::Message) -> Option<(&'static str, Value)> {
    if let Some(event) = base.event_message.as_option() {
        let place = event.location.as_option();
        let address = place.and_then(|place| place.name.clone().or_else(|| place.address.clone()));
        return Some((
            "event",
            json!({
                "name": event.name,
                "text": event.description,
                "start": event.start_time,
                "end": event.end_time,
                "place": address,
                "link": event.join_link,
                "call": event.is_schedule_call.unwrap_or(false),
                "canceled": event.is_canceled.unwrap_or(false),
                "guests": event.extra_guests_allowed.unwrap_or(false),
            }),
        ));
    }
    if let Some(invite) = base.group_invite_message.as_option() {
        return Some((
            "invite",
            json!({
                "jid": invite.group_jid,
                "code": invite.invite_code,
                "expires": invite.invite_expiration,
                "name": invite.group_name,
                "text": invite.caption,
            }),
        ));
    }
    if let Some(invite) = base.newsletter_admin_invite_message.as_option() {
        return Some((
            "invite",
            json!({
                "jid": invite.newsletter_jid,
                "channel": true,
                "expires": invite.invite_expiration,
                "name": invite.newsletter_name,
                "text": invite.caption,
            }),
        ));
    }
    if let Some(call) = base.scheduled_call_creation_message.as_option() {
        use wa::message::scheduled_call_creation_message::CallType;
        return Some((
            "planned_call",
            json!({
                "at": call.scheduled_timestamp_ms.map(|at| at / 1000),
                "video": call.call_type == Some(CallType::VIDEO),
                "title": call.title,
            }),
        ));
    }
    if let Some(offer) = base.product_message.as_option() {
        let product = offer.product.as_option()?;
        return Some((
            "product",
            json!({
                "name": product.title,
                "text": product.description,
                "price": product.sale_price_amount1000.or(product.price_amount1000).map(|price| money(price, product.currency_code.as_deref())),
                "link": product.url,
                "seller": offer.business_owner_jid,
            }),
        ));
    }
    if let Some(order) = base.order_message.as_option() {
        return Some((
            "order",
            json!({
                "name": order.order_title,
                "text": order.message,
                "items": order.item_count,
                "price": order.total_amount1000.map(|total| money(total, order.total_currency_code.as_deref())),
                "seller": order.seller_jid,
            }),
        ));
    }
    let poll = polls::definition(base)?;
    let correct = poll.correct_answer.as_option().and_then(|answer| {
        poll.options.iter().position(|option| option.option_name.is_some() && option.option_name == answer.option_name)
    });
    let quiz = poll.poll_type == Some(wa::message::PollType::QUIZ);
    let hidden = poll.hide_participant_name.unwrap_or(false);
    (quiz || hidden || poll.end_time.is_some()).then(|| {
        let end = poll.end_time.map(|end| if end > 100_000_000_000 { end / 1000 } else { end });
        ("rules", json!({"quiz": quiz, "correct": correct, "end": end, "hidden": hidden}))
    })
}

/// An amount in thousandths, as "12.50 EUR".
fn money(thousandths: i64, currency: Option<&str>) -> String {
    let cents = thousandths / 10;
    format!("{}.{:02} {}", cents / 100, (cents % 100).abs(), currency.unwrap_or_default()).trim_end().to_owned()
}
