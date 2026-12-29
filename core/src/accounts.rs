//! Several accounts side by side. All of them stay connected and have an archive of their own, the window shows one.
//! Settings, tones and models for transcription belong to all of them.

use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use engine::model::AccountId;
use engine::paths::{AccountDirs, AppDirs};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::{App, Changes, MINUTE, PAUSE, Place};
use crate::demo::{Demo, Kind};
use crate::language::tr;
use crate::output::Left;
use crate::panes::MAIN;
use crate::settings::Settings;
use crate::{Input, Options, Window};

/// The first account lies directly in the folder of the app, as if it were the only one.
const FIRST: &str = "1";
/// The phone gets this long to hear that a removed account is gone.
const FAREWELL: Duration = Duration::from_secs(20);

/// So many chats fit into a start menu beside everything else.
const MOST_FOUND: usize = 6;
/// Requests that belong to the running call, whoever is shown.
const FOR_THE_CALL: [&str; 17] = [
    "answer_call",
    "decline_call",
    "hang_up",
    "mute_call",
    "mute_speaker",
    "camera",
    "call_device",
    "devices",
    "second_call",
    "answer_second",
    "raise_hand",
    "call_reaction",
    "add_to_call",
    "admit_to_call",
    "call_approval",
    "share_screen",
    "watch_level",
];

/// Which accounts there are, in `accounts.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Roster {
    /// Never used before, so a new account cannot find files of a removed one
    next: u32,
    shown: String,
    order: Vec<String>,
    /// Without notifications and without a number
    muted: Vec<String>,
    /// Removed, but their files may still be there
    leaving: Vec<String>,
}

impl Roster {
    /// `folders` holds one folder for each account but the first.
    fn load(file: &Path, folders: &Path) -> Self {
        let known: Vec<u32> = std::fs::read_dir(folders)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().to_str().filter(|name| AccountId::is_safe(name))?.parse().ok())
            .collect();
        let mut roster = match std::fs::read_to_string(file).map(|text| serde_json::from_str::<Self>(&text)) {
            Ok(Ok(roster)) => roster,
            Ok(Err(error)) => {
                log::warn!("the list of accounts could not be read, it is made from the folders: {error}");
                let _ = std::fs::rename(file, file.with_extension("json.broken"));
                let mut found = known.clone();
                found.sort_unstable();
                let order = std::iter::once(FIRST.to_owned()).chain(found.iter().map(u32::to_string)).collect();
                Self { order, ..Self::default() }
            }
            Err(_) => Self::default(),
        };
        // The names become folders, one of which may be deleted later
        for list in [&mut roster.order, &mut roster.muted, &mut roster.leaving] {
            let mut seen = std::collections::HashSet::new();
            list.retain(|id| AccountId::is_safe(id) && seen.insert(id.clone()));
        }
        let leaving = roster.leaving.clone();
        roster.order.retain(|id| !leaving.contains(id));
        if roster.order.is_empty() {
            // The first one may be gone, its place is not used again
            let id = if leaving.iter().any(|id| id == FIRST) { roster.next.max(2).to_string() } else { FIRST.into() };
            roster.order.push(id);
        }
        if !roster.order.contains(&roster.shown) {
            roster.shown = roster.order[0].clone();
        }
        let used = roster.order.iter().chain(&roster.leaving).filter_map(|id| id.parse().ok()).chain(known).max();
        roster.next = roster.next.max(used.unwrap_or(1) + 1);
        roster
    }

    fn save(&self, file: &Path) {
        let result = serde_json::to_string_pretty(self).map_err(std::io::Error::other).and_then(|text| {
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            let fresh = file.with_extension("json.new");
            std::fs::write(&fresh, text)?;
            std::fs::rename(&fresh, file)
        });
        if let Err(error) = result {
            log::warn!("the list of accounts could not be saved: {error}");
        }
    }
}

fn folders_of(dirs: &AppDirs, id: &str) -> AccountDirs {
    if id == FIRST { dirs.as_account() } else { dirs.account(&AccountId(id.to_owned())) }
}

