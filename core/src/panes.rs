//! Chats in windows of their own. Every window has a [`View`]: its chat and everything around it. The fields of [`App`]
//! with the same names belong to the window that is worked with right now. That is the one with the list of chats, unless
//! something runs inside of [`App::in_pane`].
//!
//! A chat is only ever open in one window. So whatever happens to it finds its window with [`App::in_pane_of`].

use std::collections::HashSet;
use std::mem::swap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use engine::archive::Starred;
use engine::model::{ComposedPreview, Message, MessageReceipts};
use engine::more::Hunt;
use serde_json::{Value, json};

use crate::app::{App, Changes, Info, Invite};
use crate::output::Output;
use crate::timeline::Divider;

/// The window with the list of chats.
pub(crate) const MAIN: u64 = 0;

/// Numbers are never used again, a window may still say something while it closes.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// What belongs to one window, see the fields of [`App`].
pub(crate) struct View {
    pub pane: u64,
    pub out: Output,
    pub focused: bool,
    pub open_chat: Option<String>,
    pub divider: Option<Divider>,
    pub unfolded: HashSet<String>,
    pub wanted: Option<(String, bool)>,
    pub show_message: Option<String>,
    pub chat_search: String,
    pub chat_search_hits: Vec<Message>,
    pub chat_search_request: u64,
    pub chat_hunt: Hunt,
    pub starred_in: Option<String>,
    pub chat_starred: Vec<Starred>,
    pub receipts: Option<MessageReceipts>,
    pub votes_of: Option<String>,
    pub info: Option<Info>,
    pub invite: Option<Invite>,
    pub composing: bool,
    pub last_key: Option<Instant>,
    pub preview: Option<(String, Option<ComposedPreview>)>,
    pub peeking: bool,
}

impl View {
    fn new(out: Output) -> Self {
        Self {
            pane: out.pane,
            out,
            focused: false,
            open_chat: None,
            divider: None,
            unfolded: HashSet::new(),
            wanted: None,
            show_message: None,
            chat_search: String::new(),
            chat_search_hits: Vec::new(),
            chat_search_request: 0,
            chat_hunt: Hunt::default(),
            starred_in: None,
            chat_starred: Vec::new(),
            receipts: None,
            votes_of: None,
            info: None,
            invite: None,
            composing: false,
            last_key: None,
            preview: None,
            peeking: false,
        }
    }
}

impl App {
    fn swap(&mut self, at: usize) {
        let Some(view) = self.views.get_mut(at) else { return };
        swap(&mut self.pane, &mut view.pane);
        swap(&mut self.out, &mut view.out);
        swap(&mut self.focused, &mut view.focused);
        swap(&mut self.open_chat, &mut view.open_chat);
        swap(&mut self.divider, &mut view.divider);
        swap(&mut self.unfolded, &mut view.unfolded);
        swap(&mut self.wanted, &mut view.wanted);
        swap(&mut self.show_message, &mut view.show_message);
        swap(&mut self.chat_search, &mut view.chat_search);
        swap(&mut self.chat_search_hits, &mut view.chat_search_hits);
        swap(&mut self.chat_search_request, &mut view.chat_search_request);
        swap(&mut self.more.chat_hunt, &mut view.chat_hunt);
        swap(&mut self.starred_in, &mut view.starred_in);
        swap(&mut self.chat_starred, &mut view.chat_starred);
        swap(&mut self.receipts, &mut view.receipts);
        swap(&mut self.votes_of, &mut view.votes_of);
        swap(&mut self.info, &mut view.info);
        swap(&mut self.invite, &mut view.invite);
        swap(&mut self.composing, &mut view.composing);
        swap(&mut self.last_key, &mut view.last_key);
        swap(&mut self.preview, &mut view.preview);
        swap(&mut self.keep.peeking, &mut view.peeking);
    }

