//! What we send waits a few seconds if somebody wants that, and can be taken back until then. It stands in the chat right
//! away. Nothing of it has reached the engine yet, so nobody else ever hears of what was taken back.

use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use engine::backend::Command;
use engine::model::{Content, Delivery, Message, Quoted, ReplyTarget};
use engine::more::Ask;
use engine::util;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::App;
use crate::language::{counted, say, tr};
use crate::requests::references;

/// More than the window offers makes no sense, a file somebody wrote by hand may still say so.
const MOST: u32 = 60;
/// So long a message stays in view after it has gone, unless the engine shows the real one before.
const FAREWELL: Duration = Duration::from_millis(1500);

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum HeldRequest {
    /// Takes a waiting message back, the last one of the open chat without an id
    Unsend { #[serde(default)] id: String },
    /// Sends a waiting message now, and those before it
    SendNow { id: String },
}

pub(crate) struct Held {
    pub chat: String,
    /// What waits. None once it is on its way
    command: Option<Command>,
    until: Instant,
    /// How it looks in the chat
    message: Message,
    /// For the window: a symbol before words that are not somebody's own, and when it goes in milliseconds since 1970
    symbol: &'static str,
    ends: u64,
    wait: u32,
}

impl App {
    /// Sends something to a chat, now or after the time to take it back.
    pub(crate) fn send_out(&mut self, chat: &str, command: Command) {
        let wait = self.settings.undo_send.min(MOST);
        // Without the chat in view nobody could take it back
        if wait == 0 || self.pane_of(chat).is_none() {
            self.sent(chat, false);
            return self.send(command);
        }
        let time = Duration::from_secs(wait.into());
        let ends = (SystemTime::now() + time).duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
        self.held_count += 1;
        let (symbol, text, mentions, quoting) = words(&command);
        let message = Message {
            id: format!("held {}", self.held_count),
            chat: chat.to_owned(),
            sender: self.me.clone().unwrap_or_default(),
            sender_name: None,
            from_me: true,
            timestamp: util::now(),
            history_order: None,
            content: Content::text(text),
            status: Delivery::Pending,
            delivered_at: None,
            read_at: None,
            quoted: quoting.and_then(|target| self.quoted(chat, target)),
            reactions: Vec::new(),
            edited: false,
            mentions: references(mentions),
            forwarded: false,
            thumbnail: None,
        };
        let held = Held { chat: chat.to_owned(), command: Some(command), until: Instant::now() + time, message, symbol, ends, wait };
        self.held.push(held);
        self.timeline_changed = true;
        self.tell_pane_of(chat, "held", &json!({ "chat": chat }));
    }

    fn quoted(&self, chat: &str, target: &ReplyTarget) -> Option<Quoted> {
        let message = self.conversations.get(target.source_chat(chat))?.get(&target.id)?;
        Some(Quoted {
            chat: target.chat.clone(),
            id: message.id.clone(),
            sender: message.sender.clone(),
            sender_name: message.sender_name.clone(),
            summary: message.summary(),
            labelled: Some(message.content.labelled()),
            mentions: message.mentions.clone(),
        })
    }

    pub(crate) fn held_request(&mut self, request: HeldRequest) {
        match request {
            HeldRequest::Unsend { id } => self.unsend(&id),
            HeldRequest::SendNow { id } => {
                let Some(at) = self.held.iter().position(|held| held.message.id == id) else { return };
                let chat = self.held[at].chat.clone();
                self.release(|place, held| place <= at && held.chat == chat);
            }
        }
    }

    fn unsend(&mut self, id: &str) {
        let open = self.open_chat.as_deref();
        let wanted = |held: &Held| if id.is_empty() { Some(held.chat.as_str()) == open } else { held.message.id == id };
        let Some(at) = self.held.iter().rposition(|held| held.command.is_some() && wanted(held)) else { return };
        let held = self.held.remove(at);
        self.timeline_changed = true;
        let chat = held.chat;
        match held.command {
            Some(Command::SendText { text, mentions, .. }) => {
                let known = references(&mentions);
                let words = engine::markup::name_mentions(&text, &self.mentions(&known));
                let shown = self.write_again(&chat, words);
                let people: Vec<Value> =
                    known.iter().map(|one| json!({ "id": one.id, "name": self.mention_name(&one.id) })).collect();
                let reply = held.message.quoted.as_ref().map(|quoted| self.quote_view(quoted));
                self.out.event("unsent", json!({ "chat": chat, "text": shown, "mentions": people, "reply": reply }));
            }
            Some(Command::More(Ask::PostToChannel { text, .. })) => {
                let shown = self.write_again(&chat, text);
                self.out.event("unsent", json!({ "chat": chat, "text": shown, "mentions": [], "reply": null }));
            }
            Some(Command::More(Ask::SendSet(set))) => {
                let paths: Vec<_> = set.files.iter().map(|file| &file.path).collect();
                let caption = set.files.first().and_then(|file| file.caption.clone()).unwrap_or_default();
                let view = json!({ "chat": chat, "paths": paths, "documents": set.documents, "caption": caption });
                self.out.event("files", view);
            }
            Some(Command::SendVoice { samples, .. }) => {
                self.voice.keep(samples);
                self.changes.side = true;
            }
            _ => self.toast(tr("Not sent")),
        }
    }

    /// Words that were taken back stand before those that were written since.
    fn write_again(&mut self, chat: &str, words: String) -> String {
        let draft = self.drafts.remove(chat).map_or(words.clone(), |draft| format!("{words}\n{draft}"));
        self.drafts.insert(chat.to_owned(), draft.clone());
        self.changes.chats = true;
        self.save_draft(chat);
        draft
    }

    /// Keeps what is not sent yet. Waiting words count as well, in case the computer goes off before their time is over.
    pub(crate) fn save_draft(&mut self, chat: &str) {
        let waiting = self.held.iter().filter(|held| held.chat == chat).filter_map(|held| match &held.command {
            Some(Command::SendText { text, .. } | Command::More(Ask::PostToChannel { text, .. })) => Some(text.as_str()),
            _ => None,
        });
        let words: Vec<&str> = waiting.chain(self.drafts.get(chat).map(String::as_str)).collect();
        self.send(Command::SaveDraft { chat: chat.to_owned(), text: words.join("\n") });
    }

    /// Lets go of the waiting messages that are meant, in the order they were written.
    fn release(&mut self, meant: impl Fn(usize, &Held) -> bool) {
        let mut gone = Vec::new();
        for (place, held) in self.held.iter_mut().enumerate() {
            if held.command.is_some() && meant(place, held) {
                held.until = Instant::now() + FAREWELL;
                gone.extend(held.command.take().map(|command| (held.chat.clone(), command)));
            }
        }
        for (chat, command) in gone {
            self.sent(&chat, true);
            self.send(command);
            self.save_draft(&chat);
            self.timeline_changed = true;
        }
    }

    /// Nothing waits any longer, for example because WhatsLight ends.
    pub(crate) fn release_all(&mut self) {
        self.release(|_, _| true);
    }

    pub(crate) fn tick_held(&mut self) {
        let now = Instant::now();
        let before = self.held.len();
        self.held.retain(|held| held.command.is_some() || held.until > now);
        self.timeline_changed |= self.held.len() != before;
        self.release(|_, held| held.until <= now);
    }

    pub(crate) fn pause_held(&self) -> Option<Duration> {
        self.held.iter().map(|held| held.until.saturating_duration_since(Instant::now())).min()
    }

    /// The engine shows a message of ours, so the one that stood in for it can go.
    pub(crate) fn arrived(&mut self, chat: &str, count: usize) {
        for _ in 0..count {
            let Some(at) = self.held.iter().position(|held| held.command.is_none() && held.chat == chat) else { return };
            self.held.remove(at);
            self.timeline_changed = true;
        }
    }

    pub(crate) fn held_in<'a>(&'a self, chat: &'a str) -> impl Iterator<Item = &'a Message> + 'a {
        self.held.iter().filter(move |held| held.chat == chat).map(|held| &held.message)
    }

    /// What the window has to know about a message that waits, or has only just gone.
    pub(crate) fn held_view(&self, id: &str) -> Option<Value> {
        let held = self.held.iter().find(|held| held.message.id == id)?;
        Some(json!({ "ends": if held.command.is_some() { held.ends } else { 0 }, "wait": held.wait, "symbol": held.symbol }))
    }
}

