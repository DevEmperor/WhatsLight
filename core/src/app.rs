//! Everything the app knows of one account, and how the window is kept up to date. The loop is in `accounts.rs`.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use engine::archive::{Pinned, Starred};
use engine::backend::{Backend, Command, Event, LinkStatus, Waker};
use engine::blocking::Blocklist;
use engine::calls::{CallUpdate, DeviceList};
use engine::model::{
    Chat, ChatActivity, ChatMedia, CommunityInfo, ComposedPreview, Contact, Gif, InviteInfo, Message, MessageReceipts,
    StatusUpdate, StickerPack, StorageStats, Upload,
};
use engine::more::{Ask, Spoken};
use engine::paths::AccountDirs;
use engine::privacy::Snapshot;
use serde_json::json;

use crate::demo::Demo;
use crate::extra::{Deleting, Locks};
use crate::guard;
use crate::closed::Closed;
use crate::held::Held;
use crate::keep::Keep;
use crate::media::Media;
use crate::more::More;
use crate::language::locale;
use crate::output::Output;
use crate::panes::{MAIN, View};
use crate::settings::Settings;
use crate::speech::Speech;
use crate::timeline::{Conversation, Divider};
use crate::voice::Voice;
use crate::{Input, Window};

/// Somebody's "typing…" goes away after this if nothing more comes.
const TYPING_TIMEOUT: Duration = Duration::from_secs(12);
/// Our own "typing…" ends this long after the last key.
const COMPOSING_TIMEOUT: Duration = Duration::from_secs(5);
/// Nobody is offline who only goes from one window to another.
const UNUSED: Duration = Duration::from_secs(1);
/// Many events in a row, as in the first sync, update the window only this often.
pub(crate) const PAUSE: Duration = Duration::from_millis(25);
/// Times such as "Yesterday" and muted chats change without an event.
pub(crate) const MINUTE: Duration = Duration::from_secs(60);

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
    /// A message whose sticker somebody clicked on. The answer waits for the lists above, which may never have been asked for
    pub asked: Option<String>,
    /// A new pack by its name, and the first sticker for it
    pub filling: Option<(String, PathBuf)>,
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
    /// The folder for what belongs to all accounts
    pub shared: PathBuf,
    pub settings_file: PathBuf,
    pub settings: Settings,
    /// The other accounts still have to hear of these
    pub changed_settings: Vec<(String, serde_json::Value)>,
    /// Somebody looks at their own account with a development build, see `guard.rs`
    pub only_looks: bool,
    /// There is no other account
    pub alone: bool,
    /// The account is unlinked and its files can go
    pub removed: bool,
    /// The archive has more in it than we know, so the account starts anew and says this
    pub anew: Option<String>,
    /// Chats and messages
    pub unread: (u64, u64),
    /// Chats with a message from while nobody looked at WhatsLight, and when the first one came
    pub unseen: HashMap<String, i64>,
    /// The window that is worked with, and those that wait meanwhile. See `panes.rs`
    pub pane: u64,
    pub views: Vec<View>,
    /// The window somebody used last. It gets the answers of the engine
    pub front: u64,
    /// The window with the list of chats should come up, something was opened there from another one
    pub to_front: bool,
    /// When the last window lost the keys. Going from one to another is no reason to be offline
    pub unused: Option<Instant>,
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
    pub large_avatars: HashMap<String, (Option<PathBuf>, u32)>,
    pub presence: HashMap<String, Presence>,
    pub typing: HashMap<String, Vec<Typing>>,
    pub blocklist: Blocklist,
    pub drafts: HashMap<String, String>,
    pub stars: HashMap<String, HashSet<String>>,
    pub pins: HashMap<String, Vec<Pinned>>,
    pub downloads: HashMap<String, u8>,
    /// Files somebody clicked on, who wants to know why one does not come
    pub clicked: HashSet<String>,
    /// Files neither WhatsApp nor the phone had, and since when. Only a click asks for them again soon
    pub lost: HashMap<String, (Instant, String)>,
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
    /// The search in the chat whose answer is awaited, 0 for none
    pub chat_search_request: u64,
    pub chat_searches: u64,
    pub starred: Vec<Starred>,
    /// The chat whose starred messages the drawer shows, and those
    pub starred_in: Option<String>,
    pub chat_starred: Vec<Starred>,
    pub receipts: Option<MessageReceipts>,
    /// The poll whose votes the drawer shows
    pub votes_of: Option<String>,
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
    /// In the account. Nobody hears then what we have read, and we do not show what others have
    pub receipts_off: bool,
    pub storage: Option<StorageStats>,
    pub requests: u64,
    pub more: More,
    pub keep: Keep,
    pub media: Media,
    pub locks: Locks,
    /// No notices for now, one for several chats follows
    pub silent: bool,
    pub deleting: Option<Deleting>,
    /// New messages that could not be decrypted yet, nobody was told about them
    pub closed: Vec<Closed>,
    /// What we sent but can still take back, in order
    pub held: Vec<Held>,
    pub held_count: u64,
    /// The export that runs, with its numbers so far
    pub exporting: Option<(u64, serde_json::Value)>,
}

