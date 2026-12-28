//! Reminders, tags, earlier versions and quiet reading in the demo.

use engine::archive::Starred;
use engine::more::{Ask, Mark, Portrait, Reminder, Tell, Version};

use super::*;

/// As in the engine: nobody still waits for an answer after so long.
const WAITING: i64 = 14 * 86_400;

#[derive(Default)]
pub(super) struct Keep {
    /// chat, message, when, whether it was shown
    reminders: Vec<(String, String, i64, bool)>,
    marks: Vec<Mark>,
    /// chat, message, tag
    marked: Vec<(String, String, String)>,
    versions: HashMap<String, Vec<Version>>,
    answered: HashMap<String, i64>,
    /// Chats that were read without a word to the others
    untold: Vec<String>,
    /// Deleted messages as they were before, and when they were deleted
    deleted: Vec<(i64, Message)>,
    /// Whose picture it was before
    portraits: Vec<(String, Portrait)>,
}

impl Demo {
    pub(super) fn begin_keep(&mut self) {
        let now = util::now();
        let mark = |id: &str, name: &str, colour: &str| Mark { id: id.into(), name: name.into(), colour: colour.into() };
        self.keep.marks = vec![mark("m1", "Trips", "teal"), mark("m2", "To pay", "orange")];
        for (chat, words, mark) in [
            (HIKE, "Perfect. I booked", "m1"),
            (HIKE, "Perfect. I booked", "m2"),
            (HIKE, "I'm in too", "m1"),
            (HARBOUR, "Hello! Yes, we do", "m1"),
        ] {
            if let Some(message) = self.said(chat, words) {
                self.keep.marked.push((chat.into(), message.id, mark.into()));
            }
        }
        let words = "Can you send me the address again? I'll come straight from work";
        if let Some(message) = self.said(EMMA, words) {
            let version = |at, text: &str| Version { at, text: text.into(), mentions: Vec::new() };
            let first = version(message.timestamp, "Can you send me the adress? I'll come from work");
            self.keep.versions.insert(message.id, vec![first, version(message.timestamp + 60, words)]);
        }
        if let Some(message) = self.said(FAMILY, "Dear all") {
            self.keep.reminders.push((FAMILY.into(), message.id, now + 26 * 3600, false));
        }
        let before = [(EMMA, "lake", 40), (EMMA, "cake", 170), (EMMA, "street", 420), (HIKE, "street", 95)];
        for (id, (person, name, days)) in (1..).zip(before) {
            if let Ok(picture) = std::fs::read(self.folder.join(format!("{name}.jpg"))) {
                self.keep.portraits.push((person.into(), Portrait { id, at: now - days * 86_400, picture }));
            }
        }
        let picture = Content::Image {
            caption: Some("Is this the right hall?".into()),
            media: media(self.folder.join("street.jpg"), "image/jpeg", (1200, 900)),
            motion: None,
        };
        for (chat, content) in [
            (EMMA, Content::text("Did I leave my umbrella at your place? Never mind, it was in my bag all along 🙈")),
            (CHOIR, picture),
        ] {
            let gone = |message: &&Message| matches!(message.content, Content::Revoked);
            if let Some(message) = self.messages.get(chat).and_then(|messages| messages.iter().find(gone)).cloned() {
                self.keep.deleted.push((message.timestamp + 60, Message { content, ..message }));
            }
        }
        // They were asked for before there was anything
        self.tell_reminders();
        self.tell_marks();
        self.tell_deleted();
    }

    fn tell_deleted(&mut self) {
        let list = self.keep.deleted.iter().map(|(at, message)| (message.chat.clone(), message.id.clone(), *at)).collect();
        self.later(20, Event::More(Tell::Deleted(list)));
    }

    fn tell_portraits(&mut self, person: String) {
        let of = self.keep.portraits.iter().filter(|(whose, _)| *whose == person);
        let list = of.map(|(_, portrait)| portrait.clone()).collect();
        self.later(20, Event::More(Tell::Portraits { person, list }));
    }

    /// The message that begins like this.
    fn said(&self, chat: &str, words: &str) -> Option<Message> {
        let says = |message: &&Message| matches!(&message.content, Content::Text { text, .. } if text.starts_with(words));
        self.messages.get(chat)?.iter().find(says).cloned()
    }

    /// Whoever wrote last waits for an answer, and in a group whoever named me since I wrote.
    pub(super) fn complete_chat(&self, chat: &mut Chat) {
        let from = self.keep.answered.get(&chat.id).copied().unwrap_or_default().max(util::now() - WAITING);
        let messages = self.messages.get(&chat.id).map(Vec::as_slice).unwrap_or_default();
        let answered = |message: &Message| message.from_me || message.reactions.iter().any(|one| one.from_me);
        chat.untold = self.keep.untold.contains(&chat.id);
        chat.unanswered = None;
        if chat.is_channel() {
            return;
        }
        let since = messages.iter().rposition(answered).map_or(0, |at| at + 1);
        let waiting = messages[since..].iter().rev().find(|message| {
            !matches!(message.content, Content::Revoked | Content::DisappearingTimer { .. })
                && (!chat.is_group() || message.mentions.iter().any(|mention| mention.id == ME))
        });
        chat.unanswered = waiting.filter(|message| message.timestamp > from).map(|message| (message.id.clone(), message.timestamp));
    }

    fn starred(&self, chat: &str, id: &str) -> Option<Message> {
        self.messages.get(chat)?.iter().find(|message| message.id == id).cloned()
    }

