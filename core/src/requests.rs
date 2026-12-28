//! What the window asks for.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use engine::backend::Command;
use engine::group_admin::{MemberChange, Permission};
use engine::model::{Content, Gif, InviteTarget, MediaState, MentionRef, PinDuration, PollDraft, ReplyTarget};
use engine::more::{Ask, FileSet, Hunt, SetFile};
use engine::{opener, util};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::{App, Info, Invite};
use crate::extra::Extra;
use crate::held::HeldRequest;
use crate::keep::KeepRequest;
use crate::media::MediaRequest;
use crate::names::LOCALE;
use crate::panes::MAIN;
use crate::settings::KeptGif;
use crate::stickers::StickerRequest;
use crate::timeline::{Divider, caption, caption_mut};

/// How long a file that nobody had is not asked for again without a click
const LOST: Duration = Duration::from_secs(30 * 60);
/// How many messages a search in a chat finds at most
const CHAT_HITS: usize = 200;

#[derive(Debug, Deserialize)]
pub(crate) struct OutFile {
    path: PathBuf,
    #[serde(default)]
    caption: String,
    #[serde(default)]
    gif: bool,
    #[serde(default)]
    note: bool,
}

/// A person mentioned in the composer:"@Anna" in the text stands for this id.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Mentioned {
    pub id: String,
    pub name: String,
}

