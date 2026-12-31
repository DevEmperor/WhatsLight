//! The chat list: order, filters, search and what each row shows.

use engine::archive::Starred;
use engine::i18n::Locale;
use engine::markup;
use engine::model::{Chat, ChatActivity, ChatKind, Delivery, Message, phone_of};
use engine::more::Mark;
use engine::util;
use serde::Serialize;

use crate::app::App;
use crate::language::{counted, locale, say, tr};
use crate::output::Line;
use crate::panes::MAIN;
use crate::text::one_line;

fn no(value: &bool) -> bool {
    !value
}

/// One row of the chat list. Rows for contacts, messages and headings of a search have the same shape.
#[derive(Default, Serialize)]
pub(crate) struct Row {
    pub key: String,
    /// "chat", "contact", "message" or "heading"
    pub kind: &'static str,
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "no")]
    pub group: bool,
    pub time: String,
    /// "Anna:" or "Draft:"
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sender: String,
    pub text: String,
    /// Symbol before the text, for example "photo"
    #[serde(skip_serializing_if = "str::is_empty")]
    pub symbol: &'static str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub status: &'static str,
    /// "typing…" replaces the text
    #[serde(skip_serializing_if = "String::is_empty")]
    pub activity: String,
    pub unread: u32,
    #[serde(skip_serializing_if = "no")]
    pub marked: bool,
    #[serde(skip_serializing_if = "no")]
    pub mentioned: bool,
    #[serde(skip_serializing_if = "no")]
    pub muted: bool,
    #[serde(skip_serializing_if = "no")]
    pub pinned: bool,
    #[serde(skip_serializing_if = "no")]
    pub archived: bool,
    #[serde(skip_serializing_if = "no")]
    pub favorite: bool,
    #[serde(skip_serializing_if = "no")]
    pub blocked: bool,
    #[serde(skip_serializing_if = "no")]
    pub draft: bool,
    #[serde(skip_serializing_if = "no")]
    pub leavable: bool,
    #[serde(skip_serializing_if = "no")]
    pub channel: bool,
    /// A channel of our own
    #[serde(skip_serializing_if = "no")]
    pub runs: bool,
    #[serde(skip_serializing_if = "no")]
    pub locked: bool,
    #[serde(skip_serializing_if = "no")]
    pub me: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lists: Vec<String>,
    /// Somebody waits for an answer of ours
    #[serde(skip_serializing_if = "no")]
    pub waits: bool,
    /// The others have not heard that we read it
    #[serde(skip_serializing_if = "no")]
    pub untold: bool,
    /// Open in a window of its own
    #[serde(skip_serializing_if = "no")]
    pub apart: bool,
    /// When the reminder comes: the next one in a chat, or that of a message
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reminder: String,
    /// Its time has come
    #[serde(skip_serializing_if = "no")]
    pub due: bool,
    /// The reminder of the chat as a whole: {at, time, due}
    #[serde(skip_serializing_if = "Option::is_none")]
    pub come_back: Option<serde_json::Value>,
    /// A voice message nobody listened to yet: we did not, or the others did not listen to ours
    #[serde(skip_serializing_if = "no")]
    pub unheard: bool,
    /// Colours of the tags of a message
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
    #[serde(skip_serializing_if = "no")]
    pub starred: bool,
    /// The found message, to open the chat there
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Where the search words are in the text: start and length in UTF-16 units
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub found: Vec<(usize, usize)>,
}

pub(crate) fn status(delivery: Delivery) -> &'static str {
    match delivery {
        Delivery::None => "",
        Delivery::Pending => "pending",
        Delivery::Sent => "sent",
        Delivery::Delivered => "delivered",
        Delivery::Read | Delivery::Played => "read",
        Delivery::Failed => "failed",
    }
}

impl App {
    /// What the ticks of an own message say. With read receipts off in the account, WhatsApp still passes on those of
    /// others and leaves it to the app not to show them. Groups and heard voice messages always tell.
    pub(crate) fn ticks(&self, chat: &str, delivery: Delivery) -> &'static str {
        let hidden = self.receipts_off
            && delivery == Delivery::Read
            && ChatKind::from_id(chat) == ChatKind::Direct
            && !self.is_me(chat);
        status(if hidden { Delivery::Delivered } else { delivery })
    }
}

fn unheard(symbol: &str, status: Delivery) -> bool {
    symbol == "mic" && status != Delivery::Played
}

