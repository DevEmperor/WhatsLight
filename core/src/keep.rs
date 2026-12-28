//! What somebody keeps about messages for themself: reminders, tags and earlier versions. And how much the others hear of
//! what is read here.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use engine::archive::Starred;
use engine::backend::Command;
use engine::model::{Chat, Content, Message};
use engine::more::{Ask, Mark, Portrait, Reminder, Tell, Version};
use engine::util;
use serde::Deserialize;
use serde_json::{Value, json};
use unicode_segmentation::UnicodeSegmentation;

use crate::app::App;
use crate::dates::moment;
use crate::names::LOCALE;

/// The next of the usual moments in a notification.
const LATER: i64 = 3600;
/// Texts with more words than this are shown without what is different in them.
const MOST_WORDS: usize = 1500;

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum KeepRequest {
    /// Reminds of a message at a moment, or no more. `chat` is needed for one that is not on the screen, and for a chat as
    /// a whole, which has no message
    Remind { #[serde(default)] message: String, #[serde(default)] chat: Option<String>, #[serde(default)] at: i64 },
    /// The same as a button of a notification
    RemindLater { #[serde(default)] message: String, chat: String },
    /// Tells once when a person is online, or does not any more
    TellOnline { chat: String, on: bool },
    /// Adds a tag, or changes the one with this id, and puts it on messages
    SaveMark { #[serde(default)] id: String, name: String, colour: String, #[serde(default)] messages: Vec<String> },
    DeleteMark { id: String },
    MarkMessages { id: String, messages: Vec<String>, on: bool },
    /// The page with starred messages shows these: "" for stars, "reminders", or the id of a tag
    ShowKept { kind: String },
    /// What a message said before
    Versions { message: String },
    /// Shows a deleted message as it was before, or hides it again
    ShowDeleted { message: String, on: bool },
    /// The profile pictures a person or group had before
    Portraits { person: String },
    DeletePortrait { id: i64 },
    /// A chat does not wait for an answer, or does again. All chats without one
    NoAnswer { #[serde(default)] chat: String, on: bool },
    /// Opens a chat without a word to the others, it stays unread
    Peek { chat: String, #[serde(default)] message: Option<String> },
    /// The open chat was only looked at and is read for real now
    StopPeeking,
    /// Tells the others what was read quietly
    TellRead { chat: String },
    /// Reacts to a message with the emoji of its notification, which is an answer too
    QuickReaction { chat: String, message: String },
}

#[derive(Default)]
pub(crate) struct Keep {
    pub reminders: Vec<Reminder>,
    pub marks: Vec<Mark>,
    /// The tags of messages: {chat: {message: [tag]}}
    pub marked: HashMap<String, HashMap<String, Vec<String>>>,
    /// As in [`KeepRequest::ShowKept`]
    pub kind: String,
    /// The messages with the tag that is shown
    pub with_mark: Vec<Starred>,
    /// The open chat is only looked at
    pub peeking: bool,
    /// Deleted messages that can be shown, and when they were deleted: {chat: {message: time}}
    pub deleted: HashMap<String, HashMap<String, i64>>,
    /// Who is to be told about once they are online. It is written down nowhere
    pub awaited: HashSet<String>,
}

impl Keep {
    fn reminder(&self, message: &Message) -> Option<&Reminder> {
        self.reminders
            .iter()
            .find(|one| one.chat == message.chat && one.message.as_ref().is_some_and(|known| known.id == message.id))
    }

    /// The tags of a message in the order of all tags.
    pub fn marks_of(&self, message: &Message) -> Vec<&Mark> {
        match self.marked.get(&message.chat).and_then(|chat| chat.get(&message.id)) {
            Some(ids) => self.marks.iter().filter(|mark| ids.contains(&mark.id)).collect(),
            None => Vec::new(),
        }
    }

    /// How long nothing is due.
    pub fn pause(&self) -> Option<Duration> {
        let next = self.reminders.iter().filter(|one| !one.told).map(|one| one.at).min()?;
        Some(Duration::from_secs((next - util::now()).max(0) as u64))
    }

    /// Whether anything here belongs to a message, or to any of a chat.
    fn knows(&self, chat: &str, id: Option<&str>) -> bool {
        self.reminders
            .iter()
            .any(|one| one.chat == chat && id.is_none_or(|id| one.message.as_ref().is_some_and(|known| known.id == id)))
            || self.marked.get(chat).is_some_and(|known| id.is_none_or(|id| known.contains_key(id)))
    }
}

/// An id no other computer comes up with. Backups go from one to another.
fn new_id() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    format!("{:x}", now.as_nanos())
}

/// A version of a text in pieces: what stayed as it was, what is "new" in it, and what is "gone" from the one before.
fn difference(before: &str, after: &str) -> Vec<(&'static str, String)> {
    let (old, new): (Vec<&str>, Vec<&str>) = (before.split_word_bounds().collect(), after.split_word_bounds().collect());
    if before == after || old.len() > MOST_WORDS || new.len() > MOST_WORDS {
        return vec![("", after.to_owned())];
    }
    // How many words are the same from here on, for every pair of places
    let mut same = vec![vec![0_u16; new.len() + 1]; old.len() + 1];
    for from in (0..old.len()).rev() {
        for to in (0..new.len()).rev() {
            same[from][to] = if old[from] == new[to] {
                same[from + 1][to + 1] + 1
            } else {
                same[from + 1][to].max(same[from][to + 1])
            };
        }
    }
    let mut pieces: Vec<(&'static str, String)> = Vec::new();
    let mut add = |kind: &'static str, word: &str| match pieces.last_mut() {
        Some((last, text)) if *last == kind => text.push_str(word),
        _ => pieces.push((kind, word.to_owned())),
    };
    let (mut from, mut to) = (0, 0);
    while from < old.len() || to < new.len() {
        if from < old.len() && to < new.len() && old[from] == new[to] {
            add("", old[from]);
            (from, to) = (from + 1, to + 1);
        } else if from < old.len() && (to == new.len() || same[from + 1][to] >= same[from][to + 1]) {
            add("gone", old[from]);
            from += 1;
        } else {
            add("new", new[to]);
            to += 1;
        }
    }
    joined(pieces)
}

/// A single space that stayed between two changed words would tear one change into many.
fn joined(pieces: Vec<(&'static str, String)>) -> Vec<(&'static str, String)> {
    let mut result: Vec<(&'static str, String)> = Vec::new();
    let (mut gone, mut new) = (String::new(), String::new());
    let last = pieces.len();
    let settle = |gone: &mut String, new: &mut String, result: &mut Vec<(&'static str, String)>| {
        for (kind, text) in [("gone", std::mem::take(gone)), ("new", std::mem::take(new))] {
            if !text.is_empty() {
                result.push((kind, text));
            }
        }
    };
    for (index, (kind, text)) in pieces.iter().enumerate() {
        match *kind {
            "gone" => gone.push_str(text),
            "new" => new.push_str(text),
            _ if text.trim().is_empty() && index > 0 && index + 1 < last && !(gone.is_empty() && new.is_empty()) => {
                gone.push_str(text);
                new.push_str(text);
            }
            _ => {
                settle(&mut gone, &mut new, &mut result);
                result.push(("", text.clone()));
            }
        }
    }
    settle(&mut gone, &mut new, &mut result);
    result
}

impl App {
    pub(crate) fn keep_request(&mut self, request: KeepRequest) {
        match request {
            KeepRequest::Remind { message, chat, at } => {
                let Some(chat) = chat.or_else(|| self.chat_of(&message)) else { return };
                self.close_reminder(&chat, &message);
                if at > 0 {
                    let words = moment(at);
                    self.toast(format!("Reminder set for {}", words.replace("Today", "today").replace("Tomorrow", "tomorrow")));
                    self.ask(Ask::Remind { chat, id: message, at });
                } else {
                    self.ask(Ask::ForgetReminder { chat, id: message });
                }
            }
            KeepRequest::RemindLater { message, chat } => {
                self.ask(Ask::Remind { chat, id: message, at: util::now() + LATER });
            }
            KeepRequest::TellOnline { chat, on } => self.await_online(chat, on),
            KeepRequest::SaveMark { id, name, colour, messages } => {
                let name = name.trim().to_owned();
                let twin = |mark: &&Mark| mark.id != id && mark.name.to_lowercase() == name.to_lowercase();
                if name.is_empty() {
                    return;
                }
                // The same name again means the tag that is there already
                let id = match self.keep.marks.iter().find(twin) {
                    Some(twin) if id.is_empty() => twin.id.clone(),
                    Some(_) => return self.fail("There is already a tag with this name"),
                    None => {
                        let id = if id.is_empty() { new_id() } else { id };
                        self.ask(Ask::SaveMark(Mark { id: id.clone(), name, colour }));
                        id
                    }
                };
                self.mark_messages(id, messages, true);
            }
            KeepRequest::DeleteMark { id } => {
                if self.keep.kind == id {
                    self.show_kept(String::new());
                }
                self.ask(Ask::DeleteMark { mark: id });
            }
            KeepRequest::MarkMessages { id, messages, on } => self.mark_messages(id, messages, on),
            KeepRequest::ShowKept { kind } => self.show_kept(kind),
            KeepRequest::Versions { message } => {
                let Some(chat) = self.chat_of(&message) else { return };
                self.ask(Ask::LoadVersions { chat, id: message });
            }
            KeepRequest::Portraits { person } => self.ask(Ask::LoadPortraits { person }),
            KeepRequest::DeletePortrait { id } => self.ask(Ask::DeletePortrait { portrait: id }),
            KeepRequest::ShowDeleted { message, on } => {
                let Some(chat) = self.chat_of(&message) else { return };
                if on {
                    return self.ask(Ask::ShowDeleted { chat, id: message });
                }
                self.voice_lost(&message);
                let Some(conversation) = self.conversations.get_mut(&chat) else { return };
                if conversation.shown.remove(&message)
                    && let Some(known) = conversation.get_mut(&message)
                {
                    known.content = Content::Revoked;
                    known.thumbnail = None;
                    known.mentions.clear();
                    known.edited = false;
                }
                self.timeline_changed = true;
            }
            KeepRequest::NoAnswer { chat, on } => {
                let waiting: Vec<(String, i64)> = self
                    .chats
                    .iter()
                    .filter(|known| if chat.is_empty() { self.waits(known) } else { known.id == chat })
                    .map(|known| {
                        let last = known.unanswered.as_ref().map_or(known.last_activity, |(_, at)| *at);
                        (known.id.clone(), last.max(known.last_activity))
                    })
                    .collect();
                for (id, through) in &waiting {
                    if on {
                        self.expect(id, |chat| chat.unanswered = None);
                    }
                    self.ask(Ask::NoAnswer { chat: id.clone(), through: if on { *through } else { 0 } });
                }
                if on && !chat.is_empty() {
                    self.toast_back("No answer needed", json!({ "do": "no_answer", "chat": chat, "on": false }));
                }
            }
            KeepRequest::Peek { chat, message } => {
                self.open_chat_as(chat, message, true);
            }
            KeepRequest::StopPeeking => {
                if let Some(chat) = self.open_chat.clone().filter(|_| self.keep.peeking) {
                    self.keep.peeking = false;
                    self.read_if_seen(&chat);
                    self.changes.side = true;
                }
            }
            KeepRequest::TellRead { chat } => {
                self.tell_read(&chat);
                self.toast("Read receipt sent");
            }
            KeepRequest::QuickReaction { chat, message } => {
                let emoji = self.settings.quick_reaction.clone();
                if emoji.is_empty() {
                    return;
                }
                self.answered(&chat);
                self.send(Command::React { chat: chat.clone(), message, emoji });
                self.mark_read(&chat);
            }
        }
    }

    fn mark_messages(&mut self, mark: String, messages: Vec<String>, on: bool) {
        let messages: Vec<(String, String)> =
            messages.into_iter().filter_map(|id| Some((self.chat_of(&id)?, id))).collect();
        if !messages.is_empty() {
            self.ask(Ask::MarkMessages { mark, messages, on });
        }
    }

    fn show_kept(&mut self, kind: String) {
        self.keep.kind = kind;
        self.load_kept();
        self.changes.side = true;
    }

    fn load_kept(&mut self) {
        match self.keep.kind.as_str() {
            "" => self.send(Command::LoadStarred),
            "reminders" => {}
            mark => {
                let mark = mark.to_owned();
                self.ask(Ask::LoadMarkedWith { mark });
            }
        }
    }

    pub(crate) fn kept(&mut self, tell: Tell) {
        self.changes.side = true;
        match tell {
            Tell::Reminders(list) => {
                self.keep.reminders = list;
                self.timeline_changed = true;
                self.changes.chats = true;
            }
            Tell::Marks { marks, marked } => {
                self.keep.marks = marks;
                self.keep.marked.clear();
                for (chat, message, mark) in marked {
                    self.keep.marked.entry(chat).or_default().entry(message).or_default().push(mark);
                }
                self.timeline_changed = true;
                if self.page == "starred" {
                    self.load_kept();
                }
            }
            Tell::MarkedWith { mark, list } if mark == self.keep.kind => self.keep.with_mark = list,
            Tell::Versions { id, list, .. } => self.tell_versions(&id, &list),
            Tell::Deleted(list) => {
                self.keep.deleted.clear();
                for (chat, message, at) in list {
                    self.keep.deleted.entry(chat).or_default().insert(message, at);
                }
                self.timeline_changed = true;
            }
            Tell::Portraits { person, list } => self.tell_portraits(&person, &list),
            Tell::ShowDeleted(message) => {
                let Some(conversation) = self.conversations.get_mut(&message.chat) else { return };
                if let Some(known) = conversation.get_mut(&message.id) {
                    let id = message.id.clone();
                    *known = *message;
                    conversation.shown.insert(id);
                    self.timeline_changed = true;
                }
            }
            _ => {}
        }
    }

    fn tell_versions(&mut self, message: &str, list: &[Version]) {
        let texts: Vec<String> =
            list.iter().map(|one| engine::markup::name_mentions(&one.text, &self.mentions(&one.mentions))).collect();
        let versions: Vec<Value> = list
            .iter()
            .enumerate()
            .map(|(index, one)| {
                let words = match index.checked_sub(1) {
                    Some(before) => difference(&texts[before], &texts[index]),
                    None => vec![("", texts[index].clone())],
                };
                json!({ "time": if one.at > 0 { util::moment_stamp(LOCALE, one.at) } else { String::new() }, "words": words })
            })
            .collect();
        self.out.event("versions", json!({ "message": message, "versions": versions }));
    }

    fn tell_portraits(&mut self, person: &str, list: &[Portrait]) {
        let today = util::today();
        let list: Vec<Value> = list
            .iter()
            .map(|one| {
                let until = match util::day_key(one.at) {
                    Some(day) if day == today => "Until today".to_owned(),
                    Some(day) if Some(day) == today.yesterday().ok() => "Until yesterday".to_owned(),
                    Some(day) => format!("Until {}", util::short_date(LOCALE, day)),
                    None => String::new(),
                };
                json!({
                    "portrait": one.id,
                    "thumbnail": crate::pictures::keep(&format!("portrait {}", one.id), &one.picture),
                    "time": until,
                })
            })
            .collect();
        self.out.event("portraits", json!({ "person": person, "list": list }));
    }

    /// Something of a chat is gone, maybe with a reminder or a tag on it.
    pub(crate) fn kept_gone(&mut self, chat: &str, id: Option<&str>) {
        if self.keep.knows(chat, id) {
            self.ask(Ask::LoadReminders);
            self.ask(Ask::LoadMarks);
        }
    }

    /// Reminds of the messages whose time has come. It waits while nobody wants to be disturbed.
    pub(crate) fn tick_keep(&mut self) {
        let now = util::now();
        if self.quiet_now() {
            return;
        }
        let due: Vec<Reminder> = self
            .keep
            .reminders
            .iter_mut()
            .filter(|one| !one.told && one.at <= now)
            .map(|one| {
                one.told = true;
                one.clone()
            })
            .collect();
        for Reminder { chat, message, .. } in due {
            self.announce_reminder(&chat, message.as_ref());
            self.ask(Ask::Reminded { chat, id: message.map(|message| message.id).unwrap_or_default() });
            self.changes.chats = true;
            self.changes.side = true;
            self.timeline_changed = true;
        }
    }

    /// Without a message it is about the chat as a whole.
    fn announce_reminder(&mut self, chat: &str, message: Option<&Message>) {
        let Some(chat) = self.chat(chat) else { return };
        let hidden = !self.settings.previews || self.locks.app || chat.locked;
        let body = match message {
            None => "You wanted to come back to this chat".to_owned(),
            Some(message) if message.from_me => format!("You: {}", self.plain(message)),
            Some(message) if chat.is_group() => {
                format!("{}: {}", self.short(&message.sender, message.sender_name.as_deref()), self.plain(message))
            }
            Some(message) => self.plain(message),
        };
        let id = message.map(|message| message.id.as_str()).unwrap_or_default();
        let title = self.title(chat);
        let picture = self.dirs.avatar_file(&chat.id, false);
        let picture = picture.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(picture);
        let tone = self.settings.tones.get(&chat.id).unwrap_or(&self.settings.message_tone);
        let data = json!({
            "chat": chat.id, "message": id, "about": about(&chat.id, id), "stays": true,
            "title": if hidden { "Reminder".to_owned() } else { format!("Reminder: {title}") },
            "body": if !hidden { body } else if id.is_empty() { "A chat waits for you".into() } else { "A message waits for you".into() },
            "picture": picture.filter(|_| !hidden),
            "tone": tone,
            "buttons": [{ "name": "reminder_done", "text": "Done" }, { "name": "reminder_later", "text": "In an hour" }],
        });
        self.out.event("notify", data);
    }

    fn close_reminder(&mut self, chat: &str, message: &str) {
        self.out.event("notify_close", json!({ "chat": about(chat, message) }));
    }

    /// The other messages somebody keeps, besides the starred ones.
    pub(crate) fn kept_messages(&self) -> impl Iterator<Item = &Message> {
        let marked = self.keep.with_mark.iter().map(|one| &one.message);
        self.keep.reminders.iter().filter_map(|one| one.message.as_ref()).chain(marked)
    }

    /// A message has a clock while a reminder waits, and its tags.
    pub(crate) fn kept_view(&self, message: &Message) -> (Option<Value>, Vec<&Mark>) {
        let now = util::now();
        let reminder = self.keep.reminder(message).map(|one| {
            json!({ "at": one.at, "time": moment(one.at), "due": one.at <= now })
        });
        (reminder, self.keep.marks_of(message))
    }

    /// Whether a message is a deleted one that is shown as it was before.
    pub(crate) fn is_shown_deleted(&self, message: &Message) -> bool {
        self.conversations.get(&message.chat).is_some_and(|known| known.shown.contains(&message.id))
    }

    /// When a message was deleted and whether it is shown, if it can be.
    pub(crate) fn deleted_view(&self, message: &Message) -> Option<Value> {
        let at = *self.keep.deleted.get(&message.chat)?.get(&message.id)?;
        let shown = self.is_shown_deleted(message);
        if !shown && !matches!(message.content, Content::Revoked) {
            return None;
        }
        let time = if at > 0 { util::moment_stamp(LOCALE, at) } else { String::new() };
        Some(json!({ "shown": shown, "time": time }))
    }

    /// The next reminder in a chat: its time in words, and whether that has come.
    pub(crate) fn reminder_in(&self, chat: &str) -> Option<(String, bool)> {
        let next = self.keep.reminders.iter().filter(|one| one.chat == chat).min_by_key(|one| one.at)?;
        Some((moment(next.at), next.at <= util::now()))
    }

    /// Whoever opens a chat they wanted to come back to has done so.
    pub(crate) fn came_back(&mut self, chat: &str) {
        let due = |one: &Reminder| one.chat == chat && one.message.is_none() && one.at <= util::now();
        if self.keep.reminders.iter().any(due) {
            self.close_reminder(chat, "");
            self.ask(Ask::ForgetReminder { chat: chat.to_owned(), id: String::new() });
        }
    }

    /// The reminder of a chat as a whole.
    pub(crate) fn reminder_of_chat(&self, chat: &str) -> Option<Value> {
        let one = self.keep.reminders.iter().find(|one| one.chat == chat && one.message.is_none())?;
        Some(json!({ "at": one.at, "time": moment(one.at), "due": one.at <= util::now() }))
    }

    pub(crate) fn keep_view(&self) -> Value {
        let now = util::now();
        let open = |chat: &str| self.chat(chat).is_some_and(|chat| self.may_show(chat.locked));
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for id in self.keep.marked.values().flat_map(HashMap::values).flatten() {
            *counts.entry(id).or_default() += 1;
        }
        let marks: Vec<Value> = self
            .keep
            .marks
            .iter()
            .map(|mark| {
                let count = counts.get(mark.id.as_str()).copied().unwrap_or_default();
                json!({ "id": mark.id, "name": mark.name, "colour": mark.colour, "count": count })
            })
            .collect();
        let reminders: Vec<&Reminder> = self.keep.reminders.iter().filter(|one| open(&one.chat)).collect();
        json!({
            "marks": marks, "kind": self.keep.kind, "reminders": reminders.len(),
            "due": reminders.iter().filter(|one| one.at <= now).count(),
        })
    }

    /// Whether somebody in this chat waits for an answer of ours.
    pub(crate) fn waits(&self, chat: &Chat) -> bool {
        chat.unanswered.is_some()
            && !chat.archived
            && !chat.locked
            && !chat.left
            && !chat.is_channel()
            && !self.is_me(&chat.id)
            && !self.blocklist.contains(&chat.id)
    }

    fn receipts_of(&self, chat: &str) -> &str {
        self.settings.receipts_for.get(chat).unwrap_or(&self.settings.receipts)
    }

    /// Whether the others do not hear that we read a chat by opening it, but with an answer or never. The account still
    /// has receipts turned on, so WhatsApp keeps telling us when they read ours.
    fn reads_quietly(&self, chat: &str) -> bool {
        matches!(self.receipts_of(chat), "answered" | "never") && !chat.ends_with("@newsletter")
    }

    /// Marks a chat as read, with or without a word to the others.
    pub(crate) fn send_read(&mut self, chat: &str) {
        if self.reads_quietly(chat) {
            // What nobody shall hear of is not told later either, when the setting has changed
            let noted = self.receipts_of(chat) != "never";
            self.ask(Ask::ReadQuietly { chat: chat.to_owned(), noted });
        } else {
            self.send(Command::MarkRead { chat: chat.to_owned(), receipts: true });
        }
    }

    /// Somebody hears that we listened to their voice message only if they also hear that we read it.
    pub(crate) fn may_tell_played(&self, chat: &str) -> bool {
        self.settings.played_receipts && !self.peeks(chat) && !self.reads_quietly(chat)
    }

    fn tell_read(&mut self, chat: &str) {
        self.expect(chat, |chat| chat.untold = false);
        self.changes.side = true;
        self.ask(Ask::TellRead { chat: chat.to_owned() });
    }

    /// Who gets an answer may know that we have read everything before it, unless they never shall.
    pub(crate) fn answered(&mut self, chat: &str) {
        let peeked = self.in_pane_of(chat, |app| std::mem::take(&mut app.keep.peeking)).unwrap_or_default();
        let Some(known) = self.chat(chat) else { return };
        let (untold, unread) = (known.untold, known.looks_unread());
        if self.receipts_of(chat) == "never" {
            if unread {
                self.forget_unread(chat);
                self.send_read(chat);
            }
            self.changes.side |= peeked;
            return;
        }
        if unread && (peeked || self.reads_quietly(chat)) {
            self.forget_unread(chat);
            self.send(Command::MarkRead { chat: chat.to_owned(), receipts: true });
        }
        if untold {
            self.tell_read(chat);
        }
        self.changes.side |= peeked;
    }

    /// Whether others see that we are here.
    pub(crate) fn tell_online(&mut self) {
        let online = self.in_use() && self.settings.appear_online;
        self.send(Command::SetOnline(online));
        // WhatsApp said nothing about them in the meantime
        if online {
            for chat in self.keep.awaited.iter().cloned().collect::<Vec<_>>() {
                self.ask(Ask::WatchOnline { chat });
            }
        }
    }

    /// Whether it can be told when somebody is online. Groups, channels and bots never are.
    pub(crate) fn can_await(&self, chat: &Chat) -> bool {
        !chat.is_group()
            && !chat.is_channel()
            && !self.is_me(&chat.id)
            && !engine::model::is_bot(&chat.id)
            && !self.blocklist.contains(&chat.id)
    }

    fn await_online(&mut self, chat: String, on: bool) {
        self.changes.side = true;
        if !on {
            self.keep.awaited.remove(&chat);
            return;
        }
        if !self.chat(&chat).is_some_and(|known| self.can_await(known)) {
            return;
        }
        if !self.settings.appear_online {
            return self.fail("WhatsApp only tells who is online while \"Appear online\" is turned on in the privacy settings");
        }
        let name = self.title_of(&chat);
        // What stands above the open chat is true right now
        if self.pane_of(&chat).is_some() && self.presence.get(&chat).is_some_and(|known| known.online) {
            return self.toast(format!("{name} is online right now"));
        }
        self.keep.awaited.insert(chat.clone());
        self.toast(format!("You will hear once when {name} is online"));
        self.ask(Ask::WatchOnline { chat });
    }

    /// Somebody is online: told once, and then forgotten. Whoever does not want to be disturbed hears of the next time.
    pub(crate) fn now_online(&mut self, id: &str) {
        if self.quiet_now() || !self.keep.awaited.remove(id) {
            return;
        }
        self.changes.side = true;
        let Some(chat) = self.chat(id) else { return };
        let hidden = !self.settings.previews || self.locks.app || chat.locked;
        let picture = self.dirs.avatar_file(id, false);
        let picture = picture.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(picture);
        let data = json!({
            "chat": id, "message": "", "about": format!("online {id}"),
            "title": if hidden { "WhatsLight".to_owned() } else { self.title(chat) },
            "body": if hidden { "Somebody is online now" } else { "Online now" },
            "picture": picture.filter(|_| !hidden),
            "tone": self.settings.tones.get(id).unwrap_or(&self.settings.message_tone),
            "reply": !hidden && chat.can_send(),
        });
        self.out.event("notify", data);
    }
}

/// The name of a reminder's notification. That of a whole chat has no message.
fn about(chat: &str, message: &str) -> String {
    format!("reminder {}", if message.is_empty() { chat } else { message })
}

/// Whether a message can have a reminder and tags.
pub(crate) fn can_keep(message: &Message) -> bool {
    message.known_to_phone()
        && !matches!(message.content, Content::Revoked | Content::Call { .. } | Content::DisappearingTimer { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(before: &str, after: &str) -> String {
        difference(before, after)
            .into_iter()
            .map(|(kind, text)| match kind {
                "gone" => format!("[-{text}]"),
                "new" => format!("[+{text}]"),
                _ => text,
            })
            .collect()
    }

    #[test]
    fn a_changed_word_is_found_in_its_sentence() {
        assert_eq!(words("See you at six", "See you at seven"), "See you at [-six][+seven]");
        assert_eq!(words("See you", "See you there"), "See you[+ there]");
        assert_eq!(words("Not now", "now"), "[-Not ]now");
        assert_eq!(words("same", "same"), "same");
    }

    #[test]
    fn a_new_sentence_is_one_change() {
        assert_eq!(words("I come today", "We went home"), "[-I come today][+We went home]");
    }

    #[test]
    fn emoji_and_umlauts_stay_whole() {
        assert_eq!(words("Grüße 👋🏽", "Grüße 👋"), "Grüße [-👋🏽][+👋]");
    }

    #[test]
    fn very_long_texts_are_shown_as_they_are() {
        let long = "word ".repeat(2000);
        assert_eq!(difference(&long, "short"), [("", "short".to_owned())]);
    }
}
