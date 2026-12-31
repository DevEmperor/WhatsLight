//! The messages of the open chat as the window draws them: one row per bubble, with days, the unread divider and
//! notices in between.

use engine::app::PAGE;
use engine::backend::{Command, LinkStatus};
use engine::model::{
    CallStatus, Content, Delivery, InteractiveAction, InteractiveCard, Media, MediaState, Message, OnceMedia,
    PollState, PollVoter, Quoted, phone_of,
};
use engine::more::{Ask, Notice};
use engine::util;
use serde::Serialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::app::App;
use crate::chats::{status, symbol};
use crate::keep::can_keep;
use crate::language::{counted, locale, say, tr, tr_in};
use crate::names::colour;
use crate::numbers::{self, decimal};
use crate::output::Line;
use crate::pictures;
use crate::text::{Styled, emoji_only, one_line, styled};

/// Pictures in a row become one album from this number on, even if the sender's app did not say so.
const LOOSE_ALBUM: usize = 4;
const LOOSE_ALBUM_PAUSE: i64 = 120;
/// So many closed chats can be opened again without a look into the archive, which takes a moment longer.
const READY: usize = 12;

#[derive(Default)]
pub(crate) struct Conversation {
    pub messages: Vec<Message>,
    pub requested: bool,
    pub loading_older: bool,
    /// The archive has nothing older
    pub complete: bool,
    pub fetching_phone: bool,
    pub phone_exhausted: bool,
    phone_delivered: bool,
    phone_misses: u32,
    phone_answered: Option<Instant>,
    /// Deleted messages that are shown as they were before
    pub shown: std::collections::HashSet<String>,
    /// When somebody last looked at it
    left: Option<Instant>,
}

impl Conversation {
    /// A deleted message that is shown stays as it is, although its deletion arrives once more.
    pub fn keeps(&self, fresh: &Message) -> bool {
        matches!(fresh.content, Content::Revoked) && self.shown.contains(&fresh.id)
    }

    /// Number of messages from `index` on that belong into one album. What was deleted stands alone.
    fn album_from(&self, messages: &[Message], index: usize) -> usize {
        let rest = &messages[index..];
        let deleted = |message: &Message| self.shown.contains(&message.id);
        let end = if self.shown.is_empty() { None } else { rest.iter().position(deleted) };
        album_length(&rest[..end.unwrap_or(rest.len())]).max(1)
    }

    /// Adds messages or replaces known ones. Downloads in progress and files we already have stay.
    pub fn merge(&mut self, incoming: Vec<Message>) {
        let mut positions: std::collections::HashMap<String, usize> =
            self.messages.iter().enumerate().map(|(index, message)| (message.id.clone(), index)).collect();
        for message in incoming {
            if let Some(&index) = positions.get(&message.id) {
                if !self.keeps(&message) {
                    replace(&mut self.messages[index], message);
                }
            } else {
                positions.insert(message.id.clone(), self.messages.len());
                self.messages.push(message);
            }
        }
        self.sort();
    }

    pub fn sort(&mut self) {
        self.messages.sort_by_key(|message| (message.timestamp, message.history_order.unwrap_or(i64::MAX)));
    }

    /// Whether everything in it comes back from the archive, just as it is.
    fn can_go(&self) -> bool {
        let busy = |message: &Message| {
            message.status == Delivery::Pending
                || message.content.media().is_some_and(|media| matches!(media.state, MediaState::Downloading | MediaState::Asking))
        };
        self.shown.is_empty() && !self.loading_older && !self.fetching_phone && !self.messages.iter().any(busy)
    }

    /// Nobody looks at it any more. Forgets all but the newest pages, they come back from the archive when somebody scrolls
    /// there.
    pub fn leave(&mut self) {
        self.left = Some(Instant::now());
        let kept = 4 * PAGE;
        if self.messages.len() > kept {
            self.messages.drain(..self.messages.len() - kept);
            self.complete = false;
        }
    }

