//! Everything the app knows, and the loop that keeps the window up to date.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use engine::archive::{Pinned, Starred};
use engine::backend::{Backend, Command, LinkStatus, Waker};
use engine::blocking::Blocklist;
use engine::calls::{CallUpdate, DeviceList};
use engine::model::{
    Chat, ChatActivity, ChatMedia, CommunityInfo, ComposedPreview, Contact, Gif, InviteInfo, Message, MessageReceipts,
    StatusUpdate, StickerPack, StorageStats, Upload,
};
use engine::more::{Ask, Spoken};
use engine::paths::{AccountDirs, AppDirs};
use engine::privacy::Snapshot;
use serde_json::json;

use crate::demo::Demo;
use crate::extra::{Deleting, Locks};
use crate::media::Media;
use crate::more::More;
use crate::names::LOCALE;
use crate::output::Output;
use crate::settings::Settings;
use crate::speech::Speech;
use crate::timeline::{Conversation, Divider};
use crate::voice::Voice;
use crate::{Input, Options, Window};

/// Somebody's "typing…" goes away after this if nothing more comes.
const TYPING_TIMEOUT: Duration = Duration::from_secs(12);
/// Our own "typing…" ends this long after the last key.
const COMPOSING_TIMEOUT: Duration = Duration::from_secs(5);
/// Many events in a row, as in the first sync, update the window only this often.
const PAUSE: Duration = Duration::from_millis(25);
/// Times such as "Yesterday" and muted chats change without an event.
const MINUTE: Duration = Duration::from_secs(60);

pub(crate) struct Typing {
    pub sender: String,
    pub activity: ChatActivity,
    pub since: Instant,
}

#[derive(Clone, Default)]
pub(crate) struct Presence {
    pub online: bool,
    pub last_seen: Option<i64>,
}

#[derive(Default)]
pub(crate) struct Gifs {
    pub query: String,
    pub request: u64,
    pub waiting: bool,
    pub found: Vec<Gif>,
    pub next: Option<usize>,
    pub error: String,
}

#[derive(Default)]
pub(crate) struct Stickers {
    pub favorites: Vec<PathBuf>,
    pub packs: Vec<StickerPack>,
    pub recent: Vec<PathBuf>,
    pub received: Vec<PathBuf>,
    pub emojis: HashMap<PathBuf, Vec<String>>,
}

/// The drawer with details about a chat, group or person.
#[derive(Default)]
pub(crate) struct Info {
    pub chat: String,
    pub shared: Option<ChatMedia>,
    pub request: u64,
    pub invite_link: String,
}

pub(crate) struct Invite {
    pub code: String,
    pub found: Option<InviteInfo>,
    pub error: String,
    pub joining: bool,
}

/// What is different since the window was told last.
#[derive(Clone, Copy, Default)]
pub(crate) struct Changes {
    pub chats: bool,
    pub contacts: bool,
    pub side: bool,
}

pub(crate) struct App {
    pub backend: Backend,
    pub demo: Option<Demo>,
    pub dirs: AccountDirs,
    pub settings_file: PathBuf,
    pub settings: Settings,
    pub out: Output,
    pub changes: Changes,
    pub timeline_changed: bool,

    pub link: LinkStatus,
    pub syncing: bool,
    pub sync_percent: Option<u32>,
    /// The account was linked in this run or before
    pub linked: bool,
    pub me: Option<String>,
    pub me_lid: Option<String>,
    pub me_name: Option<String>,
    pub me_about: Option<String>,

    pub chats: Vec<Chat>,
    pub chat_index: HashMap<String, usize>,
    pub contacts: HashMap<String, Contact>,
    pub communities: Vec<CommunityInfo>,
    pub conversations: HashMap<String, Conversation>,
    pub avatars: HashMap<String, Option<PathBuf>>,
    pub avatar_versions: HashMap<String, u32>,
    pub presence: HashMap<String, Presence>,
    pub typing: HashMap<String, Vec<Typing>>,
    pub blocklist: Blocklist,
    pub drafts: HashMap<String, String>,
    pub stars: HashMap<String, HashSet<String>>,
    pub pins: HashMap<String, Vec<Pinned>>,
    pub downloads: HashMap<String, u8>,
    pub uploads: Vec<Upload>,
    /// Voice messages as text, by the id of the message
    pub transcripts: HashMap<String, Spoken>,
    pub speech: Speech,