/// The answered message, and its chat if that is another one.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Reply {
    pub id: String,
    #[serde(default)]
    pub chat: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum Request {
    /// The window is in front and used
    Focus { on: bool },
    Resumed,
    Page { name: String },
    Set { key: String, value: Value },

    // Lists
    /// `kind` as in [`Hunt`], only words if it is empty
    Search { text: String, #[serde(default)] kind: String },
    SearchChat { text: String, #[serde(default)] day: i64, #[serde(default)] kind: String, #[serde(default)] sender: String },
    Avatar { id: String },
    /// The one that is sharp in a large place
    AvatarLarge { id: String },
    AvatarFull { id: String },

    // One chat
    OpenChat { chat: String, #[serde(default)] message: Option<String> },
    /// In a window that shows nothing else, see `panes.rs`
    OwnWindow { chat: String },
    CloseChat,
    LoadOlder,
    GoTo { message: String },
    /// To the first message of the day this moment is in
    GoToDay { at: i64 },
    /// A message came into view and may need its file
    Want { message: String },
    Unfold { message: String },
    Compose { chat: String, text: String },
    DropPreview,
    SendText {
        chat: String,
        text: String,
        #[serde(default)]
        reply: Option<Reply>,
        #[serde(default)]
        mentions: Vec<Mentioned>,
    },
    Edit { chat: String, message: String, text: String, #[serde(default)] mentions: Vec<Mentioned> },
    EditSource { message: String },
    SendFiles {
        chat: String,
        files: Vec<OutFile>,
        #[serde(default)]
        documents: bool,
        #[serde(default)]
        view_once: bool,
        #[serde(default)]
        reply: Option<Reply>,
        #[serde(default)]
        mentions: Vec<Mentioned>,
    },
    SendLocation { chat: String, latitude: f64, longitude: f64 },
    SendPoll { chat: String, question: String, options: Vec<String>, several: bool },
    Vote { message: String, choices: Vec<usize> },
    CancelUpload { id: u64 },
    PressButton { message: String, button: usize, #[serde(default)] choice: Option<usize> },

    // Messages
    React { message: String, emoji: String },
    Star { messages: Vec<String>, on: bool },
    /// The starred messages of one chat, for the drawer
    StarredIn { chat: String },
    PinMessage { message: String, on: bool },
    Delete { messages: Vec<String>, #[serde(default)] everyone: bool },
    Forward { messages: Vec<String>, chats: Vec<String> },
    ForwardLimit { messages: Vec<String> },
    Copy { messages: Vec<String> },
    Receipts { message: String },
    Reactions { message: String },
    Votes { message: String },
    Download {
        message: String,
        /// Whoever asks says it if nothing comes
        #[serde(default)]
        quiet: bool,
    },
    /// The clip of a photo or the sound of a sticker
    Motion { message: String },
    /// PDFs are read in the window, unless another program is asked for
    Open { message: String, #[serde(default)] outside: bool },
    ShowInFolder { message: String },
    SaveAs { message: String },
    /// `sure` opens an address that only looks like another one
    OpenLink { link: String, #[serde(default)] sure: bool },
    /// Something was pasted that may hold addresses with marks of who shared them
    Pasted { text: String },
    /// Pictures and videos around one message, for the viewer
    Gallery { message: String },

    // Voice
    Play { message: String },
    Seek { message: String, to: f32 },
    StopVoice,
    /// The next of the usual speeds, or one step faster (1) or slower (-1)
    Speed { #[serde(default)] by: i32 },
    Transcribe { message: String },
    StopTranscribing { message: String },
    /// Goes on with what waited for the model
    LoadModel { model: String },
    CancelModel,
    FindCards,
    DeleteModel { model: String },
    ForgetTranscripts,
    Record,
    /// Records a status update. It goes out with "send_recording" like a voice message
    RecordStatus,
    PauseRecording,
    HearRecording { #[serde(default)] to: Option<f32> },
    CancelRecording,
    SendRecording {
        #[serde(default)]
        reply: Option<Reply>,
        #[serde(default)]
        once: bool,
        /// Colour behind a status update
        #[serde(default)]
        background: u32,
    },

    // Chats
    MarkRead { chat: String },
    MarkUnread { chat: String },
    MarkAllRead,
    Pin { chat: String, on: bool },
    Archive { chat: String, on: bool },
    Favorite { chat: String, on: bool },
    /// Seconds from now, 0 for always, nothing to unmute
    Mute { chat: String, #[serde(default)] seconds: Option<i64> },
    ClearChat { chat: String },
    DeleteChat { chat: String },
    LeaveChat { chat: String },
    Block { chat: String, on: bool },
    Disappearing { chat: String, seconds: u32 },

    // Details, people, groups
    Info { chat: String },
    CloseInfo,
    SaveContact { id: String, name: String, #[serde(default)] phone: bool },
    NewContact {
        phone: String,
        #[serde(default)]
        name: String,
        #[serde(default)]
        to_phone: bool,
        /// Only finds out who it is and does not open the chat
        #[serde(default)]
        stay: bool,
    },
    CreateGroup { name: String, members: Vec<String>, #[serde(default)] picture: Option<PathBuf> },
    GroupName { chat: String, name: String },
    GroupDescription { chat: String, text: String },
    /// Asks for a picture, unless there is one already
    GroupPicture { chat: String, #[serde(default)] remove: bool, #[serde(default)] path: Option<PathBuf> },
    PickGroupPicture,
    AddMembers {
        chat: String,
        members: Vec<String>,
        /// Sends them the last messages of the group once they are in
        #[serde(default)]
        history: bool,
    },
    Member { chat: String, member: String, change: String },
    GroupPermission { chat: String, permission: String, members: bool },
    InviteLink { chat: String, #[serde(default)] reset: bool },
    PreviewInvite { code: String },
    JoinInvite { code: String },
    CloseInvite,
    JoinSubgroup { community: String, group: String },

    // Stickers and GIFs
    Stickers,
    SendSticker { chat: String, path: PathBuf, #[serde(default)] reply: Option<Reply> },
    FavoriteSticker { path: PathBuf, on: bool },
    FavoriteStickerOf { message: String },
    ForgetSticker { path: PathBuf },
    SearchGifs { query: String, #[serde(default)] more: bool },
    GifPreview { id: String },
    SendGif { chat: String, id: String, #[serde(default)] reply: Option<Reply> },
    UsedEmoji { emoji: String },

    // Status
    SendStatus { #[serde(default)] text: String, #[serde(default)] path: Option<PathBuf>, #[serde(default)] background: u32 },
    ViewedStatus { id: String },
    /// `again` if what is there cannot be shown
    FetchStatus { id: String, #[serde(default)] again: bool },

    // Calls
    Call { chat: String, #[serde(default)] video: bool },
    JoinCall { token: String, video: bool },
    AnswerCall,
    DeclineCall,
    HangUp,
    MuteCall { on: bool },
    MuteSpeaker { on: bool },
    Camera { on: bool },
    CallDevice { kind: String, #[serde(default)] id: Option<String>, #[serde(default)] name: Option<String> },
    Devices,
    CallsSeen,

    // Account
    PairPhone { phone: String },
    Relink,
    Reconnect,
    Unlink,
    StartOver,
    Profile { #[serde(default)] name: Option<String>, #[serde(default)] about: Option<String> },
    ProfilePicture,
    LoadPrivacy,
    Privacy { kind: String, choice: String },
    Storage,
    ClearCache,
    /// The demo gets a call
    Ring,
    /// The next file or recording of the demo does not reach WhatsApp
    Lose,

    /// See `extra.rs`
    #[serde(untagged)]
    Extra(Extra),
    /// See `held.rs`
    #[serde(untagged)]
    Held(HeldRequest),
    /// See `keep.rs`
    #[serde(untagged)]
    Keep(KeepRequest),
    /// See `stickers.rs`
    #[serde(untagged)]
    Sticker(StickerRequest),
    /// See `media.rs`
    #[serde(untagged)]
    Media(MediaRequest),
    /// Everything the core only hands on, see `engine/src/more.rs`
    #[serde(untagged)]
    More(Ask),
}

pub(crate) fn target(reply: Option<Reply>, chat: &str) -> Option<ReplyTarget> {
    reply.map(|reply| ReplyTarget { chat: reply.chat.filter(|source| source != chat), id: reply.id })
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let code = text.get(at + 1..at + 3).filter(|_| bytes[at] == b'%').and_then(|hex| u8::from_str_radix(hex, 16).ok());
        decoded.push(code.unwrap_or(bytes[at]));
        at += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// Replaces "@Anna" with "@4915…", which is how mentions travel, and names the people meant.
fn encode_mentions(text: &str, mentions: &[Mentioned]) -> (String, Vec<String>) {
    let mut text = text.to_owned();
    let mut ids: Vec<String> = Vec::new();
    // "Anna Lena" before "Anna"
    let mut mentions = mentions.to_vec();
    mentions.sort_by_key(|mention| std::cmp::Reverse(mention.name.len()));
    for mention in &mentions {
        let everyone = (mention.id == engine::mentions::ALL_ID).then_some(engine::mentions::ALL_USER);
        let user = everyone.or_else(|| mention.id.split('@').next());
        let Some(user) = user.filter(|user| !user.is_empty()) else { continue };
        let shown = format!("@{}", mention.name);
        let at = text.match_indices(&shown).map(|(at, _)| at).find(|at| {
            text[at + shown.len()..].chars().next().is_none_or(|next| !next.is_alphanumeric())
        });
        if let Some(at) = at {
            text.replace_range(at..at + shown.len(), &format!("@{user}"));
            if !ids.contains(&mention.id) {
                ids.push(mention.id.clone());
            }
        }
    }
    (text, ids)
}

impl App {
    pub(crate) fn request(&mut self, json: &str) {
        match serde_json::from_str::<Request>(json) {
            Ok(request) => self.answer(request),
            // Never the text itself, it may be a message
            Err(error) => log::error!("the window sent something unknown: {error}"),
        }
    }

    fn open(&self) -> Option<String> {
        self.open_chat.clone()
    }

    /// The chat and the message with this id, of the open chat first.
    pub(crate) fn find(&self, id: &str) -> Option<&engine::model::Message> {
        let open = self.open_chat.as_ref().and_then(|chat| self.conversations.get(chat));
        open.and_then(|conversation| conversation.get(id))
            .or_else(|| {
                let starred = self.chat_starred.iter().chain(&self.starred);
                starred.map(|star| &star.message).find(|message| message.id == id)
            })
            .or_else(|| {
                let shared = self.info.as_ref()?.shared.as_ref()?;
                shared.media.iter().chain(&shared.docs).find(|message| message.id == id)
            })
            .or_else(|| self.conversations.values().find_map(|conversation| conversation.get(id)))
            .or_else(|| self.kept_messages().find(|message| message.id == id))
            .or_else(|| self.media.library.messages.iter().find(|message| message.id == id))
    }

    fn answer(&mut self, request: Request) {
        match request {
            Request::Focus { on } => {
                self.focused = on;
                if self.in_use() {
                    self.unused = None;
                    self.tell_online();
                } else {
                    self.unused.get_or_insert_with(Instant::now);
                }
                if on && let Some(chat) = self.open() {
                    self.read_if_seen(&chat);
                }
            }
            Request::Resumed => self.send(Command::Resumed),
            Request::Page { name } => self.show_page(name),
            Request::Set { key, value } => self.change_setting(&key, value),

            Request::Search { text, kind } => {
                self.search = text;
                let query = self.search.trim().to_owned();
                self.search_kind = kind;
                self.more.hunt = Hunt::default();
                if !self.search_kind.is_empty() {
                    self.hunt(Hunt { text: query, kind: self.search_kind.clone(), ..Hunt::default() });
                } else if query.is_empty() {
                    self.search_hits.clear();
                    self.search_hits_for.clear();
                } else {
                    self.send(Command::SearchMessages { query });
                }
                self.changes.chats = true;
            }
            Request::SearchChat { text, day, kind, sender } => {
                self.chat_search = text;
                let query = self.chat_search.trim().to_owned();
                let wanted = !query.is_empty() || day > 0 || !kind.is_empty() || !sender.is_empty();
                self.more.chat_hunt = Hunt::default();
                self.chat_search_request = 0;
                if let Some(chat) = self.open().filter(|_| wanted) {
                    let bounds = util::day_key(day).filter(|_| day > 0).and_then(util::day_bounds);
                    let (from, until) = (bounds.map(|(from, _)| from), bounds.map(|(_, until)| until));
                    if kind.is_empty() && sender.is_empty() {
                        self.chat_searches += 1;
                        self.chat_search_request = self.chat_searches;
                        let request = self.chat_search_request;
                        self.send(Command::SearchChatMessages { chat, query, from, until, limit: CHAT_HITS, request });
                    } else {
                        self.hunt(Hunt { chat, text: query, kind, sender, from, until, ..Hunt::default() });
                    }
                } else {
                    self.chat_search_hits.clear();
                    self.changes.side = true;
                }
            }
            Request::Avatar { id } => self.want_picture(&id),
            Request::AvatarLarge { id } => self.want_large_picture(&id),
            Request::AvatarFull { id } => {
                let file = self.dirs.avatar_file(&id, true);
                if file.metadata().is_ok_and(|metadata| metadata.len() > 0) {
                    self.out.event("picture_full", json!({ "id": id, "path": file }));
                }
                self.send(Command::FetchAvatar { id, full: true, force: false });
            }

            Request::OpenChat { chat, message } => self.open_chat(chat, message),
            Request::OwnWindow { chat } => self.own_window(chat),
            Request::CloseChat => self.close_chat(),
            Request::LoadOlder => self.load_older(),
            Request::GoTo { message } => self.go_to(message),
            Request::GoToDay { at } => self.go_to_day(at),
            Request::Want { message } => self.want(&message),
            Request::Unfold { message } => {
                self.unfolded.insert(message);
                self.timeline_changed = true;
            }
            Request::Compose { chat, text } => self.compose(chat, text),
            Request::DropPreview => {
                if let Some((_, page)) = &mut self.preview {
                    *page = None;
                }
                self.changes.side = true;
            }
            Request::SendText { chat, text, reply, mentions } => self.send_text(chat, &text, reply, &mentions),
            Request::Edit { chat, message, text, mentions } => {
                let (text, ids) = encode_mentions(text.trim(), &mentions);
                if text.is_empty() {
                    return;
                }
                let mut words = true;
                if let Some(message) = self.conversations.get_mut(&chat).and_then(|known| known.get_mut(&message)) {
                    match caption_mut(&mut message.content) {
                        Some(caption) => {
                            *caption = Some(text.clone());
                            words = false;
                        }
                        None => message.content = Content::text(text.clone()),
                    }
                    message.edited = true;
                    message.mentions = references(&ids);
                }
                self.timeline_changed = true;
                if chat.ends_with("@newsletter") {
                    return self.ask(Ask::EditPost { chat, id: message, text });
                }
                self.send(if words {
                    Command::EditText { chat, id: message, text, mentions: ids }
                } else {
                    Command::More(Ask::EditCaption { chat, id: message, text })
                });
            }
            Request::EditSource { message } => self.edit(&message, None),
            Request::SendFiles { chat, files, documents, view_once, reply, mentions } => {
                if files.is_empty() {
                    return;
                }
                let files = files.into_iter().map(|file| {
                    let (caption, mentions) = encode_mentions(file.caption.trim(), &mentions);
                    let caption = Some(caption).filter(|caption| !caption.is_empty());
                    SetFile { path: file.path, caption, mentions, gif: file.gif, note: file.note }
                });
                self.stop_composing();
                let quoting = target(reply, &chat);
                let set = FileSet { chat: chat.clone(), files: files.collect(), documents, view_once, quoting };
                self.send_out(&chat, Command::More(Ask::SendSet(Box::new(set))));
            }
            Request::SendLocation { chat, latitude, longitude } => {
                self.send_out(&chat.clone(), Command::SendLocation { chat, latitude, longitude, quoting: None });
            }
            Request::SendPoll { chat, question, options, several } => {
                let draft = PollDraft { question, options, multiple: several };
                match draft.validated() {
                    Ok(draft) => {
                        self.send_out(&chat.clone(), Command::CreatePoll { chat, draft });
                    }
                    Err(refusal) => self.fail(refusal.said(LOCALE)),
                }
            }
            Request::Vote { message, choices } => {
                let Some(chat) = self.open() else { return };
                if chat.ends_with("@newsletter") {
                    let options = match self.find(&message).map(|found| &found.content) {
                        Some(Content::Poll { options, .. }) => {
                            choices.iter().filter_map(|index| options.get(*index).cloned()).collect()
                        }
                        _ => return,
                    };
                    return self.ask(Ask::ChannelVote { chat, id: message, options });
                }
                self.poll_voting.insert(message.clone());
                self.timeline_changed = true;
                self.send(Command::VotePoll { chat, message, choices });
            }
            Request::CancelUpload { id } => {
                if let Some(upload) = self.uploads.iter().find(|upload| upload.id == id)
                    && upload.gate.cancel()
                {
                    self.uploads.retain(|upload| upload.id != id);
                    self.changes.side = true;
                }
            }
            Request::PressButton { message, button, choice } => {
                let Some(chat) = self.open() else { return };
                self.send(Command::ReplyInteractive { chat, message, button, choice });
            }

            Request::React { message, emoji } => {
                let Some(chat) = self.chat_of(&message) else { return };
                let channel = chat.ends_with("@newsletter");
                let mine = if channel {
                    self.more.details.get(&message).is_some_and(|details| details["mine"] == emoji.as_str())
                } else {
                    let found = self.find(&message);
                    found.is_some_and(|found| found.reactions.iter().any(|one| one.from_me && one.emoji == emoji))
                };
                if !mine && !emoji.is_empty() {
                    self.remember_emoji(&emoji);
                }
                // The same emoji again takes the reaction back
                let emoji = if mine { String::new() } else { emoji };
                if channel {
                    return self.ask(Ask::ChannelReact { chat, id: message, emoji });
                }
                if !emoji.is_empty() {
                    self.answered(&chat);
                }
                self.send(Command::React { chat, message, emoji });
            }
            Request::Star { messages, on } => {
                for message in messages {
                    let Some(chat) = self.chat_of(&message) else { continue };
                    self.send(Command::SetStar { chat, message, starred: on });
                }
            }
            Request::StarredIn { chat } => {
                if self.starred_in.as_ref() != Some(&chat) {
                    self.chat_starred.clear();
                    self.changes.side = true;
                }
                self.starred_in = Some(chat.clone());
                self.send(Command::LoadStarredIn { chat });
            }
            Request::PinMessage { message, on } => {
                let Some(chat) = self.find(&message).map(|found| found.chat.clone()) else { return };
                self.send(Command::SetMessagePinned { chat, message, duration: on.then(PinDuration::default) });
            }
            Request::Delete { messages, everyone } => {
                if !everyone {
                    return self.delete_here(messages);
                }
                for id in messages {
                    let Some((chat, ours)) = self.find(&id).map(|found| (found.chat.clone(), found.from_me)) else {
                        continue;
                    };
                    self.send(if chat.ends_with("@newsletter") {
                        Command::More(Ask::DeletePost { chat, id })
                    } else if ours {
                        Command::Revoke { chat, id }
                    } else {
                        Command::More(Ask::RevokeAsAdmin { chat, id })
                    });
                }
            }
            Request::Forward { messages, chats } => {
                // Media of all chats can come from several of them
                let mut sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for id in messages {
                    if let Some(chat) = self.chat_of(&id) {
                        sources.entry(chat).or_default().push(id);
                    }
                }
                for chat in &chats {
                    self.make_chat(chat);
                }
                for (from_chat, mut messages) in sources {
                    // The oldest first, whatever the order of the clicks was
                    if let Some(conversation) = self.conversations.get(&from_chat) {
                        messages.sort_by_key(|id| conversation.messages.iter().position(|message| message.id == *id));
                    }
                    self.send(Command::Forward { from_chat, messages, to_chats: chats.clone() });
                }
                let only = chats.first().filter(|_| chats.len() == 1).cloned();
                match only {
                    Some(chat) => self.open_chat(chat, None),
                    None => self.toast("Message forwarded"),
                }
            }
            Request::ForwardLimit { messages } => {
                let Some(from_chat) = messages.first().and_then(|id| self.chat_of(id)) else { return };
                self.send(Command::ForwardLimit { from_chat, messages });
            }
            Request::Copy { messages } => self.copy(&messages),
            Request::Receipts { message } => {
                let watched = Some(message).filter(|message| !message.is_empty());
                let chat = watched.as_ref().and_then(|id| self.find(id)).map(|found| found.chat.clone());
                self.receipts = None;
                self.send(Command::WatchReceipts(chat.clone().zip(watched.clone())));
                if let Some(message) = watched.as_ref().and_then(|id| self.find(id)).cloned() {
                    self.tell_receipts(&message);
                }
            }
            Request::Reactions { message } => {
                let Some(found) = self.find(&message) else { return };
                let people: Vec<Value> = found
                    .reactions
                    .iter()
                    .map(|reaction| {
                        json!({
                            "id": reaction.sender, "emoji": reaction.emoji, "me": reaction.from_me,
                            "name": if reaction.from_me { "You".into() } else { self.person(&reaction.sender, None) },
                        })
                    })
                    .collect();
                self.out.event("reactions", json!({ "message": message, "people": people }));
            }
            Request::Votes { message } => {
                let Some(found) = self.find(&message) else { return };
                let Content::Poll { question, options, state } = &found.content else { return };
                let options: Vec<Value> = options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| {
                        let people: Vec<Value> = state
                            .votes
                            .iter()
                            .filter(|vote| vote.choices.contains(&index))
                            .map(|vote| {
                                json!({
                                    "id": vote.id, "time": util::moment_stamp(LOCALE, vote.timestamp),
                                    "name": if vote.from_me { "You".into() } else { self.person(&vote.id, Some(&vote.name)) },
                                })
                            })
                            .collect();
                        json!({ "text": option, "votes": state.counts.get(index), "people": people })
                    })
                    .collect();
                self.out.event("votes", json!({ "question": question, "options": options }));
            }
            Request::Download { message, quiet } => {
                self.download(&message, true);
                if quiet {
                    self.clicked.remove(&message);
                }
            }
            Request::Motion { message } => {
                let Some(chat) = self.find(&message).map(|found| found.chat.clone()) else { return };
                self.change_motion(&chat, &message, |motion| motion.state = MediaState::Downloading);
                self.send(Command::DownloadMotion { chat, message });
            }
            Request::Open { message, outside } => {
                let Some((chat, path)) = self.file_of(&message) else { return self.download(&message, true) };
                if !path.exists() {
                    return self.send(Command::AttachmentMissing { chat, message, card: None, path });
                }
                if !outside && path.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("pdf")) {
                    let name = self.file_name(&message, &path);
                    return self.out.event("paper", json!({ "message": message, "path": path, "name": name }));
                }
                if !engine::safety::can_open_attachment(&path) {
                    // Programs and scripts are shown in their folder and never started from here
                    let _ = opener::show_in_folder(&path);
                    return self.toast("This kind of file is shown in its folder instead of being opened");
                }
                if let Err(error) = opener::open_or_reveal(LOCALE, &path) {
                    self.fail(error);
                }
            }
            Request::ShowInFolder { message } => {
                if let Some((chat, path)) = self.file_of(&message) {
                    self.send(Command::ShowFileInFolder { chat, message, path });
                }
            }
            Request::SaveAs { message } => {
                let Some((_, source)) = self.file_of(&message) else {
                    self.download(&message, true);
                    return self.toast("The file is being downloaded. Try again in a moment");
                };
                let name = self.file_name(&message, &source);
                self.send(Command::SaveAttachmentAs { source, name });
            }
            Request::OpenLink { link, sure } => match engine::odd_links::look(&link) {
                Some(odd) if !sure => self.ask_about_link(&link, &odd),
                _ => self.open_link(&link),
            },
            Request::Pasted { text } => {
                let links = if self.settings.clean_links { crate::links::found(&text) } else { Vec::new() };
                if !links.is_empty() {
                    self.out.event("cleaned", json!({ "links": links }));
                }
            }
            Request::Gallery { message } => {
                let Some(chat) = self.chat_of(&message) else { return };
                // The album of the chat does not have a deleted picture any more
                if let Some(found) = self.find(&message).filter(|found| self.is_shown_deleted(found)) {
                    let items = engine::model::MediaItem::of_message(found);
                    return self.event(engine::backend::Event::ChatMedia { chat, around: Some(message), items });
                }
                self.send(Command::LoadChatMedia { chat, around: Some(message) });
            }

            Request::Play { message } => self.play(&message),
            Request::Seek { message, to } => self.seek(&message, to),
            Request::StopVoice => {
                self.voice.stop();
                self.changes.side = true;
            }
            Request::Speed { by } => self.next_speed(by),
            Request::Transcribe { message } => self.transcribe(&message),
            Request::StopTranscribing { message } => self.stop_transcribing(&message),
            Request::LoadModel { model } => self.load_model(&model),
            Request::CancelModel => self.cancel_model(),
            Request::FindCards => self.find_cards(),
            Request::DeleteModel { model } => self.delete_model(&model),
            Request::ForgetTranscripts => {
                self.transcripts.clear();
                self.send(Command::ClearTranscripts);
                self.timeline_changed = true;
                self.changes.side = true;
            }
            Request::Record => {
                if let Some(chat) = self.open() {
                    self.record(chat);
                }
            }
            Request::RecordStatus => self.record("status".into()),
            Request::PauseRecording => self.pause_recording(),
            Request::HearRecording { to } => self.hear_recording(to),
            Request::CancelRecording => self.cancel_recording(),
            Request::SendRecording { reply, once, background } => self.send_recording(reply, once, background),

            Request::MarkRead { chat } => self.mark_read(&chat),
            Request::MarkUnread { chat } => {
                // As long as it is open it would be read again at once
                while let Some(pane) = self.pane_of(&chat) {
                    self.in_pane(pane, Self::close_chat);
                }
                if let Some(known) = self.chat_mut(&chat).filter(|known| known.unread == 0) {
                    known.marked_unread = true;
                    self.changes.chats = true;
                    self.send(Command::MarkUnread(chat));
                }
            }
            Request::MarkAllRead => {
                let unread: Vec<String> = self
                    .chats
                    .iter()
                    .filter(|chat| chat.looks_unread() && !chat.locked && !chat.is_channel())
                    .map(|chat| chat.id.clone())
                    .collect();
                for chat in unread {
                    self.mark_read(&chat);
                }
            }
            Request::Pin { chat, on } => {
                self.expect(&chat, |chat| {
                    chat.pinned = on;
                    chat.pinned_at = if on { util::now() } else { 0 };
                    chat.archived &= !on;
                });
                self.send(Command::SetPinned(chat, on));
            }
            Request::Archive { chat, on } => {
                self.expect(&chat, |chat| {
                    chat.archived = on;
                    chat.pinned &= !on;
                });
                self.send(Command::SetArchived(chat.clone(), on));
                // A window of its own stays, the way back is shown in it
                if on && self.pane_of(&chat) == Some(MAIN) {
                    self.in_pane(MAIN, Self::close_chat);
                }
                let text = if on { "Chat archived" } else { "Chat unarchived" };
                self.toast_back(text, json!({ "do": "archive", "chat": chat, "on": !on }));
            }
            Request::Favorite { chat, on } => {
                self.expect(&chat, |chat| chat.favorite = on);
                self.send(Command::SetFavorite(chat, on));
            }
            Request::Mute { chat, seconds } => {
                let until = seconds.map(|seconds| if seconds == 0 { 0 } else { util::now() + seconds });
                self.expect(&chat, |chat| chat.muted_until = until);
                self.send(Command::SetMuted(chat, until));
            }
            Request::ClearChat { chat } => self.send(Command::ClearChat(chat)),
            Request::DeleteChat { chat } => {
                self.in_pane_of(&chat, Self::close_chat);
                self.held.retain(|held| held.chat != chat);
                self.send(Command::DeleteChat(chat));
            }
            Request::LeaveChat { chat } => self.send(Command::LeaveGroup { chat, archive: false }),
            Request::Block { chat, on } => self.send(Command::SetBlocked { chat, blocked: on }),
            Request::Disappearing { chat, seconds } => self.send(Command::SetDisappearingTimer { chat, seconds }),

            Request::Info { chat } => {
                let request = self.next_request();
                self.info = Some(Info { chat: chat.clone(), request, ..Info::default() });
                self.send(Command::ListChatShared { chat: chat.clone(), request });
                let known = self.chat(&chat);
                if known.is_some_and(engine::model::Chat::is_channel) {
                    self.ask(Ask::LoadChannel { chat });
                } else if known.is_some_and(engine::model::Chat::is_group) {
                    let admin = known.is_some_and(engine::model::Chat::can_manage_group);
                    self.ask(Ask::LoadTags { chat: chat.clone() });
                    if admin {
                        self.ask(Ask::LoadJoinRequests { chat });
                    }
                } else if !self.is_me(&chat) {
                    self.ask(Ask::LoadPerson { id: chat });
                }
                self.changes.side = true;
            }
            Request::CloseInfo => {
                self.info = None;
                self.starred_in = None;
                self.chat_starred.clear();
                self.changes.side = true;
            }
            Request::SaveContact { id, name, phone } => {
                let first_name = name.split_whitespace().next().map(str::to_owned);
                self.send(Command::SaveContact { id, full_name: name.trim().to_owned(), first_name, to_phone: phone });
            }
            Request::NewContact { phone, name, to_phone, stay } => {
                self.more.stay = stay;
                let home = self.me.as_deref().and_then(engine::model::phone_of).and_then(util::home_region);
                let Some(phone) = util::international_phone_with_default(&phone, home) else {
                    return self.out.event("contact", json!({ "error": "Enter a phone number with its country code" }));
                };
                let name = name.trim().to_owned();
                let request = self.next_request();
                self.send(Command::NewContact {
                    request,
                    phone,
                    first_name: name.split_whitespace().next().map(str::to_owned),
                    full_name: Some(name).filter(|name| !name.is_empty()),
                    to_phone,
                });
            }
            Request::CreateGroup { name, members, picture } => {
                let request = self.next_request();
                self.send(Command::CreateGroup { request, subject: name.trim().to_owned(), members, picture });
            }
            Request::GroupName { chat, name } => self.send(Command::SetGroupName { chat, name: name.trim().to_owned() }),
            Request::GroupDescription { chat, text } => {
                self.send(Command::SetGroupDescription { chat, description: text.trim().to_owned() });
            }
            Request::GroupPicture { chat, remove, path } => self.send(match path.map(std::fs::read) {
                _ if remove => Command::SetGroupPicture { chat, jpeg: None },
                Some(Ok(jpeg)) => Command::SetGroupPicture { chat, jpeg: Some(jpeg) },
                Some(Err(_)) => return self.fail("This picture can't be read"),
                None => Command::PickGroupPicture(chat),
            }),
            Request::PickGroupPicture => self.send(Command::PickNewGroupPicture),
            Request::AddMembers { chat, members, history } => {
                if history {
                    self.more.share_with_new.insert(chat.clone());
                }
                self.send(Command::AddGroupMembers { chat, members });
            }
            Request::Member { chat, member, change } => {
                let change = match change.as_str() {
                    "promote" => MemberChange::Promote,
                    "demote" => MemberChange::Demote,
                    _ => MemberChange::Remove,
                };
                self.send(Command::ChangeGroupMember { chat, member, change });
            }
            Request::GroupPermission { chat, permission, members } => {
                let permission = match permission.as_str() {
                    "info" => Permission::EditInfo,
                    "send" => Permission::SendMessages,
                    "add" => Permission::AddMembers,
                    _ => Permission::ApproveMembers,
                };
                self.send(Command::SetGroupPermission { chat, permission, members });
            }
            Request::InviteLink { chat, reset } => self.send(Command::GroupInviteLink { chat, reset }),
            Request::PreviewInvite { code } => self.preview_invite(code),
            Request::JoinInvite { code } => {
                if let Some(invite) = &mut self.invite {
                    invite.joining = true;
                    invite.error.clear();
                }
                self.changes.side = true;
                self.send(Command::JoinInvite(InviteTarget::Link(code)));
            }
            Request::CloseInvite => {
                self.invite = None;
                self.changes.side = true;
            }
            Request::JoinSubgroup { community, group } => {
                self.send(Command::JoinCommunitySubgroup { community, subgroup: group });
            }

            Request::Stickers => self.send(Command::RecentStickers),
            Request::SendSticker { chat, path, reply } => {
                let quoting = target(reply, &chat);
                self.send_out(&chat.clone(), Command::SendSticker { quoting, chat, path });
            }
            Request::FavoriteSticker { path, on } => {
                self.send(if on { Command::SaveSticker { path } } else { Command::ForgetSticker { path } });
            }
            Request::FavoriteStickerOf { message } => {
                if let Some((_, path)) = self.file_of(&message) {
                    self.send(Command::SaveSticker { path });
                    self.toast("Sticker added to favorites");
                }
            }
            Request::ForgetSticker { path } => self.send(Command::RemoveRecentSticker { path }),
            Request::SearchGifs { query, more } => self.search_gifs(query, more),
            Request::GifPreview { id } => {
                let kept: Vec<Gif> = self.settings.gifs.iter().map(KeptGif::gif).collect();
                let source = self.gifs.found.iter().chain(&kept).find(|gif| gif.id == id && gif.animated.is_none());
                if let Some((url, extension)) = source.and_then(|gif| gif.animated_source.clone()) {
                    self.send(Command::FetchGifAnimation { id, url, extension });
                }
            }
            Request::SendGif { chat, id, reply } => {
                let found = self.gifs.found.iter().find(|gif| gif.id == id).cloned();
                let kept = || self.settings.gifs.iter().find(|gif| gif.id == id).map(KeptGif::gif);
                let Some(gif) = found.or_else(kept) else { return };
                let quoting = target(reply, &chat);
                self.send_out(&chat.clone(), Command::SendGif { quoting, chat, gif });
            }
            Request::UsedEmoji { emoji } => self.remember_emoji(&emoji),

            Request::SendStatus { text, path, background } => {
                self.status_attempt += 1;
                let attempt = self.status_attempt;
                let text = text.trim().to_owned();
                match path {
                    Some(path) => {
                        let caption = Some(text).filter(|text| !text.is_empty());
                        self.send(Command::SendStatusImage { attempt, path, caption });
                    }
                    None if !text.is_empty() => self.send(Command::SendStatusText { attempt, text, background }),
                    None => {}
                }
            }
            Request::ViewedStatus { id } => {
                let Some(status) = self.statuses.iter_mut().find(|status| status.id == id && !status.viewed) else {
                    return;
                };
                status.viewed = true;
                let sender = status.sender.clone();
                self.changes = crate::app::Changes { side: true, chats: true, ..self.changes };
                self.send(Command::MarkStatusViewed { id, sender, receipts: self.settings.status_receipts });
            }
            Request::FetchStatus { id, again: true } => self.ask(engine::more::Ask::StatusAgain { id }),
            Request::FetchStatus { id, .. } => self.send(Command::FetchStatusMedia { id }),

            Request::Call { chat, video } => self.place_call(chat, video),
            Request::JoinCall { token, video } => self.join_call(token, video),
            Request::AnswerCall => self.send(Command::AnswerCall),
            Request::DeclineCall => {
                self.send(Command::DeclineCall);
                self.dismiss_call();
            }
            Request::HangUp => {
                self.send(Command::HangupCall);
                self.dismiss_call();
            }
            Request::MuteCall { on } => self.send(Command::SetCallMuted(on)),
            Request::MuteSpeaker { on } => self.send(Command::SetCallSpeakerMuted(on)),
            Request::Camera { on } => self.send(Command::SetCallCamera(on)),
            Request::CallDevice { kind, id, name } => self.choose_device(&kind, id, name),
            Request::Devices => self.send(Command::RefreshCallDevices),
            Request::CallsSeen => {
                self.calls_seen = util::now();
                self.changes.chats = true;
            }

            Request::PairPhone { phone } => match util::international_phone(&phone) {
                Some(phone) => self.send(Command::PairWithPhone(phone)),
                None => self.fail("Enter your phone number with its country code"),
            },
            Request::Relink => self.send(Command::Relink),
            Request::Reconnect => self.send(Command::Reconnect),
            Request::Unlink => self.send(Command::Unlink),
            Request::StartOver => self.send(Command::StartOverArchive),
            Request::Profile { name, about } => self.send(Command::SetProfile { name, about }),
            Request::ProfilePicture => self.send(Command::PickProfilePicture),
            Request::LoadPrivacy => {
                self.send(Command::FetchAccountPrivacy);
                self.send(Command::FetchBlocklist);
            }
            Request::Privacy { kind, choice } => self.set_privacy(&kind, &choice),
            Request::Storage => {
                let token = self.next_request();
                self.send(Command::LoadStorageStats { token });
            }
            Request::ClearCache => {
                let token = self.next_request();
                self.send(Command::ClearMediaCache { token });
            }
            Request::Ring => {
                if let Some(demo) = &mut self.demo {
                    demo.ring();
                }
            }
            Request::Lose => {
                if let Some(demo) = &mut self.demo {
                    demo.lose = true;
                }
            }
            Request::Extra(request) => self.extra(request),
            Request::Held(request) => self.held_request(request),
            Request::Keep(request) => self.keep_request(request),
            Request::Sticker(request) => self.sticker(request),
            Request::Media(request) => self.media(request),
            Request::More(ask) => self.ask(ask),
        }
    }

    fn show_page(&mut self, name: String) {
        if self.page == name {
            return;
        }
        self.show_archived = name == "archived";
        self.page = name;
        self.kept_unread.clear();
        match self.page.as_str() {
            "calls" => {
                self.calls_seen = util::now();
                self.send(Command::LoadCallLog);
            }
            "status" => self.send(Command::LoadStatuses),
            "communities" => self.send(Command::RefreshCommunities),
            "starred" => {
                self.keep.kind.clear();
                self.send(Command::LoadStarred);
            }
            _ => {}
        }
        self.changes.chats = true;
        self.changes.side = true;
    }

    pub(crate) fn change_setting(&mut self, key: &str, value: Value) {
        if !self.apply_setting(key, value.clone()) {
            return;
        }
        self.changed_settings.push((key.to_owned(), value));
        if self.demo.is_none() && !self.only_looks {
            self.settings.save(&self.settings_file);
        }
    }

    /// What a changed setting means for this account. Settings belong to all of them.
    pub(crate) fn apply_setting(&mut self, key: &str, value: Value) -> bool {
        if !self.settings.change(key, value) {
            return false;
        }
        match key {
            "filter" => {
                self.kept_unread.clear();
                self.changes.chats = true;
            }
            "download_folder" => {
                self.send(Command::SetDownloadFolder(self.settings.download_folder.clone().map(PathBuf::from)));
            }
            "keep_archived" => self.send(Command::SetKeepChatsArchived(self.settings.keep_archived)),
            "proxy" => self.send(Command::SetProxy(self.settings.proxy.clone())),
            "full_history" => self.ask(Ask::FullHistory { on: self.settings.full_history }),
            "keep_deleted" => self.ask(Ask::KeepDeleted { on: self.settings.keep_deleted }),
            "keep_portraits" => self.ask(Ask::KeepPortraits { on: self.settings.keep_portraits }),
            "fill_archive" => {
                self.send(Command::SetHistoryPrefetch { on: self.settings.fill_archive, focused: self.open_chat.clone() });
            }
            "devices" => self.tell_devices(),
            "appear_online" => self.tell_online(),
            "speech_model" => self.continue_speech(),
            "speech_device" => self.speech_device_changed(),
            "folders" => self.tell_folders(),
            "storage_limit" => self.trim_files(true),
            "noise_suppression" => engine::call_audio::echo::suppress_noise(self.settings.noise_suppression),
            "calls_cleared" | "calls_hidden" => self.changes.chats = true,
            "wallpaper" | "looks" => self.forget_wallpapers(),
            _ => {}
        }
        self.changes.side = true;
        true
    }

    fn remember_emoji(&mut self, emoji: &str) {
        let mut recent = self.settings.recent_emoji.clone();
        recent.retain(|known| known != emoji);
        recent.insert(0, emoji.to_owned());
        recent.truncate(36);
        self.change_setting("recent_emoji", json!(recent));
    }

    /// Shows a change at once. The engine's answer corrects it if WhatsApp refuses.
    pub(crate) fn expect(&mut self, chat: &str, change: impl FnOnce(&mut engine::model::Chat)) {
        if let Some(chat) = self.chat_mut(chat) {
            change(chat);
            self.changes.chats = true;
        }
    }

    /// Writing to somebody from the address book needs a chat first.
    fn make_chat(&mut self, chat: &str) {
        if self.chat(chat).is_none() {
            let name = self.person(chat, None).trim_start_matches('~').to_owned();
            self.chats.push(engine::model::Chat::new(chat.to_owned(), name.clone()));
            self.index_chats();
            self.send(Command::EnsureChat { chat: chat.to_owned(), name });
        }
    }

    pub(crate) fn open_chat(&mut self, chat: String, message: Option<String>) {
        self.open_chat_as(chat, message, false);
    }

    /// `peeking` opens a chat without marking it as read.
    pub(crate) fn open_chat_as(&mut self, chat: String, message: Option<String>, peeking: bool) {
        if chat.is_empty() || self.communities.iter().any(|community| community.id == chat) {
            return;
        }
        if self.chat(&chat).is_some_and(|known| !self.may_show(known.locked)) {
            // Its code is asked for beside the list of chats
            self.to_front |= self.pane != MAIN;
            self.in_pane(MAIN, |app| app.out.event("chat_locked", json!({ "chat": chat })));
            return;
        }
        // It is open somewhere else, or this window is only there for another one
        let taken = self.pane != MAIN && self.open_chat.is_some();
        let there = self.pane_of(&chat).or(taken.then_some(MAIN));
        if let Some(there) = there.filter(|there| *there != self.pane) {
            if there == MAIN {
                self.to_front = true;
            } else {
                self.out.event("pane_raise", json!({ "pane": there }));
            }
            self.in_pane(there, |app| app.open_chat_as(chat, message, peeking));
            return;
        }
        if self.open_chat.as_deref() != Some(chat.as_str()) {
            self.leave_chat();
            self.make_chat(&chat);
            let unread = self.chat(&chat).map_or(0, |known| known.unread);
            self.divider = (unread > 0).then_some(Divider { count: unread, at: None });
            self.open_chat = Some(chat.clone());
            self.ensure_loaded(&chat);
            self.forget_conversations();
            self.place_divider(&chat);
            self.send(Command::SetHistoryPrefetch { on: self.settings.fill_archive, focused: Some(chat.clone()) });
            self.send(Command::LoadPins(chat.clone()));
            if chat.ends_with("@newsletter") {
                self.ask(Ask::LoadChannelPosts { chat: chat.clone(), older: false });
                if !self.more.channels.contains_key(&chat) {
                    self.ask(Ask::LoadChannel { chat: chat.clone() });
                }
            } else if chat.ends_with("@g.us") {
                self.ask(Ask::LoadTags { chat: chat.clone() });
            }
            self.want_picture(&chat);
            let draft = self.drafts.get(&chat).cloned().unwrap_or_default();
            self.out.event("opened", json!({ "chat": chat, "draft": draft }));
            if self.info.is_some() {
                self.answer(Request::Info { chat: chat.clone() });
            }
        }
        self.keep.peeking = peeking;
        self.came_back(&chat);
        if self.focused {
            self.read_if_seen(&chat);
        }
        if let Some(message) = message {
            self.go_to(message);
        }
        self.changes.chats = true;
        self.changes.side = true;
        self.timeline_changed = true;
    }

    pub(crate) fn close_chat(&mut self) {
        self.leave_chat();
        self.open_chat = None;
        self.info = None;
        self.changes.chats = true;
        self.changes.side = true;
        self.timeline_changed = true;
    }

    fn leave_chat(&mut self) {
        self.stop_composing();
        if let Some(chat) = self.open_chat.clone() {
            self.save_draft(&chat);
            // Keep the newest pages only, a long read may have loaded thousands of messages
            if let Some(conversation) = self.conversations.get_mut(&chat) {
                conversation.leave();
            }
        }
        self.divider = None;
        self.wanted = None;
        self.preview = None;
        self.keep.peeking = false;
        self.chat_search.clear();
        self.chat_search_hits.clear();
        self.chat_search_request = 0;
        self.unfolded.clear();
    }

    pub(crate) fn read_if_seen(&mut self, chat: &str) {
        if self.focused
            && !self.keep.peeking
            && self.open_chat.as_deref() == Some(chat)
            && self.chat(chat).is_some_and(engine::model::Chat::looks_unread)
        {
            self.mark_read(chat);
        }
    }

    pub(crate) fn mark_read(&mut self, chat: &str) {
        if self.chat(chat).is_some() {
            self.forget_unread(chat);
            self.send_read(chat);
        }
    }

    /// Nothing in a chat is unread any more.
    pub(crate) fn forget_unread(&mut self, chat: &str) {
        let Some(known) = self.chat_mut(chat) else { return };
        known.unread = 0;
        known.marked_unread = false;
        known.unread_mention = None;
        self.more.announced.remove(chat);
        if self.settings.filter == "unread" {
            self.kept_unread.insert(chat.to_owned());
        }
        self.changes.chats = true;
        self.out.event("notify_close", json!({ "chat": chat }));
    }

    /// Something of ours goes out: the unread divider has done its job. What waited before was already seen in the chat,
    /// so whoever reads further up by now is left alone.
    pub(crate) fn sent(&mut self, chat: &str, waited: bool) {
        self.make_chat(chat);
        self.answered(chat);
        self.in_pane_of(chat, |app| {
            app.divider = None;
            app.timeline_changed = true;
            app.out.event("sent", json!({ "chat": chat, "waited": waited }));
        });
    }

    /// Something about a chat for the window in which it is open.
    pub(crate) fn tell_pane_of(&mut self, chat: &str, name: &str, with: &Value) {
        let pane = self.pane_of(chat).unwrap_or(self.pane);
        self.in_pane(pane, |app| app.out.event(name, with));
    }

    fn compose(&mut self, chat: String, text: String) {
        let empty = text.trim().is_empty();
        if self.settings.typing && !self.keep.peeking && !empty && self.open_chat.as_deref() == Some(chat.as_str()) {
            self.last_key = Some(Instant::now());
            if !std::mem::replace(&mut self.composing, true) {
                self.send(Command::Composing { chat: chat.clone(), composing: true });
            }
        } else if empty {
            self.stop_composing();
        }
        match engine::safety::first_link(&text).filter(|url| engine::odd_links::look(url).is_none()) {
            Some(url) if self.preview.as_ref().is_none_or(|(known, _)| *known != url) => {
                self.preview = Some((url.clone(), None));
                self.changes.side = true;
                self.send(Command::FetchLinkPreview { url });
            }
            Some(_) => {}
            None => {
                self.changes.side |= self.preview.take().is_some();
            }
        }
        if empty {
            self.drafts.remove(&chat);
        } else {
            self.drafts.insert(chat, text);
        }
    }

    fn send_text(&mut self, chat: String, text: &str, reply: Option<Reply>, mentions: &[Mentioned]) {
        let (text, mentions) = encode_mentions(text.trim(), mentions);
        if text.is_empty() {
            return;
        }
        let link = engine::safety::first_link(&text);
        let preview = self.preview.take().filter(|(url, _)| link.as_ref() == Some(url)).and_then(|(_, page)| page);
        self.stop_composing();
        self.drafts.remove(&chat);
        self.changes.side = true;
        if chat.ends_with("@newsletter") {
            self.ask(Ask::PostToChannel { chat: chat.clone(), text });
        } else {
            let quoting = target(reply, &chat);
            self.send_out(&chat, Command::SendText { quoting, chat: chat.clone(), text, mentions, preview });
        }
        self.save_draft(&chat);
    }

    /// The text goes back into the composer if it could not be sent.
    pub(crate) fn restore(&mut self, chat: &str, text: &str, reply: Option<&ReplyTarget>) {
        let mentions = self.chat(chat).map(|chat| references(&chat.participants)).unwrap_or_default();
        let shown = engine::markup::name_mentions(text, &self.mentions(&mentions));
        self.drafts.entry(chat.to_owned()).or_insert_with(|| shown.clone());
        self.tell_pane_of(chat, "restore", &json!({ "chat": chat, "text": shown, "reply": reply.map(|reply| &reply.id) }));
        self.changes.chats = true;
    }

    fn copy(&mut self, messages: &[String]) {
        let mut found: Vec<_> = messages.iter().filter_map(|id| self.find(id)).collect();
        found.sort_by_key(|message| message.timestamp);
        let several = found.len() > 1;
        let words = |message: &engine::model::Message| {
            let text = match &message.content {
                Content::Text { text, .. } | Content::Interactive { text, .. } => text.as_str(),
                content => caption(content).unwrap_or_default(),
            };
            let text = engine::markup::name_mentions(text, &self.mentions(&message.mentions));
            if text.is_empty() { self.plain(message) } else { text }
        };
        let text = found
            .iter()
            .map(|message| {
                if several {
                    let name = if message.from_me {
                        self.me_name.clone().unwrap_or_else(|| "You".into())
                    } else {
                        self.person(&message.sender, message.sender_name.as_deref())
                    };
                    format!("[{}] {}: {}", util::copy_stamp(message.timestamp), name, words(message))
                } else {
                    words(message)
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.out.event("clipboard", json!({ "text": text }));
    }

    pub(crate) fn file_of(&self, message: &str) -> Option<(String, PathBuf)> {
        match self.find(message) {
            Some(found) => Some((found.chat.clone(), found.content.media()?.path.clone()?)),
            None => self.media.seen.get(message).and_then(|(chat, path)| Some((chat.clone(), path.clone()?))),
        }
    }

    /// Loads what a message needs to be shown, if the settings allow it.
    fn want(&mut self, message: &str) {
        let Some(found) = self.find(message) else { return };
        if let Content::Poll { state, .. } = &found.content {
            if state.refresh_needed && !state.refreshing {
                let chat = found.chat.clone();
                self.send(Command::RefreshPoll { chat, message: message.to_owned() });
            }
            return;
        }
        let Some(media) = found.content.media() else { return };
        // Nobody had it a moment ago, asking for every look at the chat would only keep the phone busy
        if media.path.is_none()
            && let Some((since, why)) = self.lost.get(message)
            && since.elapsed() < LOST
        {
            let (chat, why) = (found.chat.clone(), why.clone());
            let known = self.conversations.get_mut(&chat).and_then(|known| known.get_mut(message));
            if let Some(media) = known.and_then(|known| known.content.media_mut()) {
                media.state = MediaState::Failed(why);
                self.timeline_changed = true;
            }
            return;
        }
        let needed = media.path.is_none() && media.state == MediaState::Idle && media.is_within_download_limit();
        let small = matches!(found.content, Content::Sticker { .. });
        let wanted = match found.content {
            Content::Image { .. } | Content::Video { gif: true, .. } => self.settings.auto_photos,
            Content::Audio { .. } => self.settings.auto_audio,
            Content::Video { note: true, .. } => self.settings.auto_photos || self.settings.auto_videos,
            Content::Video { .. } => self.settings.auto_videos,
            Content::Document { .. } => self.settings.auto_documents,
            _ => false,
        };
        let picture = media.path.is_none() && matches!(found.content, Content::Video { .. }) && self.settings.auto_photos;
        let chat = found.chat.clone();
        if needed && (small || wanted) {
            self.download(message, false);
        } else if picture {
            self.send(Command::FetchVideoPreview { chat, message: message.to_owned() });
        }
    }

    pub(crate) fn download(&mut self, message: &str, manual: bool) {
        let Some(chat) = self.chat_of(message) else { return };
        if manual {
            self.clicked.insert(message.to_owned());
        }
        if let Some(media) = self
            .conversations
            .get_mut(&chat)
            .and_then(|conversation| conversation.get_mut(message))
            .and_then(|found| found.content.media_mut())
        {
            if matches!(media.state, MediaState::Downloading | MediaState::Asking) {
                return;
            }
            media.state = MediaState::Downloading;
        }
        self.timeline_changed = true;
        self.send(Command::Download { manual, card: None, chat, message: message.to_owned() });
    }

    /// The window shows the address with its odd letters marked: parts of text in turn, beginning with a usual one.
    fn ask_about_link(&mut self, link: &str, odd: &engine::odd_links::Odd) {
        let (scheme, rest) = link.split_once("://").unwrap_or(("https", link));
        let after = rest.find(['/', '?', '#']).map_or("", |at| &rest[at..]);
        let mut parts = vec![format!("{scheme}://")];
        for letter in odd.host.chars() {
            if odd.letters.contains(&letter) != (parts.len() % 2 == 0) {
                parts.push(String::new());
            }
            parts.last_mut().expect("begun").push(letter);
        }
        if parts.len() % 2 == 0 {
            parts.push(String::new());
        }
        parts.last_mut().expect("begun").push_str(after);
        self.out.event("odd_link", json!({ "link": link, "parts": parts }));
    }

    fn open_link(&mut self, link: &str) {
        if let Some(code) = engine::safety::group_invite_code(link) {
            return self.preview_invite(code);
        }
        if let Some((token, video)) = engine::safety::call_link(link) {
            return self.out.event("call_link", json!({ "token": token, "video": video }));
        }
        let number = link
            .strip_prefix("https://wa.me/")
            .or_else(|| link.strip_prefix("tel:"))
            .and_then(|rest| util::international_phone(rest.split(['?', '/']).next().unwrap_or_default()));
        if engine::safety::external_url(link).is_some_and(|url| url.starts_with("https://whatsapp.com/channel/") || url.starts_with("https://www.whatsapp.com/channel/")) {
            return self.ask(Ask::FindChannel { link: link.to_owned() });
        }
        if let Some(phone) = number {
            // "https://wa.me/49…?text=Hello" brings a text along
            self.more.words = link.split_once(['?', '&']).and_then(|(_, rest)| {
                let words = rest.split('&').find_map(|part| part.strip_prefix("text="))?;
                Some(percent_decoded(&words.replace('+', " ")))
            });
            let request = self.next_request();
            return self.send(Command::NewContact {
                request,
                phone,
                full_name: None,
                first_name: None,
                to_phone: false,
            });
        }
        let cleaned = if self.settings.clean_links { crate::links::clean(link) } else { None };
        if let Some(url) = engine::safety::external_url(cleaned.as_deref().unwrap_or(link)) {
            self.out.event("browse", json!({ "url": url }));
        }
    }

    /// Puts a message into the text field to change it. `refused` is a change WhatsApp did not take, which is kept
    /// unless something else is written there by now.
    pub(crate) fn edit(&mut self, message: &str, refused: Option<&str>) {
        let Some(message) = self.find(message) else { return };
        let text = match &message.content {
            Content::Text { text, .. } => text,
            content => match caption(content) {
                Some(caption) => caption,
                None => return,
            },
        };
        let mentions: Vec<Value> = message
            .mentions
            .iter()
            .map(|mention| json!({ "id": mention.id, "name": self.mention_name(&mention.id) }))
            .collect();
        let named = |text: &str| engine::markup::name_mentions(text, &self.mentions(&message.mentions));
        let view = json!({
            "chat": message.chat, "message": message.id, "text": named(text), "refused": refused.map(named), "mentions": mentions,
        });
        self.out.event("editing", view);
    }

    fn preview_invite(&mut self, code: String) {
        self.invite = Some(Invite { code: code.clone(), found: None, error: String::new(), joining: false });
        self.changes.side = true;
        self.send(Command::PreviewInvite(InviteTarget::Link(code)));
    }

    fn search_gifs(&mut self, query: String, more: bool) {
        let query = query.trim().to_owned();
        let offset = if more { self.gifs.next } else { Some(0) };
        let Some(offset) = offset else { return };
        if more && self.gifs.waiting {
            return;
        }
        let request = self.next_request();
        if !more {
            self.gifs.found.clear();
        }
        self.gifs.request = request;
        self.gifs.query.clone_from(&query);
        self.gifs.waiting = true;
        self.gifs.error.clear();
        self.changes.side = true;
        let key = engine::settings::klipy_key(&self.settings.klipy_key);
        if key.is_none() && self.demo.is_none() {
            self.gifs.waiting = false;
            self.gifs.error = "key".into();
            return;
        }
        let key = key.unwrap_or_default();
        self.send(Command::SearchGifs { query, key, offset, request });
    }
}

pub(crate) fn references(ids: &[String]) -> Vec<MentionRef> {
    ids.iter()
        .filter_map(|id| {
            let user = id.split('@').next().filter(|user| !user.is_empty())?;
            Some(MentionRef { user: user.to_owned(), id: id.clone() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_become_numbers() {
        let mention = |id: &str, name: &str| Mentioned { id: id.into(), name: name.into() };
        let people = [mention("1@lid", "Anna"), mention("2@s.whatsapp.net", "Anna Lena"), mention("3@lid", "Ben")];
        let (text, ids) = encode_mentions("@Anna Lena and @Anna, not @Bengt", &people);
        assert_eq!(text, "@2 and @1, not @Bengt");
        assert_eq!(ids, ["2@s.whatsapp.net", "1@lid"]);
    }

    #[test]
    fn requests_are_read() {
        let request: Request = serde_json::from_str(r#"{"do":"open_chat","chat":"1@lid"}"#).unwrap();
        assert!(matches!(request, Request::OpenChat { message: None, .. }));
        let request = r#"{"do":"send_text","chat":"1@lid","text":"Hi","reply":{"id":"A"}}"#;
        assert!(matches!(serde_json::from_str(request).unwrap(), Request::SendText { reply: Some(_), .. }));
    }
}