    pub fn get(&self, id: &str) -> Option<&Message> {
        self.messages.iter().rev().find(|message| message.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Message> {
        self.messages.iter_mut().rev().find(|message| message.id == id)
    }
}

/// Takes over a newer version of a message without losing what only this window knows.
pub(crate) fn replace(known: &mut Message, fresh: Message) {
    let media = known.content.media().map(|media| (media.state.clone(), media.path.clone()));
    let cards: Vec<_> = match &known.content {
        Content::Interactive { card: Some(card), .. } => {
            card.carousel.iter().map(|card| card.image.as_ref().map(|media| media.state.clone())).collect()
        }
        _ => Vec::new(),
    };
    *known = fresh;
    if let (Some((state, path)), Some(media)) = (media, known.content.media_mut()) {
        if media.path.is_none() {
            media.path = path;
            media.state = state;
        }
    }
    for (index, state) in cards.into_iter().enumerate() {
        if let (Some(state), Some(media)) = (state, known.content.media_at_mut(Some(index))) {
            media.state = state;
        }
    }
}

fn no(value: &bool) -> bool {
    !value
}

#[derive(Serialize)]
struct Quote {
    id: String,
    /// Set if the quoted message is in another chat
    #[serde(skip_serializing_if = "Option::is_none")]
    chat: Option<String>,
    author: String,
    colour: u32,
    text: String,
    symbol: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    thumbnail: String,
}

/// File of a message: where it is, how far it is, how large it is.
#[derive(Default, Serialize)]
struct File {
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
    /// "", "loading", "asking" for the phone that sends it again, or "failed"
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent: Option<u8>,
    #[serde(skip_serializing_if = "String::is_empty")]
    error: String,
    size: u64,
    mime: String,
}

#[derive(Default, Serialize)]
pub(crate) struct Row {
    pub kind: &'static str,
    pub id: String,
    #[serde(skip_serializing_if = "no")]
    out: bool,
    #[serde(skip_serializing_if = "str::is_empty")]
    status: &'static str,
    #[serde(skip_serializing_if = "no")]
    first: bool,
    #[serde(skip_serializing_if = "no")]
    last: bool,
    sender: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    author: String,
    colour: u32,
    time: String,
    day: String,
    #[serde(flatten)]
    styled: Styled,
    #[serde(skip_serializing_if = "is_zero")]
    emoji: u8,
    #[serde(skip_serializing_if = "no")]
    edited: bool,
    #[serde(skip_serializing_if = "no")]
    starred: bool,
    #[serde(skip_serializing_if = "no")]
    pinned: bool,
    #[serde(skip_serializing_if = "no")]
    forwarded: bool,
    #[serde(skip_serializing_if = "no")]
    played: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    quote: Option<Quote>,
    /// Emoji joined, at most three
    #[serde(skip_serializing_if = "String::is_empty")]
    reactions: String,
    #[serde(skip_serializing_if = "is_zero_count")]
    reaction_count: usize,
    #[serde(skip_serializing_if = "String::is_empty")]
    my_reaction: String,
    #[serde(skip_serializing_if = "is_zero_size")]
    width: u32,
    #[serde(skip_serializing_if = "is_zero_size")]
    height: u32,
    #[serde(skip_serializing_if = "is_zero_size")]
    seconds: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    waveform: Vec<u8>,
    #[serde(skip_serializing_if = "String::is_empty")]
    thumbnail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<File>,
    /// What only this kind of message has
    #[serde(skip_serializing_if = "Value::is_null")]
    pub extra: Value,
    /// Which actions the menu offers
    #[serde(skip_serializing_if = "Vec::is_empty")]
    can: Vec<&'static str>,
}

fn is_zero(value: &u8) -> bool {
    *value == 0
}
fn is_zero_count(value: &usize) -> bool {
    *value == 0
}
fn is_zero_size(value: &u32) -> bool {
    *value == 0
}

/// Marks where new messages began when the chat was opened. It stays until another chat is opened.
#[derive(Clone)]
pub(crate) struct Divider {
    pub count: u32,
    /// The first unread message, once it is loaded
    pub at: Option<String>,
}

fn is_notice(content: &Content) -> bool {
    matches!(content, Content::DisappearingTimer { .. })
}

fn album_id(message: &Message) -> Option<&str> {
    match &message.content {
        Content::Image { media, .. } | Content::Video { media, note: false, gif: false, .. } => media.album.as_deref(),
        _ => None,
    }
}

fn loose_picture(message: &Message) -> bool {
    matches!(&message.content, Content::Image { caption: None, media, .. } if media.album.is_none())
        && message.quoted.is_none()
        && message.reactions.is_empty()
}

/// Number of messages from the first one that belong into one album, or 1.
fn album_length(messages: &[Message]) -> usize {
    let Some(first) = messages.first() else { return 0 };
    let together = |a: &Message, b: &Message| {
        a.sender == b.sender && a.from_me == b.from_me && util::day_key(a.timestamp) == util::day_key(b.timestamp)
    };
    if let Some(album) = album_id(first) {
        return messages.iter().take_while(|message| album_id(message) == Some(album) && together(first, message)).count();
    }
    if !loose_picture(first) {
        return 1;
    }
    let mut length = 1;
    while let [earlier, later, ..] = &messages[length - 1..]
        && loose_picture(later)
        && together(earlier, later)
        && later.timestamp - earlier.timestamp <= LOOSE_ALBUM_PAUSE
    {
        length += 1;
    }
    if length >= LOOSE_ALBUM { length } else { 1 }
}

fn file(media: &Media, percent: Option<u8>) -> File {
    let (state, error) = match &media.state {
        MediaState::Idle => ("", String::new()),
        MediaState::Downloading => ("loading", String::new()),
        MediaState::Asking => ("asking", String::new()),
        MediaState::Failed(error) => ("failed", error.clone()),
    };
    File {
        path: media.path.clone(),
        state,
        percent: percent.filter(|_| state == "loading"),
        error,
        size: media.size,
        mime: media.mime.clone(),
    }
}

/// Name and first number of a shared contact, and the account it belongs to.
pub(crate) fn shared_contacts(vcard: &str, fallback: &str) -> Vec<Value> {
    let mut found = Vec::new();
    // Long lines are folded with a line break and a space
    let unfolded = vcard.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    for card in unfolded.split("BEGIN:VCARD").skip(1) {
        let (mut name, mut phone, mut account) = (String::new(), String::new(), String::new());
        for line in card.lines() {
            let Some((head, value)) = line.split_once(':') else { continue };
            let head = head.to_ascii_lowercase();
            let property = head.split(';').next().unwrap_or_default();
            let property = property.rsplit('.').next().unwrap_or(property);
            let value = value.replace("\\,", ",").replace("\\;", ";").replace("\\n", " ").replace("\\\\", "\\");
            match property {
                "fn" if name.is_empty() => name = value.trim().to_owned(),
                "tel" if phone.is_empty() || account.is_empty() => {
                    if phone.is_empty() {
                        phone = value.trim().trim_start_matches("tel:").to_owned();
                    }
                    if let Some(id) = head.split(';').find_map(|part| part.strip_prefix("waid=")) {
                        let digits: String = id.chars().take_while(char::is_ascii_digit).collect();
                        if !digits.is_empty() {
                            account = format!("{digits}@s.whatsapp.net");
                        }
                    }
                }
                _ => {}
            }
        }
        if name.is_empty() {
            name = fallback.to_owned();
        }
        if !name.is_empty() || !phone.is_empty() {
            found.push(json!({ "name": name, "phone": phone, "id": account }));
        }
    }
    if found.is_empty() && !fallback.is_empty() {
        found.push(json!({ "name": fallback, "phone": "", "id": "" }));
    }
    found
}

impl App {
    pub(crate) fn timeline(&mut self) -> Option<(String, Vec<Line>)> {
        let chat_id = self.open_chat.clone()?;
        let chat = self.chat(&chat_id)?.clone();
        let conversation = self.conversations.get(&chat_id)?;
        // Messages on their way out are gone from view already, those that wait to be sent are there already
        let left: Vec<Message>;
        let leaving = |message: &Message| self.deleting.as_ref().is_some_and(|deleting| deleting.ids.contains(&message.id));
        let waiting = self.held_in(&chat_id).next().is_some();
        let messages = if waiting || conversation.messages.iter().any(leaving) {
            let stays = conversation.messages.iter().filter(|message| !leaving(message));
            left = stays.chain(self.held_in(&chat_id)).cloned().collect();
            &left
        } else {
            &conversation.messages
        };
        let group = chat.is_group();
        let mut lines: Vec<Line> = Vec::with_capacity(messages.len() + 16);
        let push = |lines: &mut Vec<Line>, row: &Row| lines.push(Line::new(&row.id, row));

        let at_start = conversation.complete && (conversation.phone_exhausted || !conversation.fetching_phone);
        if conversation.requested && (at_start || messages.is_empty()) && !chat.is_channel() {
            push(&mut lines, &Row { kind: "encryption", id: "encryption".into(), ..Row::default() });
        }
        // What happened in the chat, between the messages it happened between. Older notices wait for their messages
        let oldest = if conversation.complete { i64::MIN } else { messages.first().map_or(i64::MAX, |first| first.timestamp) };
        let mut notices: std::collections::VecDeque<(&Notice, String)> = self
            .more
            .notices
            .get(&chat_id)
            .into_iter()
            .flatten()
            .filter(|notice| notice.at >= oldest)
            .filter_map(|notice| Some((notice, self.notice_text(notice)?)))
            .collect();
        let mut shown_day = None;
        let day_chip = |lines: &mut Vec<Line>, shown: &mut Option<_>, at: i64| {
            let day = util::day_key(at);
            if *shown == Some(day) {
                return false;
            }
            *shown = Some(day);
            let label = util::day_label(locale(), at);
            let row = Row {
                kind: "day",
                id: format!("day {day:?}"),
                styled: Styled { text: label.clone(), ..Styled::default() },
                day: label,
                extra: json!({ "at": at }),
                ..Row::default()
            };
            push(lines, &row);
            true
        };
        let notice_row = |lines: &mut Vec<Line>, (notice, text): (&Notice, String)| {
            let row = Row {
                kind: "notice",
                id: format!("notice {}", notice.id),
                styled: Styled { text, ..Styled::default() },
                day: util::day_label(locale(), notice.at),
                extra: json!({ "what": notice.kind, "who": notice.who }),
                ..Row::default()
            };
            push(lines, &row);
        };
        let mut previous: Option<&Message> = None;
        let mut index = 0;
        while index < messages.len() {
            let message = &messages[index];
            let day = util::day_key(message.timestamp);
            let mut interrupted = false;
            while notices.front().is_some_and(|(notice, _)| notice.at <= message.timestamp)
                && let Some(notice) = notices.pop_front()
            {
                day_chip(&mut lines, &mut shown_day, notice.0.at);
                notice_row(&mut lines, notice);
                interrupted = true;
            }
            let new_day = day_chip(&mut lines, &mut shown_day, message.timestamp);
            let unread = self.divider.as_ref().filter(|divider| divider.at.as_deref() == Some(&message.id));
            if let Some(divider) = unread {
                let text = counted(divider.count as u64, "1 unread message", "{n} unread messages");
                let row = Row { kind: "unread", id: "unread".into(), styled: Styled { text, ..Styled::default() }, ..Row::default() };
                push(&mut lines, &row);
            }
            let length = conversation.album_from(messages, index);
            let last = &messages[index + length - 1];
            let next = messages.get(index + length);
            let same = |a: &Message, b: &Message| {
                a.from_me == b.from_me && a.sender == b.sender && !is_notice(&a.content) && !is_notice(&b.content)
            };
            let first =
                new_day || interrupted || unread.is_some() || previous.is_none_or(|previous| !same(previous, message));
            let ends = next.is_none_or(|next| {
                !same(last, next)
                    || util::day_key(next.timestamp) != day
                    || notices.front().is_some_and(|(notice, _)| notice.at <= next.timestamp)
            });
            let mut row = self.message_row(&chat, message, group);
            row.first = first;
            row.last = ends;
            if length > 1 {
                self.make_album(&mut row, &messages[index..index + length]);
            }
            row.day = util::day_label(locale(), message.timestamp);
            push(&mut lines, &row);
            previous = Some(last);
            index += length;
        }
        for notice in notices {
            day_chip(&mut lines, &mut shown_day, notice.0.at);
            notice_row(&mut lines, notice);
        }
        if let Some(typing) = self.typing.get(&chat_id).filter(|typing| !typing.is_empty()) {
            // Dots in a bubble while somebody writes
            let row = Row {
                kind: "typing",
                id: "typing".into(),
                first: true,
                last: true,
                sender: if group { typing[0].sender.clone() } else { String::new() },
                author: if group { self.short(&typing[0].sender, None) } else { String::new() },
                colour: colour(&typing[0].sender),
                extra: json!({ "recording": typing[0].activity == engine::model::ChatActivity::RecordingAudio }),
                ..Row::default()
            };
            push(&mut lines, &row);
        }
        Some((chat_id, lines))
    }

    fn make_album(&self, row: &mut Row, messages: &[Message]) {
        let items: Vec<Value> = messages
            .iter()
            .map(|message| {
                let media = message.content.media();
                json!({
                    "id": message.id,
                    "video": matches!(message.content, Content::Video { .. }),
                    "file": media.map(|media| file(media, self.percent(message))),
                    "thumbnail": message.thumbnail.as_ref().map(|bytes| pictures::keep(&message.id, bytes)),
                    "seconds": match message.content { Content::Video { seconds, .. } => seconds, _ => None },
                    "time": util::clock(message.timestamp),
                    "status": self.ticks(&message.chat, message.status),
                })
            })
            .collect();
        row.kind = "album";
        // The caption of an album belongs to its last picture
        if let Some(message) = messages.iter().rev().find(|message| caption(&message.content).is_some()) {
            row.styled = styled(caption(&message.content).unwrap_or_default(), &self.mentions(&message.mentions), false);
        }
        if let Some(last) = messages.last() {
            row.time = util::clock(last.timestamp);
            let least = messages.iter().map(|message| message.status).min().unwrap_or(last.status);
            row.status = if last.from_me { self.ticks(&last.chat, least) } else { "" };
        }
        row.file = None;
        row.thumbnail.clear();
        row.extra = json!({ "items": items });
    }

    fn percent(&self, message: &Message) -> Option<u8> {
        self.downloads.get(&message.id).copied()
    }

    fn quote(&self, quoted: &Quoted) -> Quote {
        let plain = engine::markup::plain(&quoted.summary, &self.mentions(&quoted.mentions));
        let (symbol, text) = if quoted.labelled == Some(false) { ("", plain) } else { symbol(&plain) };
        // How a voice message begins says more than its length
        let spoken = self.transcripts.get(&quoted.id).filter(|spoken| symbol == "mic" && !spoken.text.trim().is_empty());
        let text = spoken.map_or(text.clone(), |spoken| format!("{text} · {}", beginning(&spoken.text)));
        let source = quoted.chat.as_deref().or(self.open_chat.as_deref());
        let original = source
            .and_then(|chat| self.conversations.get(chat))
            .and_then(|conversation| conversation.get(&quoted.id));
        Quote {
            id: quoted.id.clone(),
            chat: quoted.chat.clone(),
            author: self.person(&quoted.sender, quoted.sender_name.as_deref()),
            colour: self.colour_of(&quoted.sender),
            text,
            symbol,
            thumbnail: original
                .filter(|message| !matches!(message.content, Content::Text { .. }))
                .and_then(|message| message.thumbnail.as_ref().map(|bytes| pictures::keep(&message.id, bytes)))
                .unwrap_or_default(),
        }
    }

    /// The same for the bar above the field to write in.
    pub(crate) fn quote_view(&self, quoted: &Quoted) -> Value {
        json!(self.quote(quoted))
    }

    pub(crate) fn message_row(&self, chat: &engine::model::Chat, message: &Message, group: bool) -> Row {
        let mentions = self.mentions(&message.mentions);
        let whole = self.unfolded.contains(&message.id);
        let mut row = Row {
            id: message.id.clone(),
            out: message.from_me,
            status: if message.from_me { self.ticks(&message.chat, message.status) } else { "" },
            sender: message.sender.clone(),
            author: if group && !message.from_me {
                self.person(&message.sender, message.sender_name.as_deref())
            } else {
                String::new()
            },
            colour: self.colour_of(&message.sender),
            time: util::clock(message.timestamp),
            edited: message.edited,
            starred: self.stars.get(&message.chat).is_some_and(|stars| stars.contains(&message.id)),
            pinned: self.pins.get(&message.chat).is_some_and(|pins| pins.iter().any(|pin| pin.id == message.id)),
            forwarded: message.forwarded,
            played: message.status == engine::model::Delivery::Played,
            quote: message.quoted.as_ref().map(|quoted| self.quote(quoted)),
            thumbnail: message.thumbnail.as_ref().map(|bytes| pictures::keep(&message.id, bytes)).unwrap_or_default(),
            ..Row::default()
        };
        self.count_reactions(message, &mut row);
        let size = |media: &Media| (media.width.unwrap_or_default(), media.height.unwrap_or_default());
        match &message.content {
            Content::Text { text, preview } => {
                row.kind = "text";
                row.emoji = if message.quoted.is_none() { emoji_only(text) } else { 0 };
                row.styled = styled(text, &mentions, whole).with_dates(message.timestamp);
                // A card would lend its picture and title to an address that only looks like another one
                if let Some(preview) = preview.as_ref().filter(|preview| engine::odd_links::look(&preview.url).is_none()) {
                    let host = preview.url.split("://").nth(1).unwrap_or(&preview.url).split('/').next().unwrap_or_default();
                    row.extra = json!({ "link": {
                        "url": preview.url,
                        "title": preview.title.as_deref().map(one_line),
                        "text": preview.description.as_deref().map(one_line),
                        "host": host.trim_start_matches("www."),
                        "invite": engine::safety::group_invite_code(&preview.url),
                    }});
                } else {
                    // The preview belongs to the card, not to the text
                    row.thumbnail.clear();
                }
            }
            Content::Image { media, motion, .. } => {
                row.kind = "image";
                (row.width, row.height) = size(media);
                row.file = Some(file(media, self.percent(message)));
                if let Some(motion) = motion {
                    row.extra = json!({ "motion": motion_view(motion) });
                }
            }
            Content::Video { media, seconds, gif, note, .. } => {
                row.kind = if *note { "note" } else if *gif { "gif" } else { "video" };
                (row.width, row.height) = size(media);
                row.seconds = seconds.unwrap_or_default();
                row.file = Some(file(media, self.percent(message)));
                if let Some(spoken) = self.spoken_view(&message.id) {
                    row.extra = spoken;
                }
            }
            Content::Audio { media, seconds, voice_note, waveform } => {
                row.kind = if *voice_note { "voice" } else { "audio" };
                row.seconds = seconds.unwrap_or_default();
                row.waveform = waveform.clone();
                row.file = Some(file(media, self.percent(message)));
                if let Some(spoken) = self.spoken_view(&message.id) {
                    row.extra = spoken;
                }
            }
            Content::Document { media, file_name, pages, .. } => {
                row.kind = "document";
                row.file = Some(file(media, self.percent(message)));
                let ending = std::path::Path::new(file_name).extension().and_then(|ending| ending.to_str());
                row.extra = json!({
                    "name": engine::safety::plain_file_name(file_name),
                    "ending": ending.filter(|ending| ending.len() <= 5).unwrap_or_default().to_uppercase(),
                    "pages": pages,
                    "size": numbers::size(media.size),
                });
            }
            Content::Sticker { media, animated, audio } => {
                row.kind = "sticker";
                (row.width, row.height) = size(media);
                row.file = Some(file(media, self.percent(message)));
                row.extra = json!({ "animated": animated, "sound": audio.as_ref().map(motion_view) });
            }
            Content::StickerPack { name, publisher, count, .. } => {
                row.kind = "pack";
                row.extra = json!({ "name": name, "publisher": publisher, "count": count });
            }
            Content::Location { latitude, longitude, name, address } => {
                row.kind = "location";
                row.extra = json!({ "latitude": latitude, "longitude": longitude, "name": name, "address": address });
            }
            Content::LiveLocation { latitude, longitude, updated, .. } => {
                row.kind = "location";
                let over = message.content.live_location_over(message.timestamp, util::now());
                let seen = if *updated > 0 { *updated } else { message.timestamp };
                row.extra = json!({
                    "latitude": latitude, "longitude": longitude, "live": !over,
                    "name": if over { tr("Live location ended") } else { tr("Live location") },
                    "address": say!("Updated {when}", when = util::moment_stamp(locale(), seen)),
                });
            }
            Content::Contact { display_name, vcard } => {
                row.kind = "contact";
                row.extra = json!({ "people": shared_contacts(vcard, display_name) });
            }
            Content::Poll { question, options, state } => {
                row.kind = "poll";
                let most = state.counts.iter().copied().max().unwrap_or_default().max(1);
                let options: Vec<Value> = options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| {
                        let votes = state.counts.get(index).copied().unwrap_or_default();
                        let voters: Vec<&str> = voters(state, index).iter().take(3).map(|vote| vote.id.as_str()).collect();
                        json!({
                            "text": option, "votes": votes, "share": votes as f64 / most as f64,
                            "mine": state.selected.contains(&index), "voters": voters,
                        })
                    })
                    .collect();
                row.extra = json!({
                    "question": question, "options": options, "several": state.selectable != 1,
                    "voters": state.voters, "open": state.can_vote,
                    "sending": self.poll_voting.contains(&message.id), "incomplete": state.refresh_failed,
                });
            }
            Content::Interactive { text, card } => {
                row.kind = "business";
                row.styled = styled(text, &mentions, whole);
                row.extra = json!({ "card": card.as_deref().map(|card| self.card(card, message)) });
            }
            Content::Revoked => {
                row.kind = "deleted";
                row.styled.text =
                    if message.from_me { tr("You deleted this message") } else { tr("This message was deleted") }.into();
                // What it answered, its reactions and its ticks went with it
                row.quote = None;
                row.status = "";
                (row.edited, row.starred) = (false, false);
                (row.reactions, row.my_reaction, row.reaction_count) = (String::new(), String::new(), 0);
            }
            Content::DisappearingTimer { seconds } => {
                row.kind = "notice";
                let name = self.person(&message.sender, message.sender_name.as_deref());
                row.styled.text = if !message.from_me && !self.is_me(&message.sender) {
                    util::disappearing_change(locale(), &name, *seconds)
                } else if *seconds == 0 {
                    tr("You turned off disappearing messages").into()
                } else {
                    let duration = util::disappearing_value(locale(), *seconds);
                    say!("You changed the disappearing messages setting to {duration}", duration)
                };
            }
            Content::Unsupported { what } => {
                row.kind = "unknown";
                row.styled.text = engine::model::unsupported_kind(locale(), what).into_owned();
            }
            // The details make a card of it below, only a deleted one that is shown again has none
            Content::GroupInvitation { .. } => {
                row.kind = "unknown";
                row.styled.text = symbol(&message.content.summary()).1;
            }
            Content::PhoneOnly { view_once, live_location, once } => {
                row.kind = "phone";
                row.styled.text = match (view_once, message.from_me) {
                    _ if *live_location => tr("Live location. Open WhatsApp on your phone to see it"),
                    (true, true) => match once {
                        Some(OnceMedia::Photo) => tr("You sent a view once photo. View once messages only open on your phone"),
                        Some(OnceMedia::Video) => tr("You sent a view once video. View once messages only open on your phone"),
                        Some(OnceMedia::Voice | OnceMedia::Audio) => {
                            tr("You sent a view once voice message. View once messages only open on your phone")
                        }
                        None => tr("You sent a view once message. View once messages only open on your phone"),
                    },
                    (true, false) => match once {
                        Some(OnceMedia::Photo) => {
                            tr("You received a view once photo. For added privacy, you can only open it on your phone")
                        }
                        Some(OnceMedia::Video) => {
                            tr("You received a view once video. For added privacy, you can only open it on your phone")
                        }
                        Some(OnceMedia::Voice | OnceMedia::Audio) => {
                            tr("You received a view once voice message. For added privacy, you can only open it on your phone")
                        }
                        None => tr("You received a view once message. For added privacy, you can only open it on your phone"),
                    },
                    (false, _) => tr("This message can only be opened on your phone"),
                }
                .into();
                row.extra = json!({ "once": view_once });
            }
            Content::Call { video, status, duration, group, participants } => {
                row.kind = "call";
                row.extra = self.call_entry(message.from_me, *video, *status, *duration, *group, *participants);
            }
        }
        if let Some(caption) = caption(&message.content) {
            row.styled = styled(caption, &mentions, whole).with_dates(message.timestamp);
        }
        if let Some(details) = self.more.details.get(&message.id) {
            self.add_details(&mut row, message, details);
        }
        let odd = row.styled.links().filter(|link| engine::odd_links::look(link).is_some()).count();
        if odd > 0 {
            put(&mut row.extra, "odd", json!({ "count": odd, "only": row.styled.links().count() == 1 }));
        }
        if self.more.kept.get(&message.chat).is_some_and(|kept| kept.contains(&message.id)) {
            put(&mut row.extra, "kept", json!(true));
        }
        if group
            && !message.from_me
            && let Some(tag) = self.more.tags.get(&message.chat).and_then(|tags| tags[&message.sender].as_str())
        {
            put(&mut row.extra, "tag", json!(tag));
        }
        let (reminder, marks) = self.kept_view(message);
        if let Some(reminder) = reminder {
            put(&mut row.extra, "reminder", reminder);
        }
        if !marks.is_empty() {
            put(&mut row.extra, "marks", json!(marks));
        }
        let deleted = self.deleted_view(message);
        if let Some(held) = self.held_view(&message.id) {
            put(&mut row.extra, "held", held);
        } else if deleted.as_ref().is_some_and(|deleted| deleted["shown"] == true) {
            row.can = deleted_actions(message);
            if matches!(message.content, Content::Poll { .. }) {
                put(&mut row.extra, "open", json!(false));
            }
        } else {
            row.can = self.actions(chat, message);
        }
        if let Some(deleted) = deleted {
            put(&mut row.extra, "deleted", deleted);
        }
        row
    }

    /// Cards for what the engine only knows as unsupported, the rules of a poll, and how a channel's post went.
    fn add_details(&self, row: &mut Row, message: &Message, details: &Value) {
        if details["often"] == true {
            put(&mut row.extra, "often", json!(true));
        }
        if let Some(reactions) = details["reactions"].as_array() {
            let count = |one: &Value| one[1].as_u64().unwrap_or_default() as usize;
            let mut reactions: Vec<&Value> = reactions.iter().collect();
            reactions.sort_by_key(|one| std::cmp::Reverse(count(one)));
            row.reaction_count = reactions.iter().map(|one| count(one)).sum();
            row.reactions = reactions.iter().take(3).filter_map(|one| one[0].as_str()).collect();
            row.my_reaction = details["mine"].as_str().unwrap_or_default().to_owned();
        }
        if let Some(views) = details["views"].as_u64() {
            put(&mut row.extra, "views", json!(short_number(views)));
        }
        // A channel counts the votes and says nothing about who gave them
        if let Some(votes) = details["votes"].as_array().filter(|_| matches!(message.content, Content::Poll { .. })) {
            let count = |index: usize| votes.get(index).and_then(Value::as_u64).unwrap_or_default();
            let most = (0..votes.len()).map(count).max().unwrap_or_default().max(1);
            put(&mut row.extra, "open", json!(true));
            for (index, option) in row.extra["options"].as_array_mut().into_iter().flatten().enumerate() {
                option["mine"] = json!(details["vote"].as_array().is_some_and(|mine| mine.contains(&option["text"])));
                option["votes"] = json!(count(index));
                option["share"] = json!(count(index) as f64 / most as f64);
            }
        }
        let now = util::now();
        if let Some(rules) = details["rules"].as_object() {
            for (name, value) in rules {
                put(&mut row.extra, name, value.clone());
            }
            if let Some(end) = rules.get("end").and_then(Value::as_i64) {
                put(&mut row.extra, "over", json!(end <= now));
                let when = util::moment_stamp(locale(), end);
                let text = if end <= now { say!("Ended {when}", when) } else { say!("Ends {when}", when) };
                put(&mut row.extra, "endText", json!(text));
            }
        }
        if !matches!(message.content, Content::Unsupported { .. } | Content::GroupInvitation { .. }) {
            return;
        }
        let card = |name: &str| Some(details[name].clone()).filter(Value::is_object);
        if let Some(mut event) = card("event") {
            row.kind = "event";
            let start = event["start"].as_i64().unwrap_or_default();
            let end = event["end"].as_i64();
            event["when"] = json!(when(start, end));
            event["past"] = json!(end.unwrap_or(start + 3 * 3600) < now);
            event["canceled"] = json!(event["canceled"] == true);
            let answers: Vec<Value> = event["answers"].as_array().cloned().unwrap_or_default();
            let answers: Vec<Value> = answers
                .into_iter()
                .map(|mut answer| {
                    let id = answer["id"].as_str().unwrap_or_default().to_owned();
                    answer["name"] = json!(self.person(&id, None));
                    answer
                })
                .collect();
            let going: i64 = answers
                .iter()
                .filter(|answer| answer["answer"] == "going")
                .map(|answer| 1 + answer["guests"].as_i64().unwrap_or_default())
                .sum();
            event["going"] = json!(going);
            event["answers"] = json!(answers);
            event["creator"] = json!(if message.from_me { tr("You").into() } else {
                self.person(&message.sender, message.sender_name.as_deref())
            });
            row.extra = event;
        } else if let Some(mut invite) = card("invite") {
            row.kind = "invite";
            invite["admin"] = json!(message.sender);
            invite["expired"] = json!(invite["expires"].as_i64().is_some_and(|expires| expires > 0 && expires < now));
            let group = invite["jid"].as_str().unwrap_or_default();
            let member = if invite["channel"] == true {
                // Following is not enough, the invitation is to run it
                self.more.channels.get(group).is_some_and(|channel| matches!(channel["role"].as_str(), Some("owner" | "admin")))
            } else {
                self.chat(group).is_some_and(|chat| !chat.left)
            };
            invite["member"] = json!(member);
            row.extra = invite;
        } else if let Some((what, mut offer)) =
            ["product", "order", "planned_call"].into_iter().find_map(|name| Some((name, card(name)?)))
        {
            row.kind = "offer";
            offer["what"] = json!(what);
            if let Some(at) = offer["at"].as_i64() {
                offer["when"] = json!(when(at, None));
            }
            row.extra = offer;
        } else {
            return;
        }
        row.styled = Styled::default();
    }

    fn card(&self, card: &InteractiveCard, message: &Message) -> Value {
        let buttons: Vec<Value> = card
            .buttons
            .iter()
            .map(|button| {
                let (action, options) = match &button.action {
                    InteractiveAction::Unavailable if button.url.is_some() => ("open", Vec::new()),
                    InteractiveAction::Unavailable => ("", Vec::new()),
                    InteractiveAction::Reply => ("reply", Vec::new()),
                    InteractiveAction::Copy(_) => ("copy", Vec::new()),
                    InteractiveAction::Select(options) => (
                        "select",
                        options
                            .iter()
                            .map(|option| json!({ "section": option.section, "title": option.title, "text": option.description }))
                            .collect(),
                    ),
                };
                let copy = match &button.action {
                    InteractiveAction::Copy(text) => text.as_str(),
                    _ => "",
                };
                json!({ "label": button.label, "url": button.url, "action": action, "options": options, "copy": copy })
            })
            .collect();
        json!({
            "text": card.body,
            "buttons": buttons,
            "image": card.image.as_ref().map(|media| file(media, None)),
            "phone": card.needs_phone,
            "sending": self.interactive_sending.contains(&message.id),
            "cards": card.carousel.iter().map(|card| self.card(card, message)).collect::<Vec<_>>(),
        })
    }

    pub(crate) fn call_entry(
        &self,
        outgoing: bool,
        video: bool,
        status: CallStatus,
        duration: u64,
        group: bool,
        people: Option<u32>,
    ) -> Value {
        let missed = !outgoing && matches!(status, CallStatus::Missed | CallStatus::NoAnswer | CallStatus::ConnectionLost);
        let title = match (missed, group, video) {
            (true, false, false) => tr("Missed voice call"),
            (true, false, true) => tr("Missed video call"),
            (true, true, false) => tr("Missed group voice call"),
            (true, true, true) => tr("Missed group video call"),
            (false, true, false) => tr("Group voice call"),
            (false, true, true) => tr("Group video call"),
            (false, false, false) => tr("Voice call"),
            (false, false, true) => tr("Video call"),
        };
        let length = (duration > 0).then(|| util::call_length(locale(), duration));
        let text = match status {
            CallStatus::Answered => length.as_deref().unwrap_or(tr("Answered")),
            CallStatus::AnsweredElsewhere => tr("Answered on another device"),
            CallStatus::DeclinedElsewhere => tr("Declined on another device"),
            CallStatus::Declined => tr("Declined"),
            CallStatus::Busy => tr("Line busy"),
            CallStatus::Failed => tr("Could not connect"),
            CallStatus::ConnectionLost => tr("Connection lost"),
            CallStatus::Missed | CallStatus::NoAnswer if outgoing => tr("No answer"),
            CallStatus::Missed | CallStatus::NoAnswer => tr("Click to call back"),
        };
        json!({ "title": title, "text": text, "video": video, "missed": missed, "group": group, "people": people })
    }

    pub(crate) fn own_reaction(&self, message: &Message) -> Option<String> {
        message.reactions.iter().find(|reaction| reaction.from_me).map(|reaction| reaction.emoji.clone())
    }

    fn count_reactions(&self, message: &Message, row: &mut Row) {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for reaction in &message.reactions {
            match counts.iter_mut().find(|(emoji, _)| *emoji == reaction.emoji) {
                Some((_, count)) => *count += 1,
                None => counts.push((&reaction.emoji, 1)),
            }
            if reaction.from_me {
                row.my_reaction.clone_from(&reaction.emoji);
            }
        }
        counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        row.reaction_count = message.reactions.len();
        row.reactions = counts.iter().take(3).map(|(emoji, _)| *emoji).collect();
    }

    fn actions(&self, chat: &engine::model::Chat, message: &Message) -> Vec<&'static str> {
        let mut can = Vec::new();
        let known = message.known_to_phone();
        let age = util::now() - message.timestamp;
        let real = !matches!(
            message.content,
            Content::Revoked | Content::Call { .. } | Content::DisappearingTimer { .. } | Content::Unsupported { .. }
        );
        if real && chat.is_channel() {
            can.extend(["react", "forward"]);
            if self.runs_channel(&chat.id) {
                if matches!(message.content, Content::Text { .. }) {
                    can.push("edit");
                }
                can.push("revoke");
            }
        } else if real && known {
            if chat.can_send() {
                can.push("reply");
                can.push("react");
            } else if chat.is_default_sub_group && !chat.left {
                can.push("react");
                // A comment belongs to an announcement, not to another comment
                if message.quoted.is_none() {
                    can.push("comment");
                }
            }
            if message.private_reply_recipient().is_some_and(|sender| phone_of(sender).is_some()) {
                can.push("private");
            }
            if !matches!(
                message.content,
                Content::PhoneOnly { .. } | Content::Poll { .. } | Content::Interactive { .. } | Content::GroupInvitation { .. }
            ) {
                can.push("forward");
            }
            can.push("star");
            if chat.can_send() && (!chat.is_group() || chat.admin || chat.info_locked == Some(false)) {
                can.push("pin");
            }
            if message.from_me {
                can.push("info");
                if chat.is_group() && !matches!(status(message.status), "" | "pending" | "failed") {
                    can.push("readers");
                }
                let words = matches!(message.content, Content::Text { .. }) || caption(&message.content).is_some();
                if age < 15 * 60 && words && chat.can_send() {
                    can.push("edit");
                }
                if age < 48 * 3600 + 720 {
                    can.push("revoke");
                }
            }
        }
        if real && !caption(&message.content).unwrap_or_default().is_empty()
            || matches!(message.content, Content::Text { .. } | Content::Interactive { .. })
        {
            can.push("copy");
        }
        if message.content.media().is_some() {
            can.push("save");
        }
        can.push("delete");
        if can_keep(message) {
            can.push("keep_in_mind");
        }
        if message.edited && real {
            can.push("versions");
        }
        self.more_actions(chat, message, &mut can);
        can
    }