/// How something looks until it is sent: a symbol, words, who is mentioned in them, and what it answers.
fn words(command: &Command) -> (&'static str, String, &[String], Option<&ReplyTarget>) {
    match command {
        Command::SendText { text, mentions, quoting, .. } => ("", text.clone(), mentions, quoting.as_ref()),
        Command::SendVoice { samples, quoting, .. } => {
            let seconds = samples.len() as u64 / u64::from(engine::voice::RATE);
            let length = format!("{}:{:02}", seconds / 60, seconds % 60);
            ("mic-filled", say!("Voice message, {length}", length), &[], quoting.as_ref())
        }
        Command::SendSticker { quoting, .. } => ("sticker", tr("Sticker").into(), &[], quoting.as_ref()),
        Command::SendGif { quoting, .. } => ("gif", "GIF".into(), &[], quoting.as_ref()),
        Command::CreatePoll { draft, .. } => ("poll-filled", draft.question.clone(), &[], None),
        Command::SendLocation { .. } => ("location-filled", tr("Location").into(), &[], None),
        Command::More(ask) => match ask {
            Ask::PostToChannel { text, .. } => ("", text.clone(), &[], None),
            Ask::SendSet(set) => {
                let symbol = match set.files.first() {
                    Some(file) if !set.documents => kind(&file.path),
                    _ => "document-filled",
                };
                let what = match (set.files.as_slice(), symbol) {
                    ([_], "images-filled") => tr("Photo").to_owned(),
                    ([_], "video-filled") => tr("Video").to_owned(),
                    ([file], _) => file.path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                    (files, "images-filled") => counted(files.len() as u64, "1 photo", "{n} photos"),
                    (files, _) => counted(files.len() as u64, "1 file", "{n} files"),
                };
                let caption = set.files.first().and_then(|file| file.caption.as_deref());
                let mentions = set.files.first().map(|file| file.mentions.as_slice()).unwrap_or_default();
                let text = caption.map_or(what.clone(), |caption| format!("{what}\n{caption}"));
                (symbol, text, mentions, set.quoting.as_ref())
            }
            Ask::SendCards { people, .. } if people.len() > 1 => {
                ("person-filled", counted(people.len() as u64, "1 contact", "{n} contacts"), &[], None)
            }
            Ask::SendCards { .. } => ("person-filled", tr("Contact").into(), &[], None),
            Ask::SendPollWith { .. } => ("poll-filled", tr("Poll").into(), &[], None),
            Ask::SendEvent { .. } => ("", tr("Event").into(), &[], None),
            _ => ("location-filled", tr("Location").into(), &[], None),
        },
        _ => ("sticker", tr("Stickers").into(), &[], None),
    }
}