/// The same request as if it came from the window with the list of chats.
fn without_pane(json: &str) -> String {
    let mut request: Value = serde_json::from_str(json).unwrap_or_default();
    if let Some(fields) = request.as_object_mut() {
        fields.remove("pane");
    }
    request.to_string()
}

/// Deletes everything an account had on this computer, and its key.
fn erase(dirs: &AccountDirs) {
    // The name of the key comes from the folder
    let key = engine::archive::archive_key_identity(&dirs.archive_db());
    if let Err(error) = erase_files(dirs) {
        log::warn!("not all files of a removed account could be deleted: {error}");
    }
    if let Ok(key) = key
        && let Err(error) = engine::archive::forget_archive_key(&key)
    {
        log::warn!("the key of a removed account is still in the password store: {error:#}");
    }
}

fn erase_files(dirs: &AccountDirs) -> std::io::Result<()> {
    let mut result = Ok(());
    let mut keep = |done: std::io::Result<()>| match done {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => result = Err(error),
        _ => {}
    };
    if dirs.id.as_str() == FIRST {
        // What all accounts share lies beside it
        for entry in std::fs::read_dir(&dirs.state).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if ["session.db", "archive.db"].iter().any(|own| name.to_string_lossy().starts_with(own)) {
                keep(std::fs::remove_file(entry.path()));
            }
        }
        keep(std::fs::remove_dir_all(dirs.saved_sticker_dir()));
        for folder in [dirs.media_cache_dir(), dirs.avatar_cache_dir(), dirs.sticker_cache_dir(), dirs.cache.join("gifs")] {
            keep(std::fs::remove_dir_all(folder));
        }
    } else {
        keep(std::fs::remove_dir_all(&dirs.state));
        keep(std::fs::remove_dir_all(&dirs.cache));
    }
    result
}

struct Accounts {
    dirs: AppDirs,
    window: Window,
    wake: Sender<Input>,
    demo: bool,
    roster: Roster,
    /// In the order of the roster
    apps: Vec<App>,
    /// Told the phone that they are gone and wait for its answer
    leaving: Vec<(App, Instant)>,
    erasing: Vec<std::thread::JoinHandle<()>>,
    /// The account whose call the window shows, or which would get one
    caller: String,
    focused: bool,
}

pub(crate) fn run(options: Options, window: Window, wake: Sender<Input>, received: Receiver<Input>) {
    let mut accounts = Accounts::open(&options, window, wake);
    accounts.refresh();
    let mut told = Instant::now();
    let mut minute = Instant::now();
    loop {
        // Requests of the user are answered at once, events may gather for a moment
        let mut inputs = match received.recv_timeout(accounts.pause()) {
            Ok(input) => vec![input],
            Err(RecvTimeoutError::Timeout) => Vec::new(),
            Err(RecvTimeoutError::Disconnected) => break,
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
                Input::Request(json) => accounts.request(&json),
                Input::Speech(account, news) => {
                    // A download goes on for whoever is shown, see `Speech::take_over`
                    let at = accounts.apps.iter().position(|app| app.speech.is_for(&news, &app.out.account == &*account));
                    if let Some(at) = at {
                        accounts.apps[at].speech_news(news);
                    }
                }
                Input::Wake | Input::Stop => {}
            }
        }
        let new_minute = minute.elapsed() > MINUTE;
        if new_minute {
            minute = Instant::now();
        }
        for app in &mut accounts.apps {
            app.collect_events();
            app.tick();
            if new_minute {
                app.changes = Changes { chats: true, side: true, contacts: false };
                app.timeline_changed = true;
            }
        }
        // An answer of the engine can open a chat as well
        accounts.raise();
        accounts.settle_unseen();
        accounts.share();
        accounts.let_go();
        accounts.renew();
        accounts.refresh();
        told = Instant::now();
    }
    accounts.end();
}