/// A line that begins with a label of the engine, such as "Disappearing messages: 7 days", in the language of the app.
fn in_our_language(summary: &str) -> String {
    let timer = |locale, seconds| util::disappearing_line(locale, Some(seconds)).unwrap_or_default();
    match [0, 86_400, 604_800, 7_776_000].into_iter().find(|seconds| timer(Locale::English, *seconds) == summary) {
        Some(seconds) => timer(locale(), seconds),
        None if summary == "Group invite" => tr("Group invite").to_owned(),
        None => engine::model::localized_summary(locale(), summary).into_owned(),
    }
}

/// Splits "Photo: at the lake" into the symbol of a photo and the words. Without own words the label stays. The archive
/// has the labels in English.
pub(crate) fn symbol(summary: &str) -> (&'static str, String) {
    const LABELS: [(&str, &str); 23] = [
        ("Group invite", "group"),
        ("Photo", "photo"),
        ("Video message", "video"),
        ("Video call", "videocall"),
        ("Voice call", "call"),
        ("Missed voice call", "call-missed"),
        ("Missed video call", "videocall-missed"),
        ("Video", "video"),
        ("GIF", "gif"),
        ("Voice message", "mic"),
        ("Audio", "headphones"),
        ("Document", "document"),
        ("Sticker pack", "sticker"),
        ("Sticker", "sticker"),
        ("Location", "location"),
        ("Live location", "location"),
        ("Contact", "person"),
        ("Poll", "poll"),
        ("This message was deleted", "deleted"),
        ("View once", "view-once"),
        ("Message on your phone", "phone"),
        ("Disappearing messages", "timer"),
        ("Unsupported message", "deleted"),
    ];
    // What the engine cannot show by itself has cards of our own
    if let Some(what) = summary.strip_prefix("Unsupported message (").and_then(|rest| rest.strip_suffix(')')) {
        let (symbol, words) = match what {
            "event" => ("calendar", tr("Event")),
            "group invite" => ("group", tr("Group invite")),
            "channel invite" => ("channels", tr("Channel admin invite")),
            "product" => ("storefront", tr("Product")),
            "payment" => ("deleted", tr("Payment")),
            "call" => ("call", tr("Scheduled call")),
            "message" => ("phone", tr("Open your phone to see this message")),
            engine::model::WAITING_FOR_MESSAGE => ("timer", tr("Waiting for this message")),
            _ => ("", ""),
        };
        if !words.is_empty() {
            return (symbol, words.to_owned());
        }
    }
    for (label, symbol) in LABELS {
        let Some(rest) = summary.strip_prefix(label) else { continue };
        if rest.is_empty() || rest == " ended" || symbol == "view-once" {
            return (symbol, in_our_language(summary));
        }
        if let Some(words) = rest.strip_prefix(": ") {
            // The question of a poll, a caption or a file name says it all
            return (symbol, if symbol == "timer" { in_our_language(summary) } else { words.to_owned() });
        }
        if rest.starts_with(" (") {
            // A voice message shows its length
            let inner = rest.trim_start_matches(" (").trim_end_matches(')');
            return (symbol, if symbol == "mic" { inner.to_owned() } else { in_our_language(summary) });
        }
    }
    ("", summary.to_owned())
}

/// Brings the words that were found into the visible part of a long message. It begins a word or two before them, in a
/// narrow list there is not much room.
fn excerpt(text: String, query: &str) -> String {
    let lower = text.to_lowercase();
    match lower.find(&query.to_lowercase()) {
        Some(at) if at > 20 && lower.len() == text.len() && text.is_char_boundary(at) => {
            let from = text[..at].char_indices().rev().nth(13).map_or(0, |(index, _)| index);
            let from = text[from..at].find(' ').map_or(from, |space| from + space + 1);
            format!("…{}", &text[from..])
        }
        _ => text,
    }
}

/// Where words of a search are in a text, ignoring case.
fn occurrences(text: &str, query: &str) -> Vec<(usize, usize)> {
    let lower = text.to_lowercase();
    // Lowercase letters of another length would shift every position after them
    if query.is_empty() || lower.len() != text.len() {
        return Vec::new();
    }
    let query = query.to_lowercase();
    lower
        .match_indices(&query)
        .take(8)
        .filter(|(at, _)| text.is_char_boundary(*at) && text.is_char_boundary(at + query.len()))
        .map(|(at, _)| {
            (text[..at].encode_utf16().count(), text[at..at + query.len()].encode_utf16().count())
        })
        .collect()
}