    /// Lets go of the messages of chats that nobody has looked at for the longest time, or never.
    pub(crate) fn forget_conversations(&mut self) {
        let known = self.conversations.iter().filter(|(chat, conversation)| self.pane_of(chat).is_none() && conversation.can_go());
        let mut known: Vec<(Option<Instant>, String)> = known.map(|(chat, one)| (one.left, chat.clone())).collect();
        known.sort_unstable();
        known.truncate(known.len().saturating_sub(READY));
        for (_, chat) in known {
            self.conversations.remove(&chat);
        }
    }

    /// Asks for the newest messages of a chat, once.
    pub(crate) fn ensure_loaded(&mut self, chat: &str) {
        let conversation = self.conversations.entry(chat.to_owned()).or_default();
        if !std::mem::replace(&mut conversation.requested, true) {
            self.send(Command::LoadChat { chat: chat.to_owned(), before: None });
            self.send(Command::LoadPins(chat.to_owned()));
        }
    }

    /// The window shows the beginning of what is loaded.
    pub(crate) fn load_older(&mut self) {
        let Some(chat) = self.open_chat.clone() else { return };
        let Some(conversation) = self.conversations.get_mut(&chat) else { return };
        let Some(oldest) = conversation.messages.first() else { return };
        if conversation.loading_older {
            return;
        }
        if conversation.complete {
            self.ask_phone(&chat, true);
            return;
        }
        conversation.loading_older = true;
        let before = (oldest.timestamp, oldest.id.clone());
        self.send(Command::LoadChat { chat, before: Some(before) });
    }