/// Where an account has its files, and what it begins with.
pub(crate) struct Place {
    pub dirs: AccountDirs,
    /// The folder for what belongs to all accounts
    pub shared: PathBuf,
    pub settings_file: PathBuf,
    pub settings: Settings,
    pub demo: Option<Demo>,
}

impl App {
    pub(crate) fn new(account: &str, place: Place, window: Window, wake: Sender<Input>) -> Self {
        let Place { dirs, shared, settings_file, settings, demo } = place;
        let speech = Speech::new(&shared, account, wake.clone());
        let waker = Waker::default();
        waker.attach(&egui::Context::new(move |_| {
            let _ = wake.send(Input::Wake);
        }));
        let backend = if demo.is_some() {
            Backend::detached().0
        } else {
            Backend::spawn(dirs.clone(), locale(), waker.clone())
        };
        let mut locks = Locks::default();
        locks.app = !settings.app_lock.is_empty();
        Self {
            linked: demo.is_none() && dirs.session_db().exists() && dirs.archive_db().exists(),
            voice: Voice::new(waker, settings.voice_speed),
            backend,
            demo,
            dirs,
            shared,
            settings_file,
            settings,
            changed_settings: Vec::new(),
            only_looks: guard::wanted(),
            alone: true,
            removed: false,
            anew: None,
            unread: (0, 0),
            unseen: HashMap::new(),
            pane: MAIN,
            views: Vec::new(),
            front: MAIN,
            to_front: false,
            unused: None,
            out: Output::new(window, account),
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
            large_avatars: HashMap::new(),
            presence: HashMap::new(),
            typing: HashMap::new(),
            blocklist: Blocklist::default(),
            drafts: HashMap::new(),
            stars: HashMap::new(),
            pins: HashMap::new(),
            downloads: HashMap::new(),
            clicked: HashSet::new(),
            lost: HashMap::new(),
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
            chat_search_request: 0,
            chat_searches: 0,
            starred: Vec::new(),
            starred_in: None,
            chat_starred: Vec::new(),
            receipts: None,
            votes_of: None,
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
            receipts_off: false,
            storage: None,
            requests: 0,
            more: More::default(),
            keep: Keep::default(),
            media: Media::default(),
            locks,
            deleting: None,
            closed: Vec::new(),
            held: Vec::new(),
            held_count: 0,
            exporting: None,
        }
    }