/// A chat that fits what somebody typed into the start menu.
#[derive(Serialize)]
pub(crate) struct Found {
    account: String,
    chat: String,
    pub title: String,
    text: String,
    picture: Option<std::path::PathBuf>,
    unread: bool,
    /// 1 for the whole name
    pub score: f64,
    #[serde(skip)]
    pub at: i64,
}

/// How well a name fits a query, both as search keys.
fn fits(name: &str, needle: &str) -> Option<f64> {
    if name.trim() == needle {
        Some(1.0)
    } else if name.starts_with(needle) {
        Some(0.9)
    } else if name.split(|c: char| !c.is_alphanumeric()).any(|word| word.starts_with(needle)) {
        Some(0.8)
    } else {
        // Two letters are in almost every name
        (needle.chars().count() > 2 && util::search_matches(name, needle)).then_some(0.5)
    }
}

impl App {
    /// All chats somebody may forward something to, for a window that has no list itself.
    fn recent_rows(&self) -> Vec<Line> {
        let now = util::now();
        let hidden = |chat: &Chat| chat.locked || chat.archived || chat.is_parent_group || chat.id.ends_with("@broadcast");
        let mut chats: Vec<&Chat> = self.chats.iter().filter(|chat| !hidden(chat) && !chat.never_messaged()).collect();
        chats.sort_by(|a, b| b.last_activity.cmp(&a.last_activity).then_with(|| a.id.cmp(&b.id)));
        chats.into_iter().map(|chat| self.chat_row(chat, now)).map(|row| Line::new(&row.key, &row)).collect()
    }