    /// Older messages than the archive has can only come from the phone. It answers slowly or not at all, so every
    /// answer without messages makes the pause before the next question longer.
    pub(crate) fn ask_phone(&mut self, chat: &str, explicit: bool) {
        let connected = matches!(self.link, LinkStatus::Connected);
        let Some(conversation) = self.conversations.get_mut(chat) else { return };
        if chat.ends_with("@newsletter") {
            // A channel's posts come from WhatsApp itself
            if connected && !conversation.phone_exhausted && !conversation.loading_older {
                conversation.loading_older = true;
                self.ask(Ask::LoadChannelPosts { chat: chat.to_owned(), older: true });
            }
            return;
        }
        let pause = Duration::from_secs(5 * 2_u64.pow(conversation.phone_misses)).min(Duration::from_secs(600));
        if !connected
            || conversation.phone_exhausted
            || conversation.fetching_phone
            || conversation.phone_answered.is_some_and(|answered| answered.elapsed() < pause)
        {
            return;
        }
        conversation.fetching_phone = true;
        self.send(Command::FetchOlder { chat: chat.to_owned(), explicit });
    }

    pub(crate) fn messages_arrived(&mut self, chat: &str, messages: Vec<Message>, older: bool, complete: bool) {
        let conversation = self.conversations.entry(chat.to_owned()).or_default();
        let was_empty = conversation.messages.is_empty();
        let ours = messages.iter().filter(|message| message.from_me && conversation.get(&message.id).is_none()).count();
        if older && !messages.is_empty() {
            conversation.phone_delivered = true;
        }
        if older && messages.is_empty() && chat.ends_with("@newsletter") {
            conversation.phone_exhausted = true;
        }
        conversation.merge(messages);
        if older {
            conversation.loading_older = false;
            conversation.complete = complete;
        } else if was_empty {
            conversation.complete = complete;
        }
        // The first sync may leave a chat without any message
        let bare = !older && complete && conversation.messages.is_empty();
        self.in_pane_of(chat, |app| {
            app.place_divider(chat);
            if bare {
                app.ask_phone(chat, false);
            }
            app.go_to_wanted();
        });
        if !older {
            self.arrived(chat, ours);
        }
        self.timeline_changed = true;
    }