    /// Lets the engine open its files and connect.
    pub(crate) fn begin(&mut self) {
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
        self.forget_gifs();
        self.send(Command::LoadTranscripts);
        self.send(Command::LoadCallLog);
        self.send(Command::LoadStatuses);
        self.ask(Ask::LoadScheduled);
        self.ask(Ask::LoadReminders);
        self.ask(Ask::LoadMarks);
        self.ask(Ask::KeepDeleted { on: self.settings.keep_deleted });
        self.ask(Ask::KeepPortraits { on: self.settings.keep_portraits });
        self.ask(Ask::LoadDeleted);
        self.ask(Ask::LoadStatusAudience);
        self.tell_folders();
        for event in self.demo.as_mut().map(Demo::beginning).unwrap_or_default() {
            self.event(event);
        }
    }

    /// Asks the engine to end. It still takes a moment until its files are closed.
    pub(crate) fn say_goodbye(&mut self) {
        self.release_all();
        self.finish_deleting();
        self.in_every_pane(Self::stop_composing);
        self.voice.stop();
        self.end_speech();
        self.backend.request_shutdown();
    }

    /// Another account is shown from now on. The open chat stays open for later.
    pub(crate) fn leave_window(&mut self) {
        self.focused = false;
        self.tell_online();
        self.finish_deleting();
        self.stop_composing();
        self.voice.stop();
        self.cancel_recording();
        self.stop_test();
        self.hide_locked();
        if let Some(chat) = self.open_chat.clone() {
            self.save_draft(&chat);
        }
        self.search.clear();
        self.search_kind.clear();
        self.search_hits.clear();
        self.search_hits_for.clear();
        self.chat_search.clear();
        self.chat_search_hits.clear();
        self.chat_search_request = 0;
        self.preview = None;
        self.info = None;
        self.invite = None;
        self.receipts = None;
        self.votes_of = None;
        self.page = "chats".into();
        self.show_archived = false;
        self.kept_unread.clear();
    }

    pub(crate) fn enter_window(&mut self, focused: bool) {
        self.focused = focused;
        self.tell_online();
        if focused && let Some(chat) = self.open_chat.clone() {
            self.read_if_seen(&chat);
        }
        self.changes = Changes { chats: true, contacts: true, side: true };
        self.timeline_changed = true;
    }

    pub(crate) fn send(&mut self, command: Command) {
        if self.only_looks && !guard::passes(&command, |chat| self.is_me(chat)) {
            return log::info!("held back: {}", guard::name(&command));
        }
        match &mut self.demo {
            Some(demo) => demo.answer(command),
            None => self.backend.send(command),
        }
    }

    pub(crate) fn collect_events(&mut self) {
        for event in self.backend.poll() {
            self.event_in_front(event);
        }
        while let Some(event) = self.demo.as_mut().and_then(Demo::due) {
            self.event_in_front(event);
        }
    }

    /// What was asked for in a window is told there.
    fn event_in_front(&mut self, event: Event) {
        let front = if self.has_pane(self.front) { self.front } else { MAIN };
        self.in_pane(front, |app| app.event(event));
    }