    fn tell_reminders(&mut self) {
        self.keep.reminders.sort_by_key(|(_, _, at, _)| *at);
        let list = self
            .keep
            .reminders
            .iter()
            .filter_map(|(chat, id, at, told)| {
                let message = self.starred(chat, id);
                let there = message.is_some() || id.is_empty();
                there.then(|| Reminder { chat: chat.clone(), message, at: *at, told: *told })
            })
            .collect();
        self.later(20, Event::More(Tell::Reminders(list)));
    }

    fn tell_marks(&mut self) {
        let (marks, marked) = (self.keep.marks.clone(), self.keep.marked.clone());
        self.later(20, Event::More(Tell::Marks { marks, marked }));
    }

    /// Keeps the words of a message before they change.
    pub(super) fn keep_version(&mut self, chat: &str, id: &str, text: &str) {
        let Some(message) = self.starred(chat, id) else { return };
        let (at, before) = (message.timestamp, match message.content {
            Content::Text { text, .. } => text,
            _ => return,
        });
        let versions = self.keep.versions.entry(id.to_owned()).or_default();
        if versions.is_empty() {
            versions.push(Version { at, text: before, mentions: Vec::new() });
        }
        versions.push(Version { at: util::now(), text: text.to_owned(), mentions: Vec::new() });
    }

    /// Returns the ask if it belongs somewhere else.
    pub(super) fn answer_keep(&mut self, ask: Ask) -> Option<Ask> {
        match ask {
            Ask::Remind { chat, id, at } => {
                self.keep.reminders.retain(|(there, known, _, _)| (there, known) != (&chat, &id));
                self.keep.reminders.push((chat, id, at, false));
                self.tell_reminders();
            }
            Ask::Reminded { chat, id } => {
                let of_it = |one: &&mut (String, String, i64, bool)| one.0 == chat && one.1 == id;
                for reminder in self.keep.reminders.iter_mut().filter(of_it) {
                    reminder.3 = true;
                }
                self.tell_reminders();
            }
            Ask::ForgetReminder { chat, id } => {
                self.keep.reminders.retain(|(there, known, _, _)| (there, known) != (&chat, &id));
                self.tell_reminders();
            }
            // Noah comes online a moment later
            Ask::WatchOnline { chat } if chat == NOAH => {
                self.later(4000, Event::Presence { id: chat, online: true, last_seen: None });
            }
            Ask::LoadReminders => self.tell_reminders(),
            Ask::SaveMark(mark) => {
                match self.keep.marks.iter_mut().find(|known| known.id == mark.id) {
                    Some(known) => *known = mark,
                    None => self.keep.marks.push(mark),
                }
                self.tell_marks();
            }
            Ask::DeleteMark { mark } => {
                self.keep.marks.retain(|known| known.id != mark);
                self.keep.marked.retain(|(_, _, known)| *known != mark);
                self.tell_marks();
            }
            Ask::MarkMessages { mark, messages, on } => {
                for (chat, id) in messages {
                    self.keep.marked.retain(|(_, known, one)| *known != id || *one != mark);
                    if on {
                        self.keep.marked.push((chat, id, mark.clone()));
                    }
                }
                self.tell_marks();
            }
            Ask::LoadMarks => self.tell_marks(),
            Ask::LoadMarkedWith { mark } => {
                let mut list: Vec<Starred> = self
                    .keep
                    .marked
                    .iter()
                    .filter(|(_, _, known)| *known == mark)
                    .filter_map(|(chat, id, _)| self.starred(chat, id))
                    .map(|message| Starred { starred_at: message.timestamp, message })
                    .collect();
                list.sort_by_key(|one| std::cmp::Reverse(one.starred_at));
                self.later(20, Event::More(Tell::MarkedWith { mark, list }));
            }
            Ask::LoadVersions { chat, id } => {
                let list = self.keep.versions.get(&id).cloned().unwrap_or_default();
                self.later(20, Event::More(Tell::Versions { chat, id, list }));
            }
            Ask::KeepDeleted { .. } => {}
            Ask::LoadDeleted => self.tell_deleted(),
            Ask::KeepPortraits { .. } => {}
            Ask::LoadPortraits { person } => self.tell_portraits(person),
            Ask::DeletePortrait { portrait } => {
                if let Some(at) = self.keep.portraits.iter().position(|(_, one)| one.id == portrait) {
                    let (person, _) = self.keep.portraits.remove(at);
                    self.tell_portraits(person);
                }
            }
            Ask::ShowDeleted { chat, id } => {
                let kept = self.keep.deleted.iter().map(|(_, message)| message);
                if let Some(message) = kept.filter(|message| message.chat == chat).find(|message| message.id == id).cloned() {
                    self.later(20, Event::More(Tell::ShowDeleted(Box::new(message))));
                }
            }
            Ask::NoAnswer { chat, through } => {
                self.keep.answered.insert(chat.clone(), through);
                self.change_chat(&chat, |_| {});
            }
            Ask::ReadQuietly { chat, noted } => {
                if noted && self.chat_mut(&chat).is_some_and(|known| known.unread > 0) {
                    self.keep.untold.push(chat.clone());
                }
                self.answer(Command::MarkRead { chat, receipts: false });
            }
            Ask::TellRead { chat } => {
                self.keep.untold.retain(|known| *known != chat);
                self.change_chat(&chat, |_| {});
            }
            ask => return Some(ask),
        }
        None
    }
}