    /// Finds the first unread message once enough messages are loaded.
    pub(crate) fn place_divider(&mut self, chat: &str) {
        let Some(divider) = self.divider.as_mut().filter(|divider| divider.at.is_none()) else { return };
        let Some(conversation) = self.conversations.get(chat) else { return };
        let incoming = conversation.messages.iter().rev().filter(|message| !message.from_me && !is_notice(&message.content));
        let mut unread = incoming.take(divider.count as usize);
        let found = unread.by_ref().last();
        if let Some(found) = found.filter(|_| divider.count as usize <= PAGE) {
            divider.at = Some(found.id.clone());
        }
    }

    pub(crate) fn older_answered(&mut self, chat: &str, more: bool, silent: bool) {
        let conversation = self.conversations.entry(chat.to_owned()).or_default();
        // The archive has more now, whoever asked for it
        conversation.complete = false;
        if silent {
            return;
        }
        conversation.fetching_phone = false;
        conversation.phone_exhausted = !more;
        conversation.phone_answered = Some(Instant::now());
        conversation.phone_misses =
            if conversation.phone_delivered { 0 } else { (conversation.phone_misses + 1).min(7) };
        conversation.phone_delivered = false;
        self.timeline_changed = true;
    }

    /// Shows a message, after loading everything between it and what is loaded already.
    pub(crate) fn go_to(&mut self, message: String) {
        self.wanted = Some((message, false));
        self.go_to_wanted();
    }