/// What a file is sent as, by its ending.
fn kind(path: &Path) -> &'static str {
    let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    match ending.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" => "images-filled",
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "3gp" => "video-filled",
        _ => "document-filled",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::more::{FileSet, SetFile};

    fn set(paths: &[&str], caption: Option<&str>, documents: bool) -> Command {
        let files = paths.iter().map(|path| SetFile { path: path.into(), ..SetFile::default() }).collect();
        let mut set = FileSet { chat: "a".into(), files, documents, view_once: false, quoting: None };
        set.files[0].caption = caption.map(str::to_owned);
        Command::More(Ask::SendSet(Box::new(set)))
    }

    #[test]
    fn what_waits_says_what_it_is() {
        for (command, symbol, text) in [
            (set(&["/a/b.JPG"], None, false), "images-filled", "Photo"),
            (set(&["/a/b.jpg"], Some("Look"), false), "images-filled", "Photo\nLook"),
            (set(&["/a/b.jpg"], None, true), "document-filled", "b.jpg"),
            (set(&["/a/b.jpg", "/a/c.png"], None, false), "images-filled", "2 photos"),
            (set(&["/a/b.mp4"], None, false), "video-filled", "Video"),
            (set(&["/a/plan.pdf", "/a/c.png"], None, false), "document-filled", "2 files"),
        ] {
            let (shown, words, ..) = super::words(&command);
            assert_eq!((shown, words.as_str()), (symbol, text));
        }
        let samples = vec![0.0; engine::voice::RATE as usize * 65];
        let voice = Command::SendVoice { chat: "a".into(), samples, view_once: false, quoting: None };
        assert_eq!(super::words(&voice).1, "Voice message, 1:05");
    }
}