    /// "chats", "calls", "status", "channels", "communities", "archived", "starred", "settings"
    pub page: String,
    pub focused: bool,
    pub search: String,
    /// Only photos, links and so on, everything if empty
    pub search_kind: String,
    pub search_hits: Vec<Message>,
    pub search_hits_for: String,
    /// Chats read while the filter "Unread" is on stay in the list until it changes
    pub kept_unread: HashSet<String>,
    pub show_archived: bool,
    pub open_chat: Option<String>,
    pub divider: Option<Divider>,
    pub unfolded: HashSet<String>,
    /// A message to scroll to, and whether the archive was asked for it already
    pub wanted: Option<(String, bool)>,
    pub show_message: Option<String>,
    pub chat_search: String,
    pub chat_search_hits: Vec<Message>,
    pub starred: Vec<Starred>,
    pub receipts: Option<MessageReceipts>,
    pub info: Option<Info>,
    pub invite: Option<Invite>,

    pub composing: bool,
    pub last_key: Option<Instant>,
    /// The link the composer was asked about, and what its page says
    pub preview: Option<(String, Option<ComposedPreview>)>,

    pub poll_voting: HashSet<String>,
    pub interactive_sending: HashSet<String>,

    pub stickers: Stickers,
    pub gifs: Gifs,
    pub statuses: Vec<StatusUpdate>,
    pub status_attempt: u64,
    pub call_log: Vec<Message>,
    pub calls_seen: i64,
    pub call: Option<CallUpdate>,
    pub call_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub call_dismissed: Option<u64>,
    pub call_farewell: Option<Instant>,
    pub call_slots: HashSet<String>,
    pub devices: DeviceList,

    pub voice: Voice,
    pub privacy: Snapshot,
    pub storage: Option<StorageStats>,
    pub requests: u64,
    pub more: More,
    pub media: Media,
    pub locks: Locks,
    /// No notices for now, one for several chats follows
    pub silent: bool,
    pub deleting: Option<Deleting>,
    /// The export that runs, with its numbers so far
    pub exporting: Option<(u64, serde_json::Value)>,
}