    pub(crate) fn chat_rows(&mut self) -> (String, Vec<Line>) {
        if self.pane != MAIN {
            return ("recent".into(), self.recent_rows());
        }
        let query = self.search.trim().to_owned();
        if !self.search_kind.is_empty() {
            let rows = self.search_hits.iter().filter(|hit| self.chat(&hit.chat).is_some_and(|chat| !chat.locked));
            let rows = rows.take(300).map(|hit| self.hit_row(hit, &query)).map(|row| Line::new(row.key.clone(), &row));
            return (format!("search {} {query}", self.search_kind), rows.collect());
        }
        if !query.is_empty() {
            return (format!("search {query}"), self.search_rows(&query));
        }
        let now = util::now();
        let of = if self.show_archived {
            "archived".into()
        } else if self.page == "locked" {
            "locked".into()
        } else if self.page == "channels" {
            "channels".into()
        } else {
            self.settings.filter.clone()
        };
        let mut chats: Vec<&Chat> = self.chats.iter().filter(|chat| self.listed(chat)).collect();
        chats.sort_by(|a, b| {
            let recent = |chat: &Chat| chat.last_activity;
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| match (a.pinned && b.pinned, of == "favorites") {
                    (true, _) => b.pinned_at.cmp(&a.pinned_at),
                    (_, true) => a.favorite_position.cmp(&b.favorite_position),
                    _ => recent(b).cmp(&recent(a)),
                })
                .then_with(|| a.id.cmp(&b.id))
        });
        let rows = chats.into_iter().map(|chat| self.chat_row(chat, now)).map(|row| Line::new(&row.key, &row)).collect();
        (of, rows)
    }

    /// Whether a chat belongs in the list that is shown now.
    fn listed(&self, chat: &Chat) -> bool {
        if self.page == "locked" {
            return chat.locked && self.may_show(true);
        }
        if chat.locked || chat.is_parent_group || chat.id.ends_with("@broadcast") || chat.archived != self.show_archived {
            return false;
        }
        if self.show_archived {
            return true;
        }
        if self.page == "channels" {
            return chat.is_channel();
        }
        let open = self.open_chat.as_deref() == Some(chat.id.as_str());
        // People from the address book nobody ever wrote to
        let stranger = chat.kind == ChatKind::Direct
            && chat.never_messaged()
            && !chat.pinned
            && !chat.favorite
            && !chat.looks_unread()
            && !self.drafts.contains_key(&chat.id);
        if stranger && !open {
            return false;
        }
        match self.settings.filter.as_str() {
            "unread" => !chat.is_channel() && (chat.looks_unread() || self.kept_unread.contains(&chat.id)),
            "unanswered" => self.waits(chat),
            "favorites" => chat.favorite && !chat.is_channel(),
            "groups" => chat.is_group(),
            filter => match filter.strip_prefix("list ") {
                Some(list) => chat.labels.iter().any(|label| label == list),
                None => !chat.is_channel(),
            },
        }
    }

    pub(crate) fn chat_row(&self, chat: &Chat, now: i64) -> Row {
        let mut row = Row {
            key: chat.id.clone(),
            kind: "chat",
            id: chat.id.clone(),
            title: self.title(chat),
            group: chat.is_group(),
            unread: chat.unread,
            marked: chat.marked_unread && chat.unread == 0,
            mentioned: chat.unread_mention.is_some(),
            muted: chat.muted(now),
            pinned: chat.pinned,
            archived: chat.archived,
            favorite: chat.favorite,
            blocked: self.blocklist.contains(&chat.id),
            leavable: chat.can_leave(&self.our_ids()),
            channel: chat.is_channel(),
            runs: chat.is_channel() && self.runs_channel(&chat.id),
            locked: chat.locked,
            me: self.is_me(&chat.id),
            lists: chat.labels.clone(),
            activity: self.activity(chat, true),
            waits: self.waits(chat),
            untold: chat.untold,
            apart: self.pane_of(&chat.id).is_some_and(|pane| pane != MAIN),
            come_back: self.reminder_of_chat(&chat.id),
            ..Row::default()
        };
        if let Some((words, due)) = self.reminder_in(&chat.id) {
            (row.reminder, row.due) = (words, due);
        }
        if chat.last_activity > 0 {
            row.time = util::chat_stamp(locale(), chat.last_activity);
        }
        let open = self.pane_of(&chat.id).is_some();
        if let Some(draft) = self.drafts.get(&chat.id).filter(|draft| !open && !draft.trim().is_empty()) {
            row.draft = true;
            row.sender = tr("Draft:").into();
            row.text = one_line(&markup::plain(draft, &[]));
            return row;
        }
        if let Some(last) = &chat.last {
            // Only labels like "Photo" become symbols, never words somebody typed
            let (symbol, text) = if last.labelled { symbol(&last.full) } else { ("", last.full.clone()) };
            row.symbol = symbol;
            row.unheard = unheard(symbol, last.status);
            row.text = one_line(&self.name_tokens(&markup::plain(&text, &[])));
            if last.from_me {
                row.status = if symbol.contains("call") || symbol == "deleted" || symbol == "timer" { "" } else { self.ticks(&chat.id, last.status) };
                if symbol == "deleted" {
                    row.text = tr("You deleted this message").into();
                }
            } else if chat.is_group() && symbol != "timer" {
                row.sender = format!("{}:", self.short(&last.sender, last.sender_name.as_deref()));
            }
        }
        row
    }

    /// "typing…" or "Anna is typing…". `row` is for the list, where groups name the person too.
    pub(crate) fn activity(&self, chat: &Chat, row: bool) -> String {
        let Some(typing) = self.typing.get(&chat.id).filter(|typing| !typing.is_empty()) else {
            return String::new();
        };
        if !chat.is_group() {
            return match typing[0].activity {
                ChatActivity::Typing => tr("typing…").into(),
                ChatActivity::RecordingAudio => tr("recording audio…").into(),
            };
        }
        match typing.as_slice() {
            [one] => {
                let who = self.short(&one.sender, None);
                match one.activity {
                    ChatActivity::Typing => say!("{who} is typing…", who),
                    ChatActivity::RecordingAudio => say!("{who} is recording audio…", who),
                }
            }
            [one, two] if !row => {
                say!("{one} and {two} are typing…", one = self.short(&one.sender, None), two = self.short(&two.sender, None))
            }
            several => counted(several.len() as u64, "1 person is typing…", "{n} people are typing…"),
        }
    }

    /// Chats for the start menu, by the beginnings of the words in their names. Locked ones are never among them.
    pub(crate) fn lookup(&self, query: &str, several: bool) -> Vec<Found> {
        let needle = util::search_key(query.trim());
        if needle.chars().count() < 2 {
            return Vec::new();
        }
        let chats = self.chats.iter().filter(|chat| !chat.locked && !chat.is_parent_group && !chat.never_messaged());
        chats
            .filter_map(|chat| {
                let title = self.title(chat);
                let score = fits(&util::search_key(title.trim_start_matches('~')), &needle)?;
                let kind = if chat.is_channel() { tr("Channel") } else if chat.is_group() { tr("Group") } else { tr("Chat") };
                let account = Some(self.out.label.as_str()).filter(|label| several && !label.is_empty());
                let file = self.dirs.avatar_file(&chat.id, false);
                Some(Found {
                    account: self.out.account.clone(),
                    chat: chat.id.clone(),
                    title,
                    text: account.map_or(kind.to_owned(), |account| format!("{kind} • {account}")),
                    picture: file.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(file),
                    unread: chat.looks_unread(),
                    score,
                    at: chat.last_activity,
                })
            })
            .collect()
    }

    fn search_rows(&mut self, query: &str) -> Vec<Line> {
        let needle = util::search_key(query);
        let digits: String = query.chars().filter(char::is_ascii_digit).collect();
        let by_number = |id: &str| digits.len() >= 3 && phone_of(id).is_some_and(|phone| phone.contains(&digits));
        // Both sides without capitals and accents
        let named = |name: &str| util::search_matches(&util::search_key(name.trim_start_matches('~')), &needle);
        let now = util::now();
        let heading = |title: &str| {
            let row = Row { key: format!("heading {title}"), kind: "heading", title: title.into(), ..Row::default() };
            Line::new(row.key.clone(), &row)
        };
        let mut lines = Vec::new();

        let mut chats: Vec<(&Chat, String)> = self
            .chats
            .iter()
            .filter(|chat| !chat.locked && !chat.is_parent_group && !chat.never_messaged())
            .map(|chat| (chat, self.title(chat)))
            .filter(|(chat, title)| named(title) || by_number(&chat.id))
            .collect();
        chats.sort_by_key(|(chat, _)| std::cmp::Reverse(chat.last_activity));
        if !chats.is_empty() {
            lines.push(heading(tr("Chats")));
            for (chat, title) in chats.into_iter().take(50) {
                let mut row = self.chat_row(chat, now);
                row.found = Vec::new();
                row.title = title;
                lines.push(Line::new(&row.key, &row));
            }
        }

        let mut people: Vec<(String, String)> = self
            .contacts
            .values()
            .filter(|contact| phone_of(&contact.id).is_some() && !self.is_me(&contact.id))
            .filter(|contact| self.chat(&contact.id).is_none_or(Chat::never_messaged))
            .filter_map(|contact| Some((contact.id.clone(), contact.label()?)))
            .filter(|(id, name)| named(name) || by_number(id))
            .collect();
        people.sort_by_key(|(_, name)| name.to_lowercase());
        if !people.is_empty() {
            lines.push(heading(tr("Contacts")));
            for (id, title) in people.into_iter().take(30) {
                let text = phone_of(&id).map(util::phone).unwrap_or_default();
                let row = Row { key: format!("contact {id}"), kind: "contact", id, title, text, ..Row::default() };
                lines.push(Line::new(row.key.clone(), &row));
            }
        }

        let hits: Vec<&Message> = self
            .search_hits
            .iter()
            .filter(|hit| self.chat(&hit.chat).is_some_and(|chat| !chat.locked))
            .take(200)
            .collect();
        if self.search_hits_for == query && !hits.is_empty() {
            lines.push(heading(tr("Messages")));
            for hit in hits {
                let row = self.hit_row(hit, query);
                lines.push(Line::new(row.key.clone(), &row));
            }
        }
        lines
    }

    fn hit_row(&self, hit: &Message, query: &str) -> Row {
        let chat = self.chat(&hit.chat);
        // A voice message is found by what was said in it
        let spoken = self
            .transcripts
            .get(&hit.id)
            .map(|spoken| &spoken.text)
            .filter(|spoken| !query.is_empty() && spoken.to_lowercase().contains(&query.to_lowercase()));
        let symbol = if spoken.is_some() { "mic" } else { "" };
        let text = excerpt(spoken.cloned().unwrap_or_else(|| self.plain(hit)), query);
        let sender = if hit.from_me {
            tr("You:").into()
        } else if chat.is_some_and(Chat::is_group) {
            format!("{}:", self.short(&hit.sender, hit.sender_name.as_deref()))
        } else {
            String::new()
        };
        Row {
            key: format!("message {} {}", hit.chat, hit.id),
            kind: "message",
            id: hit.chat.clone(),
            message: hit.id.clone(),
            title: self.title_of(&hit.chat),
            group: chat.is_some_and(Chat::is_group),
            time: util::chat_stamp(locale(), hit.timestamp),
            found: occurrences(&text, query),
            symbol,
            unheard: unheard(symbol, hit.status),
            sender,
            text,
            ..Row::default()
        }
    }

    /// Results of the search inside one chat.
    pub(crate) fn chat_search_rows(&self) -> Vec<Line> {
        let query = self.chat_search.trim();
        self.chat_search_hits
            .iter()
            .map(|hit| {
                let mut row = self.hit_row(hit, query);
                row.title = if hit.from_me { tr("You").into() } else { self.person(&hit.sender, hit.sender_name.as_deref()) };
                row.sender = String::new();
                row.status = if hit.from_me { self.ticks(&hit.chat, hit.status) } else { "" };
                Line::new(row.key.clone(), &row)
            })
            .collect()
    }

    /// The starred messages, those with a reminder or those with a tag, whatever its page shows.
    pub(crate) fn starred_rows(&self) -> Vec<Line> {
        // Without a message it is a chat as a whole
        let shown: Vec<(&str, Option<&Message>)> = match self.keep.kind.as_str() {
            "" => self.starred.iter().map(|star| (star.message.chat.as_str(), Some(&star.message))).collect(),
            "reminders" => self.keep.reminders.iter().map(|one| (one.chat.as_str(), one.message.as_ref())).collect(),
            _ => self.keep.with_mark.iter().map(|one| (one.message.chat.as_str(), Some(&one.message))).collect(),
        };
        shown
            .into_iter()
            .filter(|(chat, _)| self.chat(chat).is_none_or(|chat| self.may_show(chat.locked)))
            .map(|(chat, message)| {
                let Some(message) = message else { return self.come_back_row(chat) };
                let mut row = self.hit_row(message, "");
                let (reminder, marks) = self.kept_view(message);
                if let Some(reminder) = reminder {
                    row.reminder = reminder["time"].as_str().unwrap_or_default().to_owned();
                    row.due = reminder["due"] == true;
                }
                row.marks = marks.into_iter().cloned().collect();
                row.starred = self.stars.get(&message.chat).is_some_and(|stars| stars.contains(&message.id));
                let chat = self.title_of(&message.chat);
                row.title = if message.from_me {
                    format!("{} › {chat}", tr("You"))
                } else if row.group {
                    format!("{} › {chat}", self.person(&message.sender, message.sender_name.as_deref()))
                } else {
                    format!("{chat} › {}", tr("You"))
                };
                let (symbol, text) = match &message.content {
                    engine::model::Content::Text { .. } => ("", row.text),
                    _ => symbol(&row.text),
                };
                (row.symbol, row.text, row.sender) = (symbol, text, String::new());
                row.unheard = unheard(symbol, message.status);
                Line::new(row.key.clone(), &row)
            })
            .collect()
    }

    /// A chat somebody wants to come back to, between the messages.
    fn come_back_row(&self, id: &str) -> Line {
        let come_back = self.reminder_of_chat(id).unwrap_or_default();
        let row = Row {
            key: format!("chat {id}"),
            kind: "message",
            id: id.to_owned(),
            title: self.title_of(id),
            group: self.chat(id).is_some_and(Chat::is_group),
            channel: self.chat(id).is_some_and(Chat::is_channel),
            text: tr("The whole chat").into(),
            reminder: come_back["time"].as_str().unwrap_or_default().to_owned(),
            due: come_back["due"] == true,
            come_back: Some(come_back),
            ..Row::default()
        };
        Line::new(row.key.clone(), &row)
    }

    /// The same for the drawer of one chat, whose name is above them already.
    pub(crate) fn chat_starred_rows(&self) -> Vec<Line> {
        self.chat_starred
            .iter()
            .map(|Starred { message, .. }| {
                let mut row = self.hit_row(message, "");
                // The picture of who wrote it
                row.id = if message.from_me { self.me.clone().unwrap_or_default() } else { message.sender.clone() };
                row.title = if message.from_me {
                    tr("You").into()
                } else if std::mem::take(&mut row.group) {
                    self.person(&message.sender, message.sender_name.as_deref())
                } else {
                    self.title_of(&message.chat)
                };
                let (symbol, text) = match &message.content {
                    engine::model::Content::Text { .. } => ("", row.text),
                    _ => symbol(&row.text),
                };
                (row.symbol, row.text, row.sender) = (symbol, text, String::new());
                row.unheard = unheard(symbol, message.status);
                Line::new(row.key.clone(), &row)
            })
            .collect()
    }

    /// Everybody a chat can be started with, for "New chat", "Forward" and groups.
    pub(crate) fn contact_rows(&self) -> Vec<Line> {
        #[derive(Serialize)]
        struct Person<'a> {
            id: &'a str,
            title: String,
            text: String,
            letter: String,
            phone: String,
            #[serde(skip_serializing_if = "no")]
            me: bool,
        }
        let mut people: Vec<(String, String)> = self
            .contacts
            .values()
            .filter(|contact| contact.full_name.as_deref().is_some_and(|name| !name.trim().is_empty()))
            .filter(|contact| phone_of(&contact.id).is_some() && !self.is_me(&contact.id))
            .map(|contact| (contact.id.clone(), contact.full_name.clone().unwrap_or_default()))
            .collect();
        people.sort_by_cached_key(|(id, name)| (util::search_key(name), id.clone()));
        let mut lines = Vec::with_capacity(people.len() + 1);
        if let Some(me) = &self.me {
            let person = Person {
                id: me,
                title: self.title_of(me),
                text: tr("Message yourself").into(),
                letter: String::new(),
                phone: phone_of(me).map(util::phone).unwrap_or_default(),
                me: true,
            };
            lines.push(Line::new(me, &person));
        }
        for (id, title) in &people {
            let letter = util::search_key(title).chars().next().filter(|c| c.is_alphabetic());
            let person = Person {
                id,
                title: title.clone(),
                text: self.contacts.get(id).and_then(|contact| contact.push_name.clone()).map_or_else(
                    || phone_of(id).map(util::phone).unwrap_or_default(),
                    |name| format!("~{name}"),
                ),
                letter: letter.map_or("#".into(), |letter| letter.to_uppercase().to_string()),
                phone: phone_of(id).map(util::phone).unwrap_or_default(),
                me: false,
            };
            lines.push(Line::new(id, &person));
        }
        lines
    }

    /// Keeps track of what came while nobody looked. `looking` is whether somebody does now.
    pub(crate) fn settle_unseen(&mut self, looking: bool) {
        if looking {
            self.unseen.clear();
        } else if self.chats.is_empty() {
            // They are still being loaded
            return;
        } else if !self.unseen.is_empty() {
            let now = util::now();
            let mut unseen = std::mem::take(&mut self.unseen);
            // Some were read on the phone, or in a window of their own
            unseen.retain(|id, _| !self.sees(id) && self.chat(id).is_some_and(|chat| is_told(chat, now)));
            self.unseen = unseen;
        }
        let known = self.settings.unseen_since.get(&self.out.account).copied();
        let first = self.unseen.values().min().copied();
        let settled = match (known, first) {
            (Some(known), Some(first)) => known <= first,
            _ => known == first,
        };
        if !settled {
            let mut all = self.settings.unseen_since.clone();
            all.remove(&self.out.account);
            all.extend(first.map(|first| (self.out.account.clone(), first)));
            self.change_setting("unseen_since", serde_json::json!(all));
        }
    }

    /// After a start: what came before it and nobody saw.
    pub(crate) fn find_unseen(&mut self) {
        let Some(since) = self.settings.unseen_since.get(&self.out.account).copied() else { return };
        let now = util::now();
        for chat in self.chats.iter().filter(|chat| chat.last_activity >= since && is_told(chat, now)) {
            self.unseen.entry(chat.id.clone()).or_insert(chat.last_activity);
        }
    }

    /// Where something happened last, for the menu of the tray.
    pub(crate) fn recent_chats(&self) -> serde_json::Value {
        let shown = |chat: &&Chat| !chat.locked && !chat.archived && !chat.is_channel() && !chat.is_parent_group && !chat.never_messaged();
        let mut chats: Vec<&Chat> = self.chats.iter().filter(shown).collect();
        chats.sort_unstable_by_key(|chat| std::cmp::Reverse(chat.last_activity));
        let row = |chat: &Chat| serde_json::json!({ "id": chat.id, "title": self.title(chat), "group": chat.is_group(), "unread": chat.unread });
        chats.into_iter().take(8).map(row).collect()
    }

    /// Numbers for the navigation bar and the tray.
    pub(crate) fn counters(&self) -> serde_json::Value {
        let now = util::now();
        let mut counts = [0_u32; 5];
        let [chats, messages, favorites, groups, archived] = &mut counts;
        for chat in self.chats.iter().filter(|chat| chat.looks_unread() && !chat.locked && !chat.is_channel()) {
            if chat.archived {
                *archived += 1;
                continue;
            }
            *chats += 1;
            *favorites += u32::from(chat.favorite);
            *groups += u32::from(chat.is_group());
            if is_told(chat, now) {
                *messages += chat.unread.max(1);
            }
        }
        serde_json::json!({
            "chats": chats, "messages": messages, "favorites": favorites, "groups": groups, "archived": archived,
            "archivedChats": self.chats.iter().filter(|chat| chat.archived && !chat.locked).count(),
            "lockedChats": self.chats.iter().filter(|chat| chat.locked).count(),
            "lists": self.more.lists.iter().map(|list| {
                let unread = self.chats.iter().filter(|chat| {
                    chat.looks_unread() && !chat.locked && !chat.archived && chat.labels.contains(&list.id)
                });
                (list.id.clone(), unread.count())
            }).collect::<std::collections::HashMap<_, _>>(),
            "unanswered": self.chats.iter().filter(|chat| self.waits(chat)).count(),
            "missedCalls": self.missed_calls(),
            "status": self.unseen_statuses(),
        })
    }
}