    /// Goes to the first message of the day this moment is in.
    pub(crate) fn go_to_day(&mut self, moment: i64) {
        let Some(chat) = self.open_chat.clone() else { return };
        if let Some((from, _)) = util::day_key(moment).and_then(util::day_bounds) {
            self.ask(Ask::FindDay { chat, from });
        }
    }

    /// Without a message on that day it is the nearest one, and a word about it.
    pub(crate) fn found_day(&mut self, chat: &str, from: i64, found: Option<(String, i64, bool)>) {
        let date = |at: i64| util::day_key(at).map(|day| util::short_date(locale(), day)).unwrap_or_default();
        let Some((message, at, begins)) = found else { return self.toast(tr("There are no messages in this chat")) };
        let until = util::day_key(from).and_then(util::day_bounds).map_or(from, |(_, until)| until);
        if at < from {
            self.toast(say!("Nothing was written since {day}", day = date(from)));
        } else if at >= until {
            self.toast(if begins {
                say!("The messages on this computer start on {day}", day = date(at))
            } else {
                say!("Nothing was written on {day}, this is the next message", day = date(from))
            });
        }
        self.in_pane_of(chat, |app| app.go_to(message));
    }

    fn go_to_wanted(&mut self) {
        let Some((message, asked)) = self.wanted.clone() else { return };
        let Some(chat) = self.open_chat.clone() else { return };
        let Some(conversation) = self.conversations.get_mut(&chat) else { return };
        if conversation.get(&message).is_some() {
            self.wanted = None;
            self.show_message = Some(message);
            return;
        }
        let Some(oldest) = conversation.messages.first().filter(|_| !asked) else {
            // Asked already and still not here: it was deleted or never reached this computer
            if asked && !conversation.loading_older {
                self.wanted = None;
                self.toast(tr("This message is not on this computer"));
            }
            return;
        };
        let before = (oldest.timestamp, oldest.id.clone());
        conversation.loading_older = true;
        self.wanted = Some((message.clone(), true));
        self.send(Command::LoadUntil { chat, id: message, before });
    }
}