pub(crate) fn run(options: Options, window: Window, wake: Sender<Input>, received: Receiver<Input>) {
    let mut app = App::new(&options, window, wake);
    app.begin();
    app.refresh();
    let mut told = Instant::now();
    let mut minute = Instant::now();
    loop {
        // Requests of the user are answered at once, events may gather for a moment
        let mut inputs = match app.pause() {
            Some(pause) => match received.recv_timeout(pause) {
                Ok(input) => vec![input],
                Err(RecvTimeoutError::Timeout) => Vec::new(),
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match received.recv() {
                Ok(input) => vec![input],
                Err(_) => break,
            },
        };
        inputs.extend(received.try_iter());
        while inputs.iter().all(|input| matches!(input, Input::Wake)) && !inputs.is_empty() {
            let Some(rest) = PAUSE.checked_sub(told.elapsed()).filter(|rest| !rest.is_zero()) else { break };
            match received.recv_timeout(rest) {
                Ok(input) => inputs.push(input),
                Err(_) => break,
            }
        }
        if inputs.iter().any(|input| matches!(input, Input::Stop)) {
            break;
        }
        for input in inputs {
            match input {
                Input::Request(json) => app.request(&json),
                Input::Speech(news) => app.speech_news(news),
                Input::Wake | Input::Stop => {}
            }
        }
        app.collect_events();
        app.tick();
        if minute.elapsed() > MINUTE {
            minute = Instant::now();
            app.changes = Changes { chats: true, side: true, contacts: false };
            app.timeline_changed = true;
        }
        app.refresh();
        told = Instant::now();
    }
    app.end();
}

impl App {
    fn new(options: &Options, window: Window, wake: Sender<Input>) -> Self {
        let app_dirs = match &options.folder {
            Some(folder) => AppDirs::under(std::path::Path::new(folder)),
            None => AppDirs::discover(),
        };
        let dirs = app_dirs.as_account();
        if !options.demo
            && let Err(error) = app_dirs.ensure()
        {
            log::error!("the folders could not be created: {error}");
        }
        crate::journal::start((!options.demo).then(|| app_dirs.log_file()).as_deref());
        let settings_file = app_dirs.settings_file();
        let settings = if options.demo { Settings::default() } else { Settings::load(&settings_file) };
        let speech = Speech::new(&app_dirs.state, wake.clone());
        let waker = Waker::default();
        waker.attach(&egui::Context::new(move |_| {
            let _ = wake.send(Input::Wake);
        }));
        let (backend, demo) = if options.demo {
            let (backend, _) = Backend::detached();
            (backend, Some(Demo::new(&dirs.state, options.unlinked)))
        } else {
            (Backend::spawn(dirs.clone(), LOCALE, waker.clone()), None)
        };
        let mut locks = Locks::default();
        locks.app = !settings.app_lock.is_empty();
        Self {
            linked: dirs.session_db().exists() && dirs.archive_db().exists(),
            voice: Voice::new(waker, settings.voice_speed),
            backend,
            demo,
            dirs,
            settings_file,
            settings,
            out: Output::new(window),
            changes: Changes { chats: true, contacts: true, side: true },
            timeline_changed: true,
            link: LinkStatus::Starting,
            syncing: false,
            sync_percent: None,
            me: None,
            me_lid: None,
            me_name: None,
            me_about: None,
            chats: Vec::new(),
            chat_index: HashMap::new(),
            contacts: HashMap::new(),
            communities: Vec::new(),
            conversations: HashMap::new(),
            avatars: HashMap::new(),
            avatar_versions: HashMap::new(),
            presence: HashMap::new(),
            typing: HashMap::new(),
            blocklist: Blocklist::default(),
            drafts: HashMap::new(),
            stars: HashMap::new(),
            pins: HashMap::new(),
            downloads: HashMap::new(),
            uploads: Vec::new(),
            transcripts: HashMap::new(),
            speech,
            page: "chats".into(),
            focused: false,
            search: String::new(),
            search_kind: String::new(),
            search_hits: Vec::new(),
            search_hits_for: String::new(),
            kept_unread: HashSet::new(),
            show_archived: false,
            silent: false,
            open_chat: None,
            divider: None,
            unfolded: HashSet::new(),
            wanted: None,
            show_message: None,
            chat_search: String::new(),
            chat_search_hits: Vec::new(),
            starred: Vec::new(),
            receipts: None,
            info: None,
            invite: None,
            composing: false,
            last_key: None,
            preview: None,
            poll_voting: HashSet::new(),
            interactive_sending: HashSet::new(),
            stickers: Stickers::default(),
            gifs: Gifs::default(),
            statuses: Vec::new(),
            status_attempt: 0,
            call_log: Vec::new(),
            calls_seen: engine::util::now(),
            call: None,
            call_cancel: None,
            call_dismissed: None,
            call_farewell: None,
            call_slots: HashSet::new(),
            devices: DeviceList::default(),
            privacy: Snapshot::default(),
            storage: None,
            requests: 0,
            more: More::default(),
            media: Media::default(),
            locks,
            deleting: None,
            exporting: None,
        }
    }

    /// Lets the engine open its files and connect.
    fn begin(&mut self) {
        if let Some(start) = self.backend.take_startup() {
            let _ = start.send(());
        }
        self.send(Command::SetDownloadFolder(self.settings.download_folder.clone().map(PathBuf::from)));
        self.tell_devices();
        engine::call_audio::echo::suppress_noise(self.settings.noise_suppression);
        self.send(Command::SetKeepChatsArchived(self.settings.keep_archived));
        if !self.settings.proxy.is_empty() {
            self.send(Command::SetProxy(self.settings.proxy.clone()));
        }
        if self.settings.full_history {
            self.ask(Ask::FullHistory { on: true });
        }
        self.send(Command::LoadTranscripts);
        self.send(Command::LoadCallLog);
        self.send(Command::LoadStatuses);
        self.ask(Ask::LoadScheduled);
        self.ask(Ask::LoadStatusAudience);
        self.tell_folders();
        for event in self.demo.as_mut().map(Demo::beginning).unwrap_or_default() {
            self.event(event);
        }
    }

    fn end(&mut self) {
        self.finish_deleting();
        self.stop_composing();
        self.voice.stop();
        self.end_speech();
        self.backend.request_shutdown();
        self.backend.wait_for_shutdown(Instant::now() + Duration::from_secs(4));
    }

    pub(crate) fn send(&mut self, command: Command) {
        match &mut self.demo {
            Some(demo) => demo.answer(command),
            None => self.backend.send(command),
        }
    }

    fn collect_events(&mut self) {
        for event in self.backend.poll() {
            self.event(event);
        }
        while let Some(event) = self.demo.as_mut().and_then(Demo::due) {
            self.event(event);
        }
    }

    /// How long nothing can happen on its own.
    fn pause(&self) -> Option<Duration> {
        let mut pause = MINUTE;
        for typing in self.typing.values().flatten() {
            pause = pause.min(TYPING_TIMEOUT.saturating_sub(typing.since.elapsed()));
        }
        if let Some(key) = self.last_key {
            pause = pause.min(COMPOSING_TIMEOUT.saturating_sub(key.elapsed()));
        }
        if let Some(until) = self.call_farewell {
            pause = pause.min(until.saturating_duration_since(Instant::now()));
        }
        if self.call.as_ref().is_some_and(|call| call.started.is_some()) {
            pause = pause.min(Duration::from_millis(500));
        }
        if let Some(due) = self.demo.as_ref().and_then(Demo::next) {
            pause = pause.min(due);
        }
        for own in [self.voice.pause(), self.speech.pause(), self.more.pause(), self.pause_extra()].into_iter().flatten() {
            pause = pause.min(own);
        }
        Some(pause.max(Duration::from_millis(5)))
    }

    fn tick(&mut self) {
        let mut stopped = false;
        self.typing.retain(|_, typing| {
            let before = typing.len();
            typing.retain(|one| one.since.elapsed() < TYPING_TIMEOUT);
            stopped |= typing.len() != before;
            !typing.is_empty()
        });
        if stopped {
            self.changes.chats = true;
            self.changes.side = true;
            self.timeline_changed = true;
        }
        if self.last_key.is_some_and(|key| key.elapsed() >= COMPOSING_TIMEOUT) {
            self.stop_composing();
        }
        self.tick_call();
        self.tick_voice();
        self.tick_speech();
        self.tick_more();
        self.tick_extra();
    }

    pub(crate) fn stop_composing(&mut self) {
        self.last_key = None;
        if std::mem::take(&mut self.composing)
            && let Some(chat) = self.open_chat.clone()
        {
            self.send(Command::Composing { chat, composing: false });
        }
    }

    pub(crate) fn toast(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.silent || text.is_empty() {
            return;
        }
        self.out.event("toast", json!({ "text": text, "error": false }));
    }

    pub(crate) fn fail(&mut self, text: impl Into<String>) {
        self.out.event("toast", json!({ "text": text.into(), "error": true }));
    }

    pub(crate) fn next_request(&mut self) -> u64 {
        self.requests += 1;
        self.requests
    }

    /// Tells the window what is different now.
    fn refresh(&mut self) {
        let changes = std::mem::take(&mut self.changes);
        if changes.chats {
            let (of, lines) = self.chat_rows();
            self.out.list("chats", &of, lines);
            let counters = self.counters();
            self.out.set("counts", &counters);
        }
        if changes.contacts {
            let lines = self.contact_rows();
            self.out.list("contacts", "", lines);
        }
        if changes.chats || changes.side || self.timeline_changed {
            self.tell_side();
        }
        if std::mem::take(&mut self.timeline_changed) {
            match self.timeline() {
                Some((chat, lines)) => self.out.list("timeline", &chat, lines),
                None => self.out.list("timeline", "", Vec::new()),
            }
        }
        if let Some(message) = self.show_message.take() {
            self.out.event("show", json!({ "message": message }));
        }
        self.out.flush();
    }
}