    /// Does something as if this window had asked for it. None if the window is gone.
    pub(crate) fn in_pane<T>(&mut self, pane: u64, run: impl FnOnce(&mut Self) -> T) -> Option<T> {
        if self.pane == pane {
            return Some(run(self));
        }
        // New windows only come behind the others, and old ones go in `sweep`
        let at = self.views.iter().position(|view| view.pane == pane)?;
        self.swap(at);
        let done = run(self);
        self.swap(at);
        Some(done)
    }

    pub(crate) fn in_every_pane(&mut self, mut run: impl FnMut(&mut Self)) {
        run(self);
        for at in 0..self.views.len() {
            self.swap(at);
            run(self);
            self.swap(at);
        }
    }

    /// The same for the window in which a chat is open, if there is one.
    pub(crate) fn in_pane_of<T>(&mut self, chat: &str, run: impl FnOnce(&mut Self) -> T) -> Option<T> {
        self.in_pane(self.pane_of(chat)?, run)
    }

    pub(crate) fn pane_where(&mut self, test: impl Fn(&Self) -> bool) -> Option<u64> {
        let mut found = None;
        self.in_every_pane(|app| {
            if found.is_none() && test(app) {
                found = Some(app.pane);
            }
        });
        found
    }

    pub(crate) fn has_pane(&self, pane: u64) -> bool {
        self.pane == pane || self.views.iter().any(|view| view.pane == pane)
    }

    /// The window in which a chat is open.
    pub(crate) fn pane_of(&self, chat: &str) -> Option<u64> {
        if self.open_chat.as_deref() == Some(chat) {
            return Some(self.pane);
        }
        self.views.iter().find(|view| view.open_chat.as_deref() == Some(chat)).map(|view| view.pane)
    }

    /// Whether somebody has a chat in front of them.
    pub(crate) fn sees(&self, chat: &str) -> bool {
        self.focused && self.open_chat.as_deref() == Some(chat)
            || self.views.iter().any(|view| view.focused && view.open_chat.as_deref() == Some(chat))
    }

    /// Whether a chat is open that is only looked at.
    pub(crate) fn peeks(&self, chat: &str) -> bool {
        self.keep.peeking && self.open_chat.as_deref() == Some(chat)
            || self.views.iter().any(|view| view.peeking && view.open_chat.as_deref() == Some(chat))
    }

    /// Whether any window of this account is in use.
    pub(crate) fn in_use(&self) -> bool {
        self.focused || self.views.iter().any(|view| view.focused)
    }

    /// Opens a chat in a window of its own, or shows the one it has.
    pub(crate) fn own_window(&mut self, chat: String) {
        if self.pane_of(&chat).is_some_and(|pane| pane != MAIN) {
            return self.open_chat(chat, None);
        }
        // Its window would stay when the locked chats are hidden again
        if self.chat(&chat).is_none_or(|known| known.locked) {
            return;
        }
        let mut out = Output::for_pane(&self.out, NEXT.fetch_add(1, Ordering::Relaxed));
        out.set_calls(self.out.calls());
        let pane = out.pane;
        self.views.push(View::new(out));
        // It takes along how the chat was open here
        let before = (self.open_chat.as_deref() == Some(chat.as_str())).then(|| (self.keep.peeking, self.divider.take()));
        if before.is_some() {
            self.close_chat();
        }
        let title = self.title_of(&chat);
        self.out.event("pane_opened", json!({ "pane": pane, "chat": chat, "title": title }));
        self.in_pane(pane, |app| {
            let (peeking, divider) = before.unwrap_or_default();
            app.open_chat_as(chat, None, peeking);
            app.divider = divider.or(app.divider.take());
        });
        self.changes = Changes { chats: true, contacts: true, side: true };
        self.timeline_changed = true;
    }

