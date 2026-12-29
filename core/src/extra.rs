//! Requests that only the core needs to know about: locks, settings of single chats, deleting with a way back, export.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use engine::app_lock;
use engine::backend::Command;
use engine::model::Content;
use engine::util;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::App;
use crate::language::{counted, say, tr};
use crate::panes::MAIN;
use crate::settings::KeptGif;

/// Time to change one's mind before a message is gone.
const WAY_BACK: Duration = Duration::from_secs(5);
/// Folder for the pictures behind the messages.
const WALLPAPERS: &str = "wallpapers";
const MOST_KEPT_GIFS: usize = 120;
const MOST_HIDDEN_CALLS: usize = 1000;
/// Time between two looks at how loud the microphone is.
const LEVEL: Duration = Duration::from_millis(120);

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum Extra {
    /// Files that did not reach WhatsApp go out again, or are given up
    FailedFiles { id: u64, again: bool },
    /// An entry of a setting that differs from chat to chat. Nothing follows the others again
    SetFor { key: String, chat: String, #[serde(default)] value: Value },

    /// Puts a picture behind the messages of all chats, or of one
    WallpaperPicture { path: PathBuf, #[serde(default)] chat: String },

    // Locks. An empty new code turns them off
    SetAppLock { #[serde(default)] old: String, #[serde(default)] code: String },
    Lock,
    Unlock { code: String },
    SetChatLock { #[serde(default)] old: String, #[serde(default)] code: String },
    ShowLocked { code: String },
    HideLocked,
    LockChat { chat: String, on: bool },

    // Messages
    /// The window was built anew and has nothing in its field yet
    RestoreDraft,
    UndoDelete,
    SaveMany { messages: Vec<String> },
    /// Asks the phone for what is missing before a message
    ReloadHistory { message: String },
    KeepGif { id: String, on: bool },

    /// The same request for several chats, with one notice for all of them and a request that takes it back
    Several { chats: Vec<String>, request: Value, #[serde(default)] text: String, #[serde(default)] back: Value },

    Export { chat: String, #[serde(default)] media: bool },
    CancelExport,
    /// All chats of the account in one file
    Backup { path: PathBuf, password: String },
    Restore { path: PathBuf, password: String },

    /// A video for the status, cut and converted by the window
    StatusFiles { files: Vec<ReadyFile>, #[serde(default)] caption: String },

    // Calls
    /// Ends the running call for the one that rings beside it, or turns that one away
    SecondCall { on: bool },
    /// Tells how loud the microphone of the call is, for as long as somebody looks
    WatchLevel { on: bool },
    /// Listens for a moment and plays it back
    TestMicrophone,
    TestSpeaker,
    StopTest,
    FindCalls { #[serde(default)] text: String, #[serde(default)] missed: bool },
    /// Takes calls off the calls page, or all of them
    ForgetCalls { #[serde(default)] messages: Vec<String> },
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReadyFile {
    path: PathBuf,
}

#[derive(Default)]
pub(crate) struct Locks {
    pub app: bool,
    /// The locked chats are shown until the window closes or somebody leaves them
    pub chats_open: bool,
    failures: u32,
    next_try: Option<Instant>,
}

/// Messages on their way out of this device.
pub(crate) struct Deleting {
    pub ids: Vec<String>,
    /// The chat of each of them
    chats: Vec<String>,
    until: Instant,
}

impl App {
    pub(crate) fn extra(&mut self, request: Extra) {
        match request {
            Extra::FailedFiles { id, again } => self.failed_files(id, again),
            Extra::SetFor { key, chat, value } => {
                let Ok(all) = serde_json::to_value(&self.settings) else { return };
                let Some(mut entries) = all[&key].as_object().cloned() else { return };
                if value.is_null() {
                    entries.remove(&chat);
                } else {
                    entries.insert(chat, value);
                }
                self.change_setting(&key, Value::Object(entries));
            }

            Extra::WallpaperPicture { path, chat } => self.wallpaper_picture(&path, chat),
            Extra::SetAppLock { old, code } => self.set_code("app_lock", &old, &code),
            Extra::SetChatLock { old, code } => self.set_code("chat_lock", &old, &code),
            Extra::Lock => {
                if !self.settings.app_lock.is_empty() {
                    self.locks.app = true;
                    self.hide_locked();
                    self.changes.side = true;
                }
            }
            Extra::Unlock { code } => {
                if self.right_code(&self.settings.app_lock.clone(), &code) {
                    self.locks.app = false;
                    self.changes.side = true;
                }
            }
            Extra::ShowLocked { code } => {
                if self.right_code(&self.settings.chat_lock.clone(), &code) {
                    self.locks.chats_open = true;
                    self.out.event("locked_open", Value::Null);
                    self.changes.chats = true;
                }
            }
            Extra::HideLocked => self.hide_locked(),
            Extra::LockChat { chat, on } => {
                // A window of its own would stay when the locked chats are hidden again
                if on && self.pane_of(&chat).is_some_and(|pane| pane != MAIN || !self.locks.chats_open) {
                    self.in_pane_of(&chat, Self::close_chat);
                }
                self.expect(&chat, |chat| chat.locked = on);
                self.send(Command::SetLocked(chat, on));
                self.toast(if on { tr("Chat locked") } else { tr("Chat unlocked") });
            }

            Extra::RestoreDraft => {
                if let Some(chat) = self.open_chat.clone()
                    && let Some(text) = self.drafts.get(&chat)
                {
                    self.out.event("restore", json!({ "chat": chat, "text": text }));
                }
            }
            Extra::UndoDelete => {
                self.deleting = None;
                self.timeline_changed = true;
            }
            Extra::SaveMany { messages } => {
                let files: Vec<(PathBuf, String)> = messages
                    .iter()
                    .filter_map(|id| {
                        let (_, path) = self.file_of(id)?;
                        path.exists().then(|| {
                            let name = self.file_name(id, &path);
                            (path, name)
                        })
                    })
                    .collect();
                if files.is_empty() {
                    return self.toast(tr("Download these files first"));
                }
                self.send(Command::SaveAttachments { files });
            }
            Extra::ReloadHistory { message } => {
                let Some(chat) = self.open_chat.clone() else { return };
                self.toast(tr("Asking your phone for older messages"));
                self.send(Command::ReloadHistory { chat, message });
            }
            Extra::KeepGif { id, on } => {
                let mut gifs = self.settings.gifs.clone();
                gifs.retain(|gif| gif.id != id);
                if on && let Some(found) = self.gifs.found.iter().find(|gif| gif.id == id) {
                    gifs.insert(0, KeptGif::of(found));
                }
                gifs.truncate(MOST_KEPT_GIFS);
                self.change_setting("gifs", serde_json::to_value(gifs).unwrap_or_default());
            }

            Extra::Several { chats, mut request, text, back } => {
                self.silent = true;
                for chat in &chats {
                    request["chat"] = json!(chat);
                    self.request(&request.to_string());
                }
                self.silent = false;
                if back.is_null() {
                    self.toast(text);
                } else {
                    self.toast_back(&text, json!({ "do": "several", "chats": chats, "request": back, "text": "" }));
                }
            }

            Extra::StatusFiles { files, caption } => {
                for file in files {
                    self.ask(engine::more::Ask::StatusVideo { attempt: 0, path: file.path, caption: caption.clone() });
                }
            }
            Extra::SecondCall { on } => {
                // It was announced already when it began to ring
                self.more.second_known = on && self.more.second.is_some();
                self.ask(engine::more::Ask::AnswerSecond { on });
            }
            Extra::WatchLevel { on } => {
                self.more.level_told = on.then(Instant::now);
            }
            Extra::TestMicrophone => self.test_sound(true),
            Extra::TestSpeaker => self.test_sound(false),
            Extra::StopTest => self.stop_test(),
            Extra::FindCalls { text, missed } => {
                self.more.calls_with = (text.trim().to_lowercase(), missed);
                self.changes.chats = true;
            }
            Extra::ForgetCalls { messages } if messages.is_empty() => {
                let mut cleared = self.settings.calls_cleared.clone();
                cleared.insert(self.out.account.clone(), engine::util::now());
                self.change_setting("calls_cleared", json!(cleared));
                self.toast(tr("Call history cleared"));
            }
            Extra::ForgetCalls { messages } => {
                let mut hidden = self.settings.calls_hidden.clone();
                hidden.extend(messages);
                // Older ones are not listed any more
                hidden.drain(..hidden.len().saturating_sub(MOST_HIDDEN_CALLS));
                self.change_setting("calls_hidden", json!(hidden));
            }
            Extra::Export { chat, media } => {
                let request = self.next_request();
                self.exporting = Some((request, json!({ "id": chat, "files": 0, "messages": 0 })));
                self.changes.side = true;
                self.send(Command::ExportChat { request, chat, include_media: media });
            }
            Extra::CancelExport => {
                self.exporting = None;
                self.changes.side = true;
                self.send(Command::CancelChatExport);
            }
            Extra::Backup { .. } | Extra::Restore { .. } if self.more.backup.is_some() => {}
            Extra::Backup { path, password } => {
                self.more.backup = Some("saving");
                self.changes.side = true;
                self.ask(engine::more::Ask::Backup { path, password: engine::more::Secret::new(password) });
            }
            // The account starts anew afterwards
            Extra::Restore { .. } if self.call.is_some() => self.not_restored(tr("End the call first")),
            Extra::Restore { path, password } => {
                self.more.backup = Some("restoring");
                self.changes.side = true;
                self.ask(engine::more::Ask::Restore { path, password: engine::more::Secret::new(password) });
            }
        }
    }

    pub(crate) fn backed_up(&mut self, result: Result<PathBuf, String>) {
        self.more.backup = None;
        self.changes.side = true;
        match result {
            Ok(path) => {
                let mut all = self.settings.backed_up.clone();
                all.insert(self.out.account.clone(), engine::util::now());
                self.change_setting("backed_up", json!(all));
                self.out.event("backed_up", json!({ "path": path }));
            }
            Err(error) => self.fail(say!("The backup was not saved: {error}", error)),
        }
    }

    pub(crate) fn restored(&mut self, result: Result<engine::archive::Added, String>) {
        self.more.backup = None;
        self.changes.side = true;
        match result {
            Err(error) => self.not_restored(&error),
            Ok(added) if added.messages == 0 && added.chats == 0 => {
                self.out.event("restored", json!({}));
                self.toast(tr("Everything in this backup is here already"));
            }
            Ok(added) => {
                self.out.event("restored", json!({}));
                self.anew = Some(counted(added.messages as u64, "1 message added", "{n} messages added"));
            }
        }
    }

    fn not_restored(&mut self, error: &str) {
        self.out.event("not_restored", json!({ "text": error }));
    }

    /// Works with a copy, so the picture itself may move or go.
    fn wallpaper_picture(&mut self, path: &Path, chat: String) {
        // A name of its own for each, so the window does not keep showing the one before
        let name = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().to_string();
        let folder = self.shared.join(WALLPAPERS).join(name);
        let copied = std::fs::create_dir_all(&folder)
            .map_err(|error| error.to_string())
            .and_then(|()| engine::wallpaper::import(path, &folder));
        let picture = match copied {
            Ok(picture) => picture.to_string_lossy().into_owned(),
            Err(error) => {
                let _ = std::fs::remove_dir_all(&folder);
                return self.fail(say!("The picture cannot be used: {error}", error));
            }
        };
        if chat.is_empty() {
            self.change_setting("wallpaper", json!(picture));
        } else {
            let mut looks = self.settings.looks.clone();
            looks.entry(chat).or_default().wallpaper = picture;
            self.change_setting("looks", json!(looks));
        }
    }

    /// Deletes the copies no chat shows any more.
    pub(crate) fn forget_wallpapers(&self) {
        let used: Vec<&Path> = std::iter::once(&self.settings.wallpaper)
            .chain(self.settings.looks.values().map(|look| &look.wallpaper))
            .filter_map(|picture| Path::new(picture).parent())
            .collect();
        for folder in std::fs::read_dir(self.shared.join(WALLPAPERS)).into_iter().flatten().flatten() {
            if !used.contains(&folder.path().as_path()) {
                let _ = std::fs::remove_dir_all(folder.path());
            }
        }
    }

    fn set_code(&mut self, key: &str, old: &str, code: &str) {
        let stored = if key == "app_lock" { self.settings.app_lock.clone() } else { self.settings.chat_lock.clone() };
        if !stored.is_empty() && !self.right_code(&stored, old) {
            return;
        }
        if !code.is_empty() && code.chars().count() < app_lock::MIN_PASSWORD_CHARS {
            return self.wrong_code(&say!("Use at least {number} characters", number = app_lock::MIN_PASSWORD_CHARS));
        }
        let verifier = if code.is_empty() { String::new() } else { app_lock::verifier(code) };
        self.change_setting(key, json!(verifier));
        self.out.event("code_set", json!({ "key": key, "on": !code.is_empty() }));
    }

    fn wrong_code(&mut self, text: &str) {
        self.out.event("code_wrong", json!({ "text": text }));
    }

    /// Slow on purpose, and slower after every wrong one.
    fn right_code(&mut self, stored: &str, code: &str) -> bool {
        if let Some(wait) = self.locks.next_try.and_then(|at| at.checked_duration_since(Instant::now())) {
            self.wrong_code(&counted(wait.as_secs() + 1, "Try again in 1 second", "Try again in {n} seconds"));
            return false;
        }
        if !stored.is_empty() && app_lock::verifies(stored, code) {
            self.locks.failures = 0;
            return true;
        }
        self.locks.failures += 1;
        self.locks.next_try = Some(Instant::now() + app_lock::wait_after(self.locks.failures));
        self.wrong_code(tr("That is not the right code"));
        false
    }

    pub(crate) fn hide_locked(&mut self) {
        self.locks.chats_open = false;
        if self.open_chat.clone().and_then(|id| self.chat(&id).map(|chat| chat.locked)).unwrap_or_default() {
            self.close_chat();
        }
        self.changes.chats = true;
    }

    /// Whether a chat may be shown. A locked one only after its code was typed.
    pub(crate) fn may_show(&self, locked: bool) -> bool {
        !locked || self.locks.chats_open
    }

    /// Hides messages at once and deletes them a little later.
    pub(crate) fn delete_here(&mut self, ids: Vec<String>) {
        self.finish_deleting();
        let (ids, chats): (Vec<_>, Vec<_>) = ids.into_iter().filter_map(|id| self.chat_of(&id).map(|chat| (id, chat))).unzip();
        if ids.is_empty() {
            return;
        }
        let text = counted(ids.len() as u64, "Message deleted for me", "{n} messages deleted for me");
        self.deleting = Some(Deleting { ids, chats, until: Instant::now() + WAY_BACK });
        self.timeline_changed = true;
        self.toast_back(&text, json!({ "do": "undo_delete" }));
    }

    pub(crate) fn finish_deleting(&mut self) {
        if let Some(deleting) = self.deleting.take() {
            for (id, chat) in deleting.ids.into_iter().zip(deleting.chats) {
                self.media.library.messages.retain(|message| message.id != id);
                self.send(Command::DeleteLocal { chat, id });
            }
            if !self.media.library.messages.is_empty() {
                self.tell_library();
            }
        }
    }

    /// The codes protect the messages of an account, so they go with it.
    pub(crate) fn forget_codes(&mut self) {
        // They still protect the other accounts
        if !self.alone {
            self.locks.chats_open = false;
            return;
        }
        self.change_setting("app_lock", json!(""));
        self.change_setting("chat_lock", json!(""));
        self.locks = Locks::default();
    }

    pub(crate) fn tick_extra(&mut self) {
        if self.settings.quiet_until > 0 && !self.quiet_now() {
            self.change_setting("quiet_until", json!(0));
        }
        if self.deleting.as_ref().is_some_and(|deleting| Instant::now() >= deleting.until) {
            self.finish_deleting();
        }
        if self.call.is_none() {
            self.more.level_told = None;
        } else if self.more.level_told.is_some_and(|told| told.elapsed() >= LEVEL) {
            self.more.level_told = Some(Instant::now());
            let level = if self.demo.is_some() { 0.6 } else { engine::call_audio::echo::loudness() };
            self.out.event("call_level", json!({ "level": level }));
        }
    }

    pub(crate) fn pause_extra(&self) -> Option<Duration> {
        let deleting =
            self.deleting.as_ref().map(|deleting| deleting.until.saturating_duration_since(Instant::now()));
        let level = self.more.level_told.map(|told| LEVEL.saturating_sub(told.elapsed()));
        let quiet = u64::try_from(self.settings.quiet_until - util::now()).ok().map(Duration::from_secs);
        deleting.into_iter().chain(level).chain(quiet).min()
    }

    /// A short note with a way back.
    pub(crate) fn toast_back(&mut self, text: &str, undo: Value) {
        if !self.silent {
            self.out.event("toast", json!({ "text": text, "error": false, "undo": undo }));
        }
    }

    pub(crate) fn exported(&mut self, request: u64, result: Result<Option<PathBuf>, String>) {
        if self.exporting.as_ref().is_none_or(|(known, _)| *known != request) {
            return;
        }
        self.exporting = None;
        self.changes.side = true;
        match result {
            Ok(Some(path)) => self.out.event("exported", json!({ "path": path })),
            Ok(None) => {}
            Err(error) => self.fail(error),
        }
    }

    /// The name a file is saved under: documents bring their own.
    pub(crate) fn file_name(&self, message: &str, path: &Path) -> String {
        match self.find(message).map(|found| &found.content) {
            Some(Content::Document { file_name, .. }) => engine::safety::plain_file_name(file_name),
            _ => path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        }
    }
}