/// Who chose an answer of a poll: we first, then the latest.
pub(crate) fn voters(poll: &PollState, option: usize) -> Vec<&PollVoter> {
    let mut voters: Vec<&PollVoter> = poll.votes.iter().filter(|vote| vote.choices.contains(&option)).collect();
    voters.sort_by_key(|vote| (!vote.from_me, std::cmp::Reverse(vote.timestamp)));
    voters
}

pub(crate) fn caption(content: &Content) -> Option<&str> {
    match content {
        Content::Image { caption, .. }
        | Content::Video { caption, .. }
        | Content::Document { caption, .. }
        | Content::StickerPack { caption, .. } => caption.as_deref().filter(|caption| !caption.trim().is_empty()),
        _ => None,
    }
}

/// The first words of a long text, as many as an answer has room for.
fn beginning(text: &str) -> String {
    const MOST: usize = 110;
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((end, _)) = words.char_indices().nth(MOST) else { return words };
    let cut = &words[..end];
    format!("{}…", cut.rfind(' ').map_or(cut, |space| &cut[..space]).trim_end_matches([',', '.', ';', ':']))
}

/// The clip of a photo or the sound of a sticker
fn motion_view(motion: &engine::model::Motion) -> Value {
    json!({ "path": motion.path, "loading": motion.state == MediaState::Downloading })
}

