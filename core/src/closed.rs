//! Messages that arrived but cannot be read yet. This computer lacks their key then and asks the sender for it, so the
//! words mostly follow within seconds. A notification waits for them.

use std::time::{Duration, Instant};

use engine::model::{Content, Message, WAITING_FOR_MESSAGE};

use crate::app::App;
use crate::language::tr;

/// After this time a notification says that there is a message, even without its words.
const PATIENCE: Duration = Duration::from_secs(15);
/// Older ones are forgotten.
const MOST: usize = 200;

pub(crate) struct Closed {
    chat: String,
    message: Message,
    since: Instant,
    told: bool,
}

pub(crate) fn is_closed(message: &Message) -> bool {
    matches!(&message.content, Content::Unsupported { what } if what == WAITING_FOR_MESSAGE)
}

impl App {
    pub(crate) fn wait_for_words(&mut self, chat: &str, message: &Message) {
        if self.closed.len() >= MOST {
            self.closed.remove(0);
        }
        self.closed.push(Closed { chat: chat.to_owned(), message: message.clone(), since: Instant::now(), told: false });
    }

    /// What a message says now, whether somebody waited for it or not.
    pub(crate) fn words_came(&mut self, message: &Message) {
        if self.closed.is_empty() || is_closed(message) {
            return;
        }
        let Some(at) = self.closed.iter().position(|closed| closed.message.id == message.id) else { return };
        self.closed.remove(at);
        if !matches!(message.content, Content::Revoked) {
            let body = self.plain(message);
            self.notify_with(&message.chat, message, body);
        }
    }

    pub(crate) fn tick_closed(&mut self) {
        let mut late = Vec::new();
        for closed in self.closed.iter_mut().filter(|closed| !closed.told && closed.since.elapsed() >= PATIENCE) {
            closed.told = true;
            late.push((closed.chat.clone(), closed.message.clone()));
        }
        for (chat, message) in late {
            self.notify_with(&chat, &message, tr("New message").into());
        }
    }

    pub(crate) fn pause_closed(&self) -> Option<Duration> {
        self.closed.iter().filter(|closed| !closed.told).map(|closed| PATIENCE.saturating_sub(closed.since.elapsed())).min()
    }
}

#[cfg(test)]
mod tests {
    use engine::backend::Event;
    use engine::model::Delivery;
    use engine::util;

    use super::*;
    use crate::app::tests::{Tested, app};

    /// Another message in a chat with somebody, as the engine reports it.
    fn arrives(app: &mut Tested) -> Message {
        let chat = app.chats.iter_mut().find(|chat| !chat.is_group() && !chat.is_channel() && !chat.locked).unwrap();
        chat.unread += 1;
        (chat.archived, chat.muted_until) = (false, None);
        let chat = chat.id.clone();
        let message = Message {
            id: "closed".into(),
            chat: chat.clone(),
            sender: chat.clone(),
            sender_name: None,
            from_me: false,
            timestamp: util::now(),
            history_order: None,
            content: Content::Unsupported { what: WAITING_FOR_MESSAGE.into() },
            status: Delivery::None,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        };
        app.out.take();
        app.event(Event::Incoming { chat, message: Box::new(message.clone()), notify: true });
        message
    }

    fn told(app: &mut Tested) -> Vec<String> {
        let events = app.out.take().into_iter().filter(|event| event["event"] == "notify");
        events.map(|event| event["with"]["body"].as_str().unwrap_or_default().to_owned()).collect()
    }

    #[test]
    fn a_notification_waits_for_the_words() {
        let mut app = app();
        let mut message = arrives(&mut app);
        assert!(told(&mut app).is_empty() && app.pause_closed().is_some());

        message.content = Content::text("The train leaves at *eight*");
        let come = |message: &Message| Event::Messages {
            chat: message.chat.clone(),
            messages: vec![message.clone()],
            older: false,
            complete: false,
        };
        app.event(come(&message));
        assert_eq!(told(&mut app), ["The train leaves at eight"]);
        app.event(come(&message));
        assert!(told(&mut app).is_empty() && app.pause_closed().is_none());
    }

    #[test]
    fn a_message_that_stays_closed_is_announced_without_words() {
        let mut app = app();
        let message = arrives(&mut app);
        app.closed[0].since -= PATIENCE;
        app.tick_closed();
        assert_eq!(told(&mut app), ["New message"]);
        app.tick_closed();
        assert!(told(&mut app).is_empty() && app.pause_closed().is_none());

        // Deleted before anybody could read it
        let gone = Message { content: Content::Revoked, ..message };
        app.event(Event::MessageUpdated(Box::new(gone)));
        assert!(told(&mut app).is_empty() && app.closed.is_empty());
    }
}
