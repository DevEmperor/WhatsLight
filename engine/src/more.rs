//! What WhatsLight can do beyond the engine it started from.
//!
//! These commands and events travel inside [`crate::backend::Command::More`] and [`crate::backend::Event::More`], and
//! the worker answers them in `backend/worker/more.rs`. Keeping them apart leaves ZapFast's files almost untouched, so
//! its fixes still merge.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use whatsapp_rust::waproto::whatsapp as wa;

use crate::backend::Command;
use crate::model::{ChatId, Content, Message};

/// What a sticker is called among the favorites and in packs, wherever its file lies.
pub fn sticker_name(sticker: &std::path::Path) -> Option<String> {
    let bytes = std::fs::read(sticker).ok()?;
    Some(format!("{}.webp", crate::backend::sticker_store::content_hash(&bytes)))
}

/// The words of a message for the list of chats, and whether they begin with what it is. ZapFast shows an invitation as the
/// bare name of its group, which reads like something the person wrote.
pub fn preview(content: &Content) -> (String, bool) {
    match content {
        Content::GroupInvitation { name: Some(name), .. } => (format!("Group invite: {name}"), true),
        Content::GroupInvitation { .. } => ("Group invite".to_owned(), true),
        _ => (content.full_summary(), content.labelled()),
    }
}

/// A password on its way, which no log ever shows.
pub struct Secret(zeroize::Zeroizing<String>);

impl Secret {
    pub fn new(text: String) -> Self {
        Self(text.into())
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("…")
    }
}

/// How long a message stays pinned for everyone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinTime {
    Day,
    #[default]
    Week,
    Month,
}

impl From<PinTime> for crate::model::PinDuration {
    fn from(time: PinTime) -> Self {
        match time {
            PinTime::Day => Self::Hours24,
            PinTime::Week => Self::Days7,
            PinTime::Month => Self::Days30,
        }
    }
}

/// A person on a contact card.
#[derive(Clone, Debug, Deserialize)]
pub struct Card {
    pub name: String,
    pub phone: String,
}

/// A poll with more than a question and its answers.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Poll {
    pub question: String,
    pub options: Vec<String>,
    pub several: bool,
    /// Unix time after which nobody can vote
    pub until: Option<i64>,
    pub hide_voters: bool,
    /// Makes it a quiz
    pub correct: Option<usize>,
}

/// An event with its date.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub name: String,
    pub text: String,
    pub start: i64,
    pub end: Option<i64>,
    pub place: String,
    /// "voice" or "video" adds a call link
    pub call: String,
    pub guests: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Going,
    NotGoing,
    Maybe,
}

impl Answer {
    pub fn name(self) -> &'static str {
        match self {
            Self::Going => "going",
            Self::NotGoing => "not_going",
            Self::Maybe => "maybe",
        }
    }
}

/// A search answers with this many messages at most. `Hunt::skip` asks for the next ones.
pub const PAGE: usize = 200;

/// A search for more than words.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Hunt {
    /// Everywhere if empty
    pub chat: ChatId,
    pub text: String,
    /// "", "image", "video", "gif", "link", "audio", "voice", "document", "poll", "location", "contact", "sticker", or
    /// "media" for pictures and videos
    pub kind: String,
    /// Only messages of this person, "me" for our own
    pub sender: ChatId,
    pub from: Option<i64>,
    pub until: Option<i64>,
    /// "" is newest first, "old" oldest first, "big" the largest files first
    pub order: String,
    /// Leaves out this many of the first results
    pub skip: usize,
}

/// A voice message as text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spoken {
    pub text: String,
    /// The start of every word in tenths of a second
    pub times: Vec<u32>,
}

/// A file of a message on this computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredFile {
    pub chat: ChatId,
    pub id: String,
    pub at: i64,
    /// As in the archive: "image", "video", "audio", "document", "sticker"
    pub kind: String,
    pub path: PathBuf,
    /// Only documents have one
    pub name: String,
    pub size: u64,
}