    /// A window without a chat has nothing to show, whatever took it away.
    pub(crate) fn sweep(&mut self) {
        // Otherwise the one with the list waits among them
        if self.pane != MAIN {
            return;
        }
        let (left, gone) = std::mem::take(&mut self.views).into_iter().partition(|view| view.open_chat.is_some());
        self.views = left;
        for mut view in gone {
            view.out.flush();
            self.out.event("pane_closed", json!({ "pane": view.pane }));
        }
    }

    /// Before the account ends or begins anew.
    pub(crate) fn close_panes(&mut self) {
        for at in 0..self.views.len() {
            self.swap(at);
            self.close_chat();
            self.swap(at);
        }
        self.sweep();
    }

    /// Something every window has to hear.
    pub(crate) fn tell_every_pane(&mut self, name: &str, with: &Value) {
        self.in_every_pane(|app| app.out.event(name, with));
    }
}

#[cfg(test)]
mod tests {
    use crate::app::tests::app;

    use super::*;

    fn chat(app: &App, at: usize) -> String {
        app.chats[at].id.clone()
    }

    #[test]
    fn a_chat_is_open_in_one_window_only() {
        let mut app = app();
        let (first, second) = (chat(&app, 0), chat(&app, 1));
        app.open_chat(first.clone(), None);
        app.own_window(first.clone());
        assert_eq!(app.open_chat, None);
        let pane = app.pane_of(&first).unwrap();
        assert!(pane != MAIN && app.pane == MAIN);

        // The main window shows another one, and only points at the first one
        app.open_chat(second.clone(), None);
        app.open_chat(first.clone(), None);
        assert_eq!((app.open_chat.as_deref(), app.views.len()), (Some(second.as_str()), 1));
        // The other way round the main window opens it
        app.in_pane(pane, |app| app.open_chat(second.clone(), None));
        assert!(app.to_front && app.pane_of(&second) == Some(MAIN) && app.pane_of(&first) == Some(pane));

        app.in_pane(pane, App::close_chat);
        app.sweep();
        assert!(app.views.is_empty() && app.pane_of(&first).is_none());
    }

    #[test]
    fn a_window_keeps_what_belongs_to_it() {
        let mut app = app();
        let (first, second) = (chat(&app, 0), chat(&app, 1));
        app.own_window(first.clone());
        app.own_window(second.clone());
        let panes: Vec<u64> = app.views.iter().map(|view| view.pane).collect();
        app.in_pane(panes[1], |app| {
            app.focused = true;
            app.chat_search = "lake".into();
            // From inside of one window into the others and back
            app.in_pane(MAIN, |app| assert!(app.chat_search.is_empty() && app.pane == MAIN));
            app.in_pane_of(&first, |app| app.keep.peeking = true);
            assert_eq!((app.chat_search.as_str(), app.keep.peeking), ("lake", false));
        });
        assert!(app.sees(&second) && !app.sees(&first) && app.peeks(&first) && !app.peeks(&second) && app.in_use());
        let mut seen = Vec::new();
        app.in_every_pane(|app| seen.push(app.pane));
        assert_eq!(seen, [MAIN, panes[0], panes[1]]);
    }

    #[test]
    fn a_chat_that_is_marked_as_unread_loses_its_window() {
        let mut app = app();
        let id = chat(&app, 0);
        app.own_window(id.clone());
        let pane = app.pane_of(&id).unwrap();
        app.in_pane(pane, |app| app.forget_unread(&id));
        // From the list of the other window
        app.request(&json!({ "do": "mark_unread", "chat": id }).to_string());
        app.sweep();
        assert!(app.views.is_empty() && app.chat(&id).unwrap().marked_unread);
    }

    #[test]
    fn a_locked_chat_gets_no_window() {
        let mut app = app();
        let id = chat(&app, 0);
        app.own_window(id.clone());
        app.request(&json!({ "do": "lock_chat", "chat": id, "on": true }).to_string());
        app.sweep();
        assert!(app.views.is_empty());
        app.own_window(id);
        assert!(app.views.is_empty());
    }
}