/// Whether the tray and the task bar mention the unread messages of a chat.
fn is_told(chat: &Chat, now: i64) -> bool {
    chat.looks_unread() && !chat.locked && !chat.archived && !chat.is_channel() && !chat.muted(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_become_symbols_and_words_stay() {
        for (summary, expected, text) in [
            ("Photo", "photo", "Photo"),
            ("Photo: at the lake", "photo", "at the lake"),
            ("Voice message (0:12)", "mic", "0:12"),
            ("Document: plan.pdf", "document", "plan.pdf"),
            ("Missed voice call", "call-missed", "Missed voice call"),
            ("Voice call (2 min)", "call", "Voice call (2 min)"),
            ("Video call", "videocall", "Video call"),
            ("Photography is nice", "", "Photography is nice"),
            ("Live location ended", "location", "Live location ended"),
            ("Unsupported message (event)", "calendar", "Event"),
            ("Group invite: Poetry nights", "group", "Poetry nights"),
            ("Group invite", "group", "Group invite"),
            (
                "Unsupported message (Waiting for this message. Open WhatsApp on your phone)",
                "timer",
                "Waiting for this message",
            ),
        ] {
            assert_eq!(symbol(summary), (expected, text.to_owned()), "{summary}");
        }
    }

    #[test]
    fn a_microphone_stands_out_until_somebody_listened() {
        assert!(unheard("mic", Delivery::Read));
        assert!(!unheard("mic", Delivery::Played));
        assert!(!unheard("photo", Delivery::Read));
    }

    #[test]
    fn found_words_are_marked_in_utf16() {
        assert_eq!(occurrences("😀 Lake and lake", "lake"), [(3, 4), (12, 4)]);
        assert!(occurrences("text", "").is_empty());
    }

    #[test]
    fn found_words_come_into_view() {
        let cut = |text: &str, query| excerpt(text.to_owned(), query);
        assert_eq!(cut("Lunch at the lake", "lake"), "Lunch at the lake");
        assert_eq!(cut("10:30 summit, 13:00 lunch at the Lake, 17:20 train", "lake"), "…lunch at the Lake, 17:20 train");
        assert_eq!(cut("Straßenbahnhaltestellenschild", "schild"), "…hnhaltestellenschild");
        assert_eq!(cut("A long text without the word", "boat"), "A long text without the word");
    }

    #[test]
    fn the_start_menu_puts_the_whole_name_first() {
        for (name, needle, score) in [
            ("emma", "emma", Some(1.0)),
            ("emma clarke", "emma", Some(0.9)),
            ("aunt emma", "em", Some(0.8)),
            ("weekend hike 🥾", "hike", Some(0.8)),
            ("weekend hike 🥾", "we hi", Some(0.5)),
            ("emma", "mm", None),
            ("hammer", "amm", Some(0.5)),
            ("noah", "emma", None),
        ] {
            assert_eq!(fits(name, needle), score, "{name}, {needle}");
        }
    }
}