/// Files sent together, in this order.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct FileSet {
    pub chat: ChatId,
    pub files: Vec<SetFile>,
    /// Sends the original files, also of pictures and videos
    pub documents: bool,
    pub view_once: bool,
    /// The first file answers this message
    #[serde(skip)]
    pub quoting: Option<crate::model::ReplyTarget>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SetFile {
    pub path: PathBuf,
    pub caption: Option<String>,
    pub mentions: Vec<String>,
    /// A silent video that repeats
    pub gif: bool,
    /// A round video message
    pub note: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Ask {
    SendSet(Box<FileSet>),
    /// Sends a message again that could not be sent
    Retry { chat: ChatId, id: String },
    PinFor { chat: ChatId, id: String, time: PinTime },
    /// Keeps a disappearing message for everyone, or lets it go again
    Keep { chat: ChatId, id: String, on: bool },
    /// Deletes somebody else's message for everyone, as an admin of the group
    RevokeAsAdmin { chat: ChatId, id: String },
    EditCaption { chat: ChatId, id: String, text: String },
    /// Reports the last messages of a chat to WhatsApp, or chosen ones
    Report { chat: ChatId, #[serde(default)] messages: Vec<String> },
    /// Shows messages to the admins of a group
    ReportToAdmins { chat: ChatId, messages: Vec<String> },
    Hunt(Hunt),
    /// Answers an announcement of a community, where only admins write messages
    Comment { chat: ChatId, id: String, text: String },

    // What can be sent
    /// Adds a pack of stickers from a .wastickers or .zip file
    ImportStickers { path: PathBuf },
    SendCards { chat: ChatId, people: Vec<Card> },
    SendPollWith { chat: ChatId, #[serde(flatten)] poll: Poll },
    SendEvent { chat: ChatId, #[serde(flatten)] plan: Plan },
    AnswerEvent { chat: ChatId, id: String, answer: Answer, #[serde(default)] guests: i32 },
    SendPlace { chat: ChatId, latitude: f64, longitude: f64, name: String, #[serde(default)] address: String },
    Schedule { chat: ChatId, text: String, at: i64 },
    Unschedule { chat: ChatId, id: String },
    LoadScheduled,

    // Groups and communities
    LoadJoinRequests { chat: ChatId },
    AnswerJoinRequest { chat: ChatId, people: Vec<ChatId>, accept: bool },
    MemberTag { chat: ChatId, text: String },
    LoadTags { chat: ChatId },
    /// Whether everybody may share the invite link ("link") or send old messages to new members ("history")
    MemberRight { chat: ChatId, right: String, members: bool },
    /// Keeps others from exporting the chat and from saving its media on their own
    ChatPrivacy { chat: ChatId, on: bool },
    AcceptInvite { chat: ChatId, code: String, expires: i64, admin: ChatId },
    ShareHistory { chat: ChatId, people: Vec<ChatId> },
    CreateCommunity { name: String, #[serde(default)] text: String, #[serde(default)] groups: Vec<ChatId> },
    LinkGroups { community: ChatId, groups: Vec<ChatId> },
    UnlinkGroup { community: ChatId, group: ChatId },
    CreateSubgroup { community: ChatId, name: String, members: Vec<ChatId> },
    DeactivateCommunity { community: ChatId },

    // Chats and lists
    SaveList { #[serde(default)] id: String, name: String, chats: Vec<ChatId> },
    DeleteList { id: String },
    OrderLists { ids: Vec<String> },
    OrderFavorites { ids: Vec<ChatId> },
    PutInList { id: String, chat: ChatId, on: bool },
    /// Empties a chat together with what is starred in it
    ClearChatWhole { chat: ChatId },

    // People and the account
    /// The timer of new chats and whether links are looked at
    LoadAccount,
    LoadPerson { id: ChatId },
    FindUsername { name: String, #[serde(default)] key: String },
    ForgetContact { id: ChatId },
    LoadSecurityCode { id: ChatId },
    DefaultTimer { seconds: u32 },
    About { text: String, #[serde(default)] emoji: String, #[serde(default)] seconds: u64 },
    LoadUsername,
    /// Whether a username is still free
    CheckUsername { name: String },
    /// Sets our username, or gives it up when it is empty
    SetUsername { name: String },
    /// The digits strangers need beside the username, or none
    SetUsernameKey { key: String },
    /// The report about the "account" or its "channels": its "status", or to "request" or "delete" it
    AccountReport { kind: String, action: String },
    SaveReport { kind: String },
    LinkPreviews { on: bool },
    /// Who is left out of "My contacts except…" for "last", "profile", "status" or "groupadd"
    LoadExcept { kind: String },
    SaveExcept { kind: String, people: Vec<ChatId> },
    /// Asks the phone for all chats when it links this computer, and not only for the last months
    FullHistory { on: bool },
    /// Whether WhatsApp restricted what this account may do
    LoadLimits,
    /// Whether WhatsApp can be reached through a proxy, before it is used
    TryProxy { address: String },

    // Status
    StatusVideo { #[serde(default)] attempt: u64, path: PathBuf, #[serde(default)] caption: String },
    StatusVoice { #[serde(default)] attempt: u64, path: PathBuf, #[serde(default)] background: u32 },
    StatusText {
        #[serde(default)]
        attempt: u64,
        text: String,
        #[serde(default)]
        background: u32,
        #[serde(default)]
        font: i32,
    },
    /// The picture or the video of a status update cannot be shown and is downloaded anew
    StatusAgain { id: String },
    ReplyStatus { id: String, text: String },
    ReactStatus { id: String, emoji: String },
    DeleteStatus { id: String },
    MuteStatus { person: ChatId, on: bool },
    LoadStatusViewers { id: String },
    /// "contacts", "except" or "only", with the people meant
    StatusAudience { mode: String, #[serde(default)] people: Vec<ChatId> },
    LoadStatusAudience,

    // Channels
    FindChannel { link: String },
    /// The directory of WhatsApp: channels with these words, or those it
    /// recommends in our country
    BrowseChannels {
        #[serde(default)]
        text: String,
        /// "RECOMMENDED", "TRENDING", "POPULAR" or "NEW"
        #[serde(default)]
        view: String,
        /// Like "NEWS", or nothing for all
        #[serde(default)]
        category: String,
        /// Where the page before has ended
        #[serde(default)]
        after: Option<String>,
    },
    FollowChannel { id: ChatId },
    /// How many people a channel of ours reaches
    LoadInsights { chat: ChatId },
    /// Asks people to run a channel together with us
    InviteChannelAdmins { chat: ChatId, name: String, people: Vec<ChatId>, #[serde(default)] text: String },
    /// Says yes to such a request
    AcceptChannelAdmin { chat: ChatId },
    /// Who follows a channel of ours, and who runs it
    LoadFollowers { chat: ChatId },
    /// Messages from before we came into a group, which a member sent until then
    #[serde(skip)]
    PassedOn { chat: ChatId, until: i64, messages: Vec<whatsapp_rust::waproto::whatsapp::WebMessageInfo> },
    /// The request is known to WhatsApp and goes out as a message now
    #[serde(skip)]
    SendAdminInvite { chat: ChatId, name: String, person: ChatId, text: String, expires: i64 },
    DismissChannelAdmin { chat: ChatId, person: ChatId },
    ChannelReact { chat: ChatId, id: String, emoji: String },
    LoadChannelPosts { chat: ChatId, #[serde(default)] older: bool },
    CreateChannel { name: String, #[serde(default)] text: String },
    EditChannel { chat: ChatId, name: String, text: String },
    DeleteChannel { chat: ChatId },
    PostToChannel { chat: ChatId, text: String },
    LoadChannel { chat: ChatId },
    /// Votes in a poll of a channel, by the text of the answers
    ChannelVote { chat: ChatId, id: String, options: Vec<String> },
    EditPost { chat: ChatId, id: String, text: String },
    DeletePost { chat: ChatId, id: String },
    /// Without a path the picture is removed
    ChannelPicture { chat: ChatId, #[serde(default)] path: Option<PathBuf> },

    // Calls
    CreateCallLink { video: bool },
    RaiseHand { on: bool },
    CallReaction { emoji: String },
    AddToCall { people: Vec<ChatId> },
    AdmitToCall { person: ChatId, on: bool },
    CallApproval { on: bool },
    /// Shows the screen or a window in the call. The desktop asks which one
    ShareScreen { on: bool },
    /// The desktop has a picture for us, or ended it
    #[serde(skip)]
    ScreenChosen { on: bool },
    /// Ends the running call for the one that is ringing beside it, or turns that one away
    AnswerSecond { on: bool },

    /// Wants to hear when a person is online, whether their chat is open or not
    WatchOnline { chat: ChatId },

    // What only this computer knows about messages
    /// Reminds of a message at a moment, or at another one than before. Without an id it is the chat as a whole
    Remind { chat: ChatId, id: String, at: i64 },
    /// The reminder was shown and waits to be ticked off
    Reminded { chat: ChatId, id: String },
    ForgetReminder { chat: ChatId, id: String },
    LoadReminders,
    /// Adds a tag or changes it
    SaveMark(Mark),
    DeleteMark { mark: String },
    MarkMessages { mark: String, messages: Vec<(ChatId, String)>, on: bool },
    LoadMarks,
    LoadMarkedWith { mark: String },
    LoadVersions { chat: ChatId, id: String },
    /// Whether messages that others delete for everyone are kept from now on
    KeepDeleted { on: bool },
    LoadDeleted,
    /// Whether the profile pictures people and groups had before are kept from now on
    KeepPortraits { on: bool },
    /// Asks for the earlier pictures of a person or group
    LoadPortraits { person: ChatId },
    DeletePortrait { portrait: i64 },
    /// Asks for a deleted message as it was before
    ShowDeleted { chat: ChatId, id: String },
    /// Nothing in a chat up to this moment needs an answer. 0 takes it back
    NoAnswer { chat: ChatId, through: i64 },
    /// Marks a chat as read on our own devices and says nothing to the others
    /// and notes the messages for `TellRead`, if they may hear of it later
    ReadQuietly { chat: ChatId, noted: bool },
    /// Who got and read one of our messages, asked once
    Readers { chat: ChatId, message: String },
    /// The first message of a day in a chat, or the nearest one
    FindDay { chat: ChatId, from: i64 },
    /// Tells the others what was read quietly
    TellRead { chat: ChatId },

    /// Files on this computer, by chat and kind
    LoadFiles,
    /// Deletes files of messages from this computer. They can be downloaded again
    DeleteFiles { files: Vec<(ChatId, String)> },
    /// Deletes the oldest files until all of them together take less than this
    TrimFiles { limit: u64 },
    /// New downloads of these chats go to a folder of their own
    ChatFolders { folders: BTreeMap<ChatId, PathBuf> },
    /// All chats in one file with a password of its own
    #[serde(skip)]
    Backup { path: PathBuf, password: Secret },
    /// Adds the messages of a backup that are missing here
    #[serde(skip)]
    Restore { path: PathBuf, password: Secret },
    #[serde(skip)]
    FilesDeleted { files: Vec<(ChatId, String)> },

    // Answers of our own tasks
    #[serde(skip)]
    KeptHere { chat: ChatId, id: String, on: bool },
    /// The link of an event's call is there
    #[serde(skip)]
    EventReady { chat: ChatId, plan: Plan, link: String },
    /// The message waits for its time
    #[serde(skip)]
    ScheduledHere(Box<Scheduled>),
    #[serde(skip)]
    UnscheduledHere { chat: ChatId, id: String },
    /// A message may have reached its time
    #[serde(skip)]
    Due,
    #[serde(skip)]
    AnsweredHere { chat: ChatId, id: String, answer: Answer, guests: i32 },
    /// Reads a group's settings again
    #[serde(skip)]
    RefreshGroup { chat: ChatId },
    /// We are a member of this group now
    #[serde(skip)]
    Joined { chat: ChatId },
    #[serde(skip)]
    ClearedWhole { chat: ChatId, through: i64 },
    #[serde(skip)]
    DefaultTimerSet { seconds: u32 },
    /// The file of a status update is uploaded
    #[serde(skip)]
    StatusReady { attempt: u64, message: Box<wa::Message>, content: Box<Content>, background: Option<u32> },
    #[serde(skip)]
    StatusSent { attempt: u64, id: String, content: Box<Content>, background: Option<u32>, raw: Vec<u8> },
    #[serde(skip)]
    StatusGone { id: String },
    /// Tells WhatsApp which status updates were seen here
    #[serde(skip)]
    TellStatusReads,
    /// Of those that were not sent it hears later
    #[serde(skip)]
    StatusReadsTold { ids: Vec<String>, sent: bool },
    #[serde(skip)]
    ChannelPosts { chat: ChatId, posts: Vec<Post>, older: bool },
    #[serde(skip)]
    ChannelFollowed { chat: ChatId, name: String },
    #[serde(skip)]
    ChannelReacted { chat: ChatId, id: String, emoji: String },
    #[serde(skip)]
    TagHere { chat: ChatId, text: String },
    /// Our vote did not reach the channel, so the numbers before it count again
    #[serde(skip)]
    VoteFailed { chat: ChatId, id: String, votes: Vec<(String, u64)>, vote: Vec<String> },
    /// A post of our own has a new text, or is gone without one
    #[serde(skip)]
    PostChanged { chat: ChatId, id: String, text: Option<String> },
    #[serde(skip)]
    Commented { chat: ChatId, id: String, text: String, comment: String },
    #[serde(skip)]
    ChannelRenamed { chat: ChatId, name: String },
    #[serde(skip)]
    ChannelDeleted { chat: ChatId },
}

/// How sending old messages to new members went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryAnswer {
    Sent,
    /// Sent, but WhatsApp said nothing about it
    Unknown,
    Failed(String),
}

/// Somebody who saw one of our status updates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StatusView {
    pub person: ChatId,
    pub at: i64,
    pub reaction: String,
}

/// A post of a channel, read from the server.
#[derive(Clone, Debug)]
pub struct Post {
    pub id: String,
    pub server: u64,
    pub at: i64,
    pub mine: bool,
    /// The message as WhatsApp sent it, nothing for a deleted one
    pub raw: Vec<u8>,
    pub reactions: Vec<(String, u64)>,
    pub views: Option<u64>,
    /// How often each answer of a poll was chosen, by the hash of its text
    pub votes: Vec<(String, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Scheduled {
    pub chat: ChatId,
    pub id: String,
    pub at: i64,
    pub text: String,
    /// Set if WhatsApp keeps the message and sends it even while this computer is off. Without it WhatsLight sends it
    #[serde(skip)]
    pub reveal: Option<String>,
}

/// A message somebody wants to come back to, or a chat as a whole.
#[derive(Clone, Debug)]
pub struct Reminder {
    pub chat: ChatId,
    pub message: Option<Message>,
    pub at: i64,
    /// It was shown already and waits to be ticked off
    pub told: bool,
}

/// A tag for messages, which only this computer knows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub id: String,
    pub name: String,
    pub colour: String,
}

/// What a message said since a moment, 0 if nobody knows since when.
#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub at: i64,
    pub text: String,
    pub mentions: Vec<crate::model::MentionRef>,
}

/// A profile picture as it was until a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Portrait {
    pub id: i64,
    pub at: i64,
    pub picture: Vec<u8>,
}

/// Something that happened in a chat and is shown between its messages, such as "Anna added Ben".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    pub at: i64,
    /// "create", "add", "join", "leave", "remove", "promote", "demote", "subject", "icon", "description", "link",
    /// "locked", "unlocked", "announce", "everyone", "approval", "security", "number", "delete"
    pub kind: String,
    /// Who did it, empty if unknown
    pub who: ChatId,
    /// To whom
    pub whom: Vec<ChatId>,
    pub text: String,
}

#[derive(Debug)]
pub enum Tell {
    /// A file did not reach WhatsApp. The window offers to try again with the same files
    UploadFailed { files: Box<Command>, chat: ChatId, name: String, error: String },
    /// More about messages than their content says, by their ids
    Details(Vec<(String, Value)>),
    /// The disappearing messages of a chat that somebody kept
    Kept { chat: ChatId, ids: Vec<String> },
    /// Everything that happened in a chat, or only what is new
    Notices { chat: ChatId, items: Vec<Notice>, all: bool },
    Found { hunt: Hunt, messages: Vec<Message> },
    JoinRequests { chat: ChatId, people: Vec<(ChatId, i64)> },
    Scheduled(Vec<Scheduled>),
    /// All reminders, the next one first
    Reminders(Vec<Reminder>),
    /// All tags, and which message has which: chat, message, tag
    Marks { marks: Vec<Mark>, marked: Vec<(ChatId, String, String)> },
    MarkedWith { mark: String, list: Vec<crate::archive::Starred> },
    /// What a message said, from its first words to those it has now
    Versions { chat: ChatId, id: String, list: Vec<Version> },
    /// The deleted messages that can be shown: chat, message, and when it was deleted, 0 if nobody knows
    Deleted(Vec<(ChatId, String, i64)>),
    /// A deleted message as it was before
    ShowDeleted(Box<Message>),
    /// The pictures somebody had before, the latest first
    Portraits { person: ChatId, list: Vec<Portrait> },
    /// People whose status updates stay out of sight
    MutedStatus(Vec<ChatId>),
    StatusViewers { id: String, people: Vec<StatusView> },
    Readers(crate::model::MessageReceipts),
    /// The message, its time, and whether it is the oldest one of the chat
    FoundDay { chat: ChatId, from: i64, found: Option<(String, i64, bool)> },
    /// Every file in the cache with its real size
    Files(Vec<StoredFile>),
    /// These messages have no file any more
    FilesDeleted(Vec<(ChatId, String)>),
    /// WhatsApp's servers do not have the file of a message any more, so the phone is asked for it
    AskingPhone(String),
    BackedUp(Result<PathBuf, String>),
    /// The account has to start anew to show what was added
    Restored(Result<crate::archive::Added, String>),
    /// Opens a chat, for example a group just joined
    Open(ChatId),
    /// The call that rings beside the running one, or that it stopped
    SecondCall(Option<Box<crate::calls::CallUpdate>>),
    /// A short word about something that worked
    Done(String),
    /// Anything the window shows as it comes
    Event(&'static str, Value),
}