impl Accounts {
    fn open(options: &Options, window: Window, wake: Sender<Input>) -> Self {
        let dirs = match &options.folder {
            Some(folder) => AppDirs::under(Path::new(folder)),
            None => AppDirs::discover(),
        };
        if !options.demo
            && let Err(error) = dirs.ensure()
        {
            log::error!("the folders could not be created: {error}");
        }
        crate::journal::start((!options.demo).then(|| dirs.log_file()).as_deref());
        let mut roster = if options.demo {
            Roster { next: 2, shown: FIRST.into(), order: vec![FIRST.into()], ..Roster::default() }
        } else {
            Roster::load(&dirs.accounts_file(), &dirs.state.join("accounts"))
        };
        // The app ended before their files were gone
        if !roster.leaving.is_empty() {
            for id in std::mem::take(&mut roster.leaving) {
                erase(&folders_of(&dirs, &id));
            }
            roster.save(&dirs.accounts_file());
        }
        let settings = if options.demo { Settings::default() } else { Settings::load(&dirs.settings_file()) };
        let mut accounts = Self {
            caller: roster.shown.clone(),
            dirs,
            window,
            wake,
            demo: options.demo,
            roster,
            apps: Vec::new(),
            leaving: Vec::new(),
            erasing: Vec::new(),
            focused: false,
        };
        let kind = if options.unlinked { Kind::Unlinked } else { Kind::Usual };
        for id in accounts.roster.order.clone() {
            let app = accounts.start(&id, settings.clone(), kind);
            accounts.apps.push(app);
        }
        accounts.label();
        let shown = accounts.shown();
        accounts.apps[shown].out.show(Left::default());
        accounts.apps[shown].out.set_calls(true);
        for app in &mut accounts.apps {
            app.begin();
        }
        accounts
    }

    fn start(&self, id: &str, settings: Settings, kind: Kind) -> App {
        let place = Place {
            dirs: folders_of(&self.dirs, id),
            shared: self.dirs.state.clone(),
            settings_file: self.dirs.settings_file(),
            settings,
            demo: self.demo.then(|| Demo::new(&self.dirs.state, kind)),
        };
        if !self.demo
            && let Err(error) = place.dirs.ensure()
        {
            log::error!("the folders of an account could not be created: {error}");
        }
        App::new(id, place, self.window, self.wake.clone())
    }

    fn at(&self, id: &str) -> Option<usize> {
        self.apps.iter().position(|app| app.out.account == id)
    }

    fn shown(&self) -> usize {
        self.at(&self.roster.shown).unwrap_or_default()
    }

    fn save(&self) {
        if !self.demo {
            self.roster.save(&self.dirs.accounts_file());
        }
    }

    fn pause(&self) -> Duration {
        let own = self.apps.iter().chain(self.leaving.iter().map(|(app, _)| app)).map(App::pause);
        let farewells = self.leaving.iter().map(|(_, until)| until.saturating_duration_since(Instant::now()));
        own.chain(farewells).min().unwrap_or(MINUTE).max(Duration::from_millis(5))
    }