    /// How long nothing can happen on its own.
    pub(crate) fn pause(&self) -> Duration {
        let mut pause = MINUTE;
        for typing in self.typing.values().flatten() {
            pause = pause.min(TYPING_TIMEOUT.saturating_sub(typing.since.elapsed()));
        }
        for key in self.last_key.into_iter().chain(self.views.iter().filter_map(|view| view.last_key)) {
            pause = pause.min(COMPOSING_TIMEOUT.saturating_sub(key.elapsed()));
        }
        if let Some(since) = self.unused {
            pause = pause.min(UNUSED.saturating_sub(since.elapsed()));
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
        let reminder = self.keep.pause().filter(|_| !self.quiet_now());
        let speech = self.speech.pause(self.speech_rest());
        let own = [self.voice.pause(), speech, self.more.pause(), self.pause_extra(), self.pause_held(), self.pause_closed(), reminder];
        for own in own.into_iter().flatten() {
            pause = pause.min(own);
        }
        pause
    }

    pub(crate) fn tick(&mut self) {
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
        self.in_every_pane(|app| {
            if app.last_key.is_some_and(|key| key.elapsed() >= COMPOSING_TIMEOUT) {
                app.stop_composing();
            }
        });
        if self.unused.is_some_and(|since| since.elapsed() >= UNUSED) {
            self.unused = None;
            self.tell_online();
        }
        self.tick_call();
        self.tick_voice();
        self.tick_speech();
        self.tick_more();
        self.tick_extra();
        self.tick_held();
        self.tick_closed();
        self.tick_keep();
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
        self.out.event("toast", json!({ "text": engine::i18n::told(locale(), &text.into()), "error": true }));
    }

    pub(crate) fn next_request(&mut self) -> u64 {
        self.requests += 1;
        self.requests
    }

    /// Tells the windows what is different now.
    pub(crate) fn refresh(&mut self) {
        self.sweep();
        let changes = std::mem::take(&mut self.changes);
        let timeline = std::mem::take(&mut self.timeline_changed);
        let counters = changes.chats.then(|| self.counters());
        if let Some(counters) = &counters {
            let number = |key: &str| counters[key].as_u64().unwrap_or_default();
            self.unread = (number("chats"), number("messages"));
            let recent = self.recent_chats();
            self.out.set("recent", &recent);
        }
        self.in_every_pane(|app| {
            if let Some(counters) = &counters {
                app.out.set("counts", counters);
            }
            app.refresh_pane(changes, timeline);
        });
    }

    fn refresh_pane(&mut self, changes: Changes, timeline: bool) {
        if !self.out.shown() {
            // Everything is told anew once somebody looks
            if changes.side && self.out.calls() {
                self.tell_call();
            }
            self.show_message = None;
            return;
        }
        if changes.chats {
            let (of, lines) = self.chat_rows();
            self.out.list("chats", &of, lines);
        }
        if changes.contacts {
            let lines = self.contact_rows();
            self.out.list("contacts", "", lines);
        }
        if changes.chats || changes.side || timeline {
            self.tell_side();
        }
        if timeline {
            match self.timeline() {
                Some((chat, lines)) => self.out.list("timeline", &chat, lines),
                None => self.out.list("timeline", "", Vec::new()),
            }
        }
        if let Some(message) = self.show_message.take() {
            self.out.event("show", json!({ "message": message }));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::ffi::{c_char, c_void};
    use std::ops::{Deref, DerefMut};

    use engine::paths::AppDirs;

    use super::*;
    use crate::demo::Kind;

    extern "C" fn changed(_: *mut c_void, _: *const c_char, _: usize) {}
    extern "C" fn frame(_: *mut c_void, _: *const c_char, _: u32, _: u32, _: *const u8) {}

    /// With its folder, which goes when it does.
    pub(crate) struct Tested {
        app: App,
        _folder: tempfile::TempDir,
    }

    impl Deref for Tested {
        type Target = App;

        fn deref(&self) -> &App {
            &self.app
        }
    }

    impl DerefMut for Tested {
        fn deref_mut(&mut self) -> &mut App {
            &mut self.app
        }
    }

    /// The made-up chats without a window.
    pub(crate) fn app() -> Tested {
        let folder = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(folder.path());
        let place = Place {
            dirs: dirs.as_account(),
            shared: dirs.state.clone(),
            settings_file: dirs.settings_file(),
            settings: Settings::default(),
            demo: Some(Demo::new(&dirs.state, Kind::Usual)),
        };
        let window = Window { context: std::ptr::null_mut(), changed, frame };
        let mut app = App::new("1", place, window, std::sync::mpsc::channel().0);
        app.begin();
        let since = Instant::now();
        while app.chats.len() < 5 || app.link != LinkStatus::Connected {
            assert!(since.elapsed() < Duration::from_secs(20), "the made-up chats do not come");
            std::thread::sleep(Duration::from_millis(20));
            app.collect_events();
        }
        Tested { app, _folder: folder }
    }
}