/// What can be done with a deleted message while it is shown. Nobody else has it any more.
fn deleted_actions(message: &Message) -> Vec<&'static str> {
    let mut can = Vec::new();
    let words = matches!(message.content, Content::Text { .. });
    if words || !caption(&message.content).unwrap_or_default().is_empty() {
        can.push("copy");
    }
    if message.content.media().is_some() {
        can.push("save");
    }
    can.push("delete");
    can
}

fn put(extra: &mut Value, name: &str, value: Value) {
    if extra.is_null() {
        *extra = json!({});
    }
    extra[name] = value;
}

/// "Saturday, 27 December · 19:00 – 21:00"
pub(crate) fn when(start: i64, end: Option<i64>) -> String {
    let day = |at: i64| util::day_key(at).map(|day| util::long_date(locale(), day)).unwrap_or_default();
    let from = format!("{} · {}", day(start), util::clock(start));
    match end.filter(|end| *end > start) {
        Some(end) if util::day_key(end) == util::day_key(start) => format!("{from} – {}", util::clock(end)),
        Some(end) => format!("{from} – {} · {}", day(end), util::clock(end)),
        None => from,
    }
}

/// "998", "1.2K", "34K", "1.5M", as WhatsApp counts views and followers.
pub(crate) fn short_number(number: u64) -> String {
    let (unit, text) = match number {
        0..1_000 => return number.to_string(),
        1_000..1_000_000 => (1_000, tr_in("a thousand", "{number}K")),
        _ => (1_000_000, tr_in("a million", "{number}M")),
    };
    let tenths = number * 10 / unit;
    let number = if tenths < 100 && tenths % 10 > 0 {
        decimal(&format!("{}.{}", tenths / 10, tenths % 10))
    } else {
        (tenths / 10).to_string()
    };
    engine::i18n::fill(text, &[("number", &number)])
}

/// The caption of a picture, video or document, to change it.
pub(crate) fn caption_mut(content: &mut Content) -> Option<&mut Option<String>> {
    match content {
        Content::Image { caption, .. } | Content::Video { caption, .. } | Content::Document { caption, .. } => Some(caption),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(id: &str, at: i64, album: Option<&str>) -> Message {
        let mut message = crate::demo::text(id, "a@s.whatsapp.net", "b@s.whatsapp.net", at, "");
        message.content = Content::Image {
            caption: None,
            media: Media {
                mime: "image/jpeg".into(),
                size: 1,
                width: None,
                height: None,
                album: album.map(str::to_owned),
                path: None,
                state: MediaState::Idle,
            },
            motion: None,
        };
        message
    }

    #[test]
    fn albums_follow_their_mark_or_the_pace_of_sending() {
        let marked: Vec<_> = (0..3).map(|n| picture(&n.to_string(), 1000 + n, Some(if n < 2 { "x" } else { "y" }))).collect();
        assert_eq!(album_length(&marked), 2);
        let loose: Vec<_> = (0..4).map(|n| picture(&n.to_string(), 1000 + n * 60, None)).collect();
        assert_eq!(album_length(&loose), 4);
        assert_eq!(album_length(&loose[1..]), 1);
        let slow: Vec<_> = (0..4).map(|n| picture(&n.to_string(), 1000 + n * 600, None)).collect();
        assert_eq!(album_length(&slow), 1);
    }

    #[test]
    fn chats_nobody_has_looked_at_for_long_are_forgotten() {
        let mut app = crate::app::tests::app();
        app.conversations.clear();
        let name = |number: usize| format!("4477009100{number:02}@s.whatsapp.net");
        for number in 0..READY + 6 {
            let mut conversation = Conversation { requested: true, ..Conversation::default() };
            conversation.messages.push(crate::demo::text("1", &name(number), &name(number), 1000, "Hello"));
            conversation.leave();
            app.conversations.insert(name(number), conversation);
        }
        // One that is open, and one whose message is still on its way
        app.open_chat = Some(name(0));
        app.conversations.get_mut(&name(1)).unwrap().messages[0].status = Delivery::Pending;
        // Somebody wrote there, but it was never opened
        app.conversations.insert("new".into(), Conversation::default());
        app.forget_conversations();
        let mut left: Vec<_> = app.conversations.keys().cloned().collect();
        left.sort_unstable();
        let expected: Vec<_> = [0, 1].into_iter().chain(6..READY + 6).map(name).collect();
        assert_eq!(left, expected);
    }

    #[test]
    fn a_long_text_shows_its_beginning() {
        assert_eq!(beginning(" Hi,\nit's  me "), "Hi, it's me");
        let long = beginning(&"größer, ".repeat(30));
        assert!(long.ends_with("größer…") && long.chars().count() <= 111, "{long}");
        assert_eq!(beginning(&"x".repeat(200)).chars().count(), 111);
    }

    #[test]
    fn numbers_are_short() {
        for (number, text) in [(998, "998"), (1_000, "1K"), (1_249, "1.2K"), (34_900, "34K"), (1_500_000, "1.5M")] {
            assert_eq!(short_number(number), text);
        }
    }

    #[test]
    fn an_update_keeps_the_downloaded_file() {
        let mut conversation = Conversation::default();
        let mut known = picture("1", 5, None);
        known.content.media_mut().unwrap().path = Some("/tmp/a.jpg".into());
        conversation.merge(vec![known]);
        conversation.merge(vec![picture("1", 5, None), picture("0", 1, None)]);
        assert_eq!(conversation.messages.len(), 2);
        assert_eq!(conversation.messages[0].id, "0");
        assert!(conversation.get("1").unwrap().content.media().unwrap().path.is_some());
    }

    #[test]
    fn every_card_of_a_shared_contact_is_read() {
        let vcard = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Anna\\, B\r\nitem1.TEL;waid=4915112345678:+49 151 12345\r\n 678\r\nEND:VCARD\nBEGIN:VCARD\nTEL:112\nEND:VCARD";
        let people = shared_contacts(vcard, "Two contacts");
        assert_eq!(people[0], json!({ "name": "Anna, B", "phone": "+49 151 12345678", "id": "4915112345678@s.whatsapp.net" }));
        assert_eq!(people[1], json!({ "name": "Two contacts", "phone": "112", "id": "" }));
    }
}