    fn request(&mut self, json: &str) {
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return log::error!("the window sent something that is no request");
        };
        let shown = self.shown();
        let named = request["account"].as_str().map(|id| self.at(id));
        // Something for an account that is gone by now
        if named == Some(None) {
            return;
        }
        let named = named.flatten();
        let wanted = request["do"].as_str().unwrap_or_default();
        if let Some(pane) = request["pane"].as_u64().filter(|pane| *pane != MAIN) {
            self.request_in(pane, wanted, json);
            return self.share();
        }
        if wanted == "focus" && request["on"].as_bool().unwrap_or_default() {
            self.apps.iter_mut().for_each(|app| app.front = MAIN);
        }
        match wanted {
            "show_account" => self.show(named.unwrap_or(shown)),
            "add_account" => self.add(),
            "remove_account" => self.remove(named.unwrap_or(shown)),
            "mute_account" => self.mute(named.unwrap_or(shown), request["on"].as_bool().unwrap_or_default()),
            // Whoever has forgotten the code must not get at the other accounts this way
            "unlink" if self.apps[shown].locks.app => {
                for id in self.roster.order.clone() {
                    if let Some(at) = self.at(&id).filter(|at| *at != self.shown()) {
                        self.remove(at);
                    }
                }
                let shown = self.shown();
                self.apps[shown].request(json);
            }
            "unlink" if self.apps.len() > 1 => self.remove(named.unwrap_or(shown)),
            "focus" => {
                self.focused = request["on"].as_bool().unwrap_or_default();
                self.apps[shown].request(json);
            }
            "resumed" | "lock" => self.apps.iter_mut().for_each(|app| app.request(json)),
            // Asked by the start menu, for all accounts. Behind the lock nothing has a name
            "lookup" => {
                let query = request["query"].as_str().unwrap_or_default();
                let several = self.apps.len() > 1;
                let open = self.apps.iter().filter(|app| !app.locks.app);
                let mut found: Vec<_> = open.flat_map(|app| app.lookup(query, several)).collect();
                found.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.at.cmp(&a.at)));
                found.truncate(MOST_FOUND);
                self.apps[shown].out.event("looked_up", json!({ "ask": request["ask"], "chats": found }));
            }
            "open_chat" | "peek" => {
                let at = named.unwrap_or(shown);
                // One with a window of its own only comes up there
                let chat = request["chat"].as_str().unwrap_or_default();
                if self.apps[at].pane_of(chat).is_none_or(|pane| pane == MAIN) {
                    self.show(at);
                }
                self.apps[at].request(json);
            }
            "call" | "join_call" if self.apps[self.calling()].call.is_some() && self.calling() != shown => {
                self.apps[shown].fail(tr("End the call of your other account first"));
            }
            "avatar" => {
                let id = request["id"].as_str().unwrap_or_default();
                let calling = self.calling();
                let at = if calling != shown && self.apps[calling].is_calling(id) { calling } else { shown };
                self.apps[at].request(json);
            }
            name => {
                let at = if FOR_THE_CALL.contains(&name) { self.calling() } else { shown };
                self.apps[named.unwrap_or(at)].request(json);
            }
        }
        self.share();
    }

    /// From the window of a single chat, whichever account it belongs to.
    fn request_in(&mut self, pane: u64, wanted: &str, json: &str) {
        // The last words of a window that is gone. Files take a while until they can be sent, and still are
        let Some(own) = self.apps.iter().position(|app| app.has_pane(pane)) else {
            if wanted == "send_files" {
                self.request(&without_pane(json));
            }
            return;
        };
        let calling = self.calling();
        match wanted {
            // What was asked for in a window is answered there
            "focus" if serde_json::from_str::<Value>(json).is_ok_and(|request| request["on"] == true) => {
                self.apps.iter_mut().for_each(|app| app.front = MAIN);
                self.apps[own].front = pane;
            }
            // The window with the list shows the accounts
            "show_account" | "add_account" | "remove_account" | "mute_account" => {
                let shown = self.shown();
                self.apps[shown].out.event("pane_raise", json!({ "pane": MAIN }));
                return self.request(&without_pane(json));
            }
            "lock" | "resumed" => return self.apps.iter_mut().for_each(|app| app.request(json)),
            // Whoever has forgotten the code logs out of everything, whichever window asks for it
            "unlink" => return self.request(&json!({ "do": "unlink" }).to_string()),
            "call" | "join_call" if calling != own && self.apps[calling].call.is_some() => {
                self.apps[own].in_pane(pane, |app| app.fail(tr("End the call of your other account first")));
                return;
            }
            _ => {}
        }
        let for_call = FOR_THE_CALL.contains(&wanted) && calling != own;
        if for_call {
            return self.apps[calling].request(json);
        }
        self.apps[own].in_pane(pane, |app| if wanted == "close_pane" { app.close_chat() } else { app.request(json) });
        if wanted == "unlock" && !self.apps[own].locks.app {
            for app in &mut self.apps {
                app.locks.app = false;
                app.changes.side = true;
            }
        }
        self.raise();
    }

    /// Shows the list of chats if something was opened there from another window.
    fn raise(&mut self) {
        let Some(at) = self.apps.iter().position(|app| app.to_front) else { return };
        self.apps[at].to_front = false;
        self.show(at);
        self.apps[at].out.event("pane_raise", json!({ "pane": MAIN }));
    }

    /// Whoever looks at the window knows that something came, whichever account it shows. The lock hides everything.
    fn settle_unseen(&mut self) {
        let looking = self.focused && !self.apps[self.shown()].locks.app;
        for app in &mut self.apps {
            app.settle_unseen(looking);
        }
    }

    /// Settings and the lock are the same for all accounts.
    fn share(&mut self) {
        for from in 0..self.apps.len() {
            for (key, value) in std::mem::take(&mut self.apps[from].changed_settings) {
                for (at, app) in self.apps.iter_mut().enumerate() {
                    if at != from {
                        app.apply_setting(&key, value.clone());
                    }
                }
            }
        }
        let locked = self.apps[self.shown()].locks.app;
        for app in self.apps.iter_mut().filter(|app| app.locks.app != locked) {
            app.locks.app = locked;
            app.changes.side = true;
        }
    }

    /// What depends on the number of accounts.
    fn label(&mut self) {
        let several = self.apps.len() > 1;
        for app in &mut self.apps {
            app.alone = !several;
            app.out.muted = self.roster.muted.contains(&app.out.account);
            let name = app.me_name.clone().or_else(|| app.phone()).unwrap_or_else(|| tr("New account").into());
            app.out.label = if several { name } else { String::new() };
            for view in &mut app.views {
                (view.out.muted, view.out.label) = (app.out.muted, app.out.label.clone());
            }
        }
    }

    fn show(&mut self, to: usize) {
        let from = self.shown();
        if from == to || to >= self.apps.len() {
            return;
        }
        let id = self.apps[to].out.account.clone();
        self.apps[from].leave_window();
        let left = self.apps[from].out.hide();
        let speech = self.apps[from].speech.pass_on();
        let app = &mut self.apps[to];
        app.speech.take_over(speech);
        app.out.show(left);
        app.out.event("account_shown", json!({ "account": id }));
        app.enter_window(self.focused);
        self.roster.shown = id;
        self.save();
    }

    fn add(&mut self) {
        // One that waits to be linked is enough
        if let Some(at) = self.apps.iter().position(|app| !app.linked && app.me.is_none()) {
            return self.show(at);
        }
        let id = self.roster.next.to_string();
        self.roster.next += 1;
        self.roster.order.push(id.clone());
        self.save();
        let settings = self.apps[self.shown()].settings.clone();
        let app = self.start(&id, settings, Kind::Added);
        self.apps.push(app);
        self.label();
        let at = self.apps.len() - 1;
        self.apps[at].begin();
        self.show(at);
    }

    fn mute(&mut self, at: usize, on: bool) {
        let id = self.apps[at].out.account.clone();
        self.roster.muted.retain(|muted| *muted != id);
        if on {
            self.apps[at].out.event("notify_close", json!({ "chat": "" }));
            self.roster.muted.push(id);
        }
        self.apps[at].changes.side = true;
        self.label();
        self.save();
    }

    /// Unlinks an account and deletes everything it had here. One always stays, that one is only unlinked.
    fn remove(&mut self, at: usize) {
        if self.apps.len() < 2 {
            return;
        }
        if at == self.shown() {
            self.show(if at == 0 { 1 } else { at - 1 });
        }
        let mut app = self.apps.remove(at);
        let id = app.out.account.clone();
        if app.call.is_some() {
            app.request(&json!({ "do": "hang_up" }).to_string());
        }
        app.close_panes();
        app.out.event("notify_close", json!({ "chat": "" }));
        app.out.set_calls(false);
        app.out.muted = true;
        self.roster.order.retain(|known| *known != id);
        self.roster.muted.retain(|known| *known != id);
        self.roster.leaving.push(id);
        self.save();
        self.label();
        if app.linked && !self.demo {
            app.send(engine::backend::Command::RemoveAccount);
            self.leaving.push((app, Instant::now() + FAREWELL));
        } else {
            self.finish(app);
        }
    }

    /// Starts the accounts anew whose archive has more in it than they know, for example after a backup was put back.
    fn renew(&mut self) {
        for at in 0..self.apps.len() {
            let Some(text) = self.apps[at].anew.take() else { continue };
            let id = self.apps[at].out.account.clone();
            self.apps[at].close_panes();
            self.apps[at].say_goodbye();
            // Two of them must never work on the same files
            if !self.apps[at].backend.wait_for_shutdown(Instant::now() + FAREWELL / 2) {
                self.apps[at].out.event("restart", json!({}));
                continue;
            }
            let fresh = self.start(&id, self.apps[at].settings.clone(), Kind::Usual);
            let mut old = std::mem::replace(&mut self.apps[at], fresh);
            let (shown, calls) = (old.out.shown(), old.out.calls());
            let left = old.out.hide();
            let app = &mut self.apps[at];
            app.locks = old.locks;
            app.speech.take_over(old.speech.pass_on());
            app.out.set_calls(calls);
            if shown {
                app.out.show(left);
                app.out.event("account_shown", json!({ "account": id, "text": text }));
            }
            app.begin();
            if shown {
                app.enter_window(self.focused);
            }
            self.label();
        }
    }

    fn let_go(&mut self) {
        for (app, _) in &mut self.leaving {
            app.collect_events();
        }
        let (gone, waiting) = std::mem::take(&mut self.leaving)
            .into_iter()
            .partition::<Vec<_>, _>(|(app, until)| app.removed || Instant::now() >= *until);
        self.leaving = waiting;
        for (app, _) in gone {
            self.finish(app);
        }
    }

    /// The files go beside the work for the other accounts. If the app ends meanwhile, the next start goes on with it.
    fn finish(&mut self, mut app: App) {
        app.out.flush();
        if self.demo {
            return;
        }
        app.end_speech();
        app.voice.stop();
        let App { mut backend, dirs, .. } = app;
        let done = std::thread::Builder::new().name("whatslight-erase".into()).spawn(move || {
            backend.shutdown();
            erase(&dirs);
        });
        self.erasing.extend(done.ok());
    }

    /// Whose call the window shows. An account that is not shown keeps its call until the end.
    fn calling(&self) -> usize {
        self.at(&self.caller).unwrap_or_else(|| self.shown())
    }

    fn settle_calls(&mut self) {
        let shown = self.shown();
        let busy = |at: &usize| self.apps[*at].call.is_some() && (*at == shown || !self.apps[*at].rings_quietly());
        let now = self.at(&self.caller);
        let next = now.filter(busy).or_else(|| (0..self.apps.len()).find(busy)).unwrap_or(shown);
        if now == Some(next) && self.apps[next].out.calls() {
            return;
        }
        for (at, app) in self.apps.iter_mut().enumerate() {
            app.out.set_calls(at == next);
            app.views.iter_mut().for_each(|view| view.out.set_calls(at == next));
        }
        self.apps[next].changes.side = true;
        self.caller = self.apps[next].out.account.clone();
        if next != shown {
            self.apps[shown].voice.stop();
            self.apps[shown].changes.side = true;
        }
    }

    fn view(&mut self) -> Value {
        let several = self.apps.len() > 1;
        let mut all = (0, 0);
        let mut unseen = false;
        let mut list = Vec::new();
        for app in &mut self.apps {
            let muted = app.out.muted;
            if !muted {
                all = (all.0 + app.unread.0, all.1 + app.unread.1);
                unseen |= !app.unseen.is_empty();
            }
            let picture = if several { app.own_picture() } else { None };
            list.push(json!({
                "id": app.out.account, "name": app.me_name, "phone": app.phone(), "muted": muted, "linked": app.linked,
                "shown": app.out.shown(), "chats": app.unread.0, "messages": app.unread.1,
                "picture": picture.as_ref().map(|(path, _)| path), "version": picture.as_ref().map(|(_, version)| version),
            }));
        }
        json!({ "shown": self.roster.shown, "chats": all.0, "messages": all.1, "unseen": unseen, "list": list })
    }

    fn refresh(&mut self) {
        self.label();
        self.settle_calls();
        for app in &mut self.apps {
            app.refresh();
        }
        let view = self.view();
        let shown = self.shown();
        self.apps[shown].out.set("accounts", &view);
        self.apps[shown].out.settle();
        for pane in self.apps.iter_mut().flat_map(|app| &mut app.views) {
            pane.out.set("accounts", &view);
        }
        for app in self.apps.iter_mut().chain(self.leaving.iter_mut().map(|(app, _)| app)) {
            // It says which windows there are before they hear anything
            app.out.flush();
            app.views.iter_mut().for_each(|view| view.out.flush());
        }
    }

    fn end(self) {
        let until = Instant::now() + Duration::from_secs(4);
        let mut apps: Vec<App> = self.apps.into_iter().chain(self.leaving.into_iter().map(|(app, _)| app)).collect();
        // All of them at once, so several accounts do not take several times as long
        for app in &mut apps {
            app.say_goodbye();
        }
        for app in &mut apps {
            app.backend.wait_for_shutdown(until);
        }
        for erasing in self.erasing {
            while !erasing.is_finished() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_accounts_survives_and_a_broken_one_is_made_anew() {
        let folder = tempfile::tempdir().unwrap();
        let (file, folders) = (folder.path().join("config/accounts.json"), folder.path().join("accounts"));
        let first = Roster::load(&file, &folders);
        assert_eq!((first.next, first.shown.as_str(), first.order.len()), (2, "1", 1));

        let roster = Roster {
            next: 5,
            shown: "4".into(),
            order: vec!["1".into(), "4".into()],
            muted: vec!["4".into()],
            leaving: vec!["3".into()],
        };
        roster.save(&file);
        assert_eq!(Roster::load(&file, &folders), roster);

        std::fs::create_dir_all(folders.join("7")).unwrap();
        std::fs::create_dir_all(folders.join("not an account")).unwrap();
        std::fs::write(&file, "{ broken").unwrap();
        let found = Roster::load(&file, &folders);
        assert_eq!((found.order, found.next), (vec!["1".to_owned(), "7".into()], 8));
        assert!(file.with_extension("json.broken").exists());
    }

    #[test]
    fn no_name_leads_out_of_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("accounts.json");
        std::fs::write(&file, r#"{"order":["../../home","2","2","0"],"shown":"../x","leaving":["/","1"]}"#).unwrap();
        let roster = Roster::load(&file, &folder.path().join("accounts"));
        assert_eq!((roster.order, roster.leaving), (vec!["2".to_owned()], vec!["1".to_owned()]));
        assert_eq!((roster.shown.as_str(), roster.next), ("2", 3));
    }

    #[test]
    fn a_removed_account_takes_only_its_own_files_along() {
        let folder = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(folder.path());
        let write = |path: std::path::PathBuf| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
            path
        };
        let second = dirs.account(&AccountId("2".into()));
        let own = [write(second.archive_db()), write(second.avatar_file("447700900101@s.whatsapp.net", false))];
        let first = dirs.as_account();
        let others = [
            write(first.archive_db()),
            write(first.session_db()),
            write(dirs.state.join("archive.db-wal")),
            write(first.media_cache_dir().join("photo.jpg")),
        ];
        let shared = [write(dirs.state.join("speech/model/part")), write(dirs.state.join("whatslight.log"))];
        erase_files(&second).unwrap();
        assert!(own.iter().all(|file| !file.exists()) && others.iter().chain(&shared).all(|file| file.exists()));
        // Twice, as after a start that goes on with it
        erase_files(&first).unwrap();
        erase_files(&first).unwrap();
        assert!(others.iter().all(|file| !file.exists()) && shared.iter().all(|file| file.exists()));
    }
}
