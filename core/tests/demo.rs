//! Runs the core the way the window does: through the C interface, with made-up chats. The lists are kept up to date
//! only from the steps the core sends, as in the window.

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use whatslight_core::{Core, whatslight_send, whatslight_start, whatslight_stop};
use serde_json::{Value, json};

extern "C" fn changed(context: *mut c_void, json: *const c_char, _: usize) {
    let sender = unsafe { &*context.cast::<Sender<String>>() };
    let _ = sender.send(unsafe { CStr::from_ptr(json) }.to_str().unwrap().to_owned());
}

extern "C" fn frame(_: *mut c_void, _: *const c_char, _: u32, _: u32, _: *const u8) {}

struct Window {
    core: *mut Core,
    received: Receiver<String>,
    values: HashMap<String, Value>,
    lists: HashMap<String, Vec<Value>>,
    events: Vec<(String, Value)>,
}

impl Window {
    fn open(options: Value) -> Self {
        let (sender, received) = channel::<String>();
        let context = Box::into_raw(Box::new(sender)).cast();
        let options = CString::new(options.to_string()).unwrap();
        let core = whatslight_start(options.as_ptr(), context, changed, frame);
        Self { core, received, values: HashMap::new(), lists: HashMap::new(), events: Vec::new() }
    }

    fn ask(&self, request: Value) {
        let request = CString::new(request.to_string()).unwrap();
        unsafe { whatslight_send(self.core, request.as_ptr()) };
    }

    fn apply(&mut self, change: &Value) {
        if let Some(name) = change["set"].as_str() {
            self.values.insert(name.into(), change["to"].clone());
        } else if let Some(name) = change["event"].as_str() {
            self.events.push((name.into(), change["with"].clone()));
        } else if let Some(name) = change["list"].as_str() {
            let list = self.lists.entry(name.into()).or_default();
            if let Some(rows) = change["reset"].as_array() {
                list.clone_from(rows);
            }
            for step in change["steps"].as_array().into_iter().flatten() {
                let number = |key: &str| step[key].as_u64().unwrap_or_default() as usize;
                if step["remove"].is_u64() {
                    list.drain(number("remove")..number("remove") + number("count"));
                } else if step["insert"].is_u64() {
                    let rows = step["rows"].as_array().unwrap().clone();
                    list.splice(number("insert")..number("insert"), rows);
                } else if step["move"].is_u64() {
                    let row = list.remove(number("move"));
                    list.insert(number("to"), row);
                } else {
                    list[number("change")] = step["row"].clone();
                }
            }
        }
    }

    fn wait(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed() < Duration::from_secs(15), "waited too long for: {what}");
            if let Ok(json) = self.received.recv_timeout(Duration::from_millis(100)) {
                for change in serde_json::from_str::<Vec<Value>>(&json).unwrap() {
                    self.apply(&change);
                }
            }
        }
    }

    fn rows(&self, list: &str) -> &[Value] {
        self.lists.get(list).map(Vec::as_slice).unwrap_or_default()
    }

    fn happened(&self, event: &str) -> Option<&Value> {
        self.events.iter().rev().find(|(name, _)| name == event).map(|(_, with)| with)
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { whatslight_stop(self.core) };
    }
}

const EMMA: &str = "447700900101@s.whatsapp.net";
const HIKE: &str = "120363000000000001@g.us";

fn demo() -> (Window, tempfile::TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Window::open(json!({ "demo": true, "folder": folder.path() }));
    window.wait("the chat list", |window| window.rows("chats").len() > 5);
    (window, folder)
}

#[test]
fn a_message_gets_its_ticks_and_an_answer() {
    let (mut window, _folder) = demo();
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "open_chat", "chat": EMMA }));
    window.wait("the messages", |window| window.rows("timeline").len() > 10);
    assert_eq!(window.rows("timeline")[0]["kind"], "encryption");
    assert!(window.rows("timeline").iter().any(|row| row["kind"] == "album" && row["extra"]["items"].as_array().unwrap().len() == 5));
    assert_eq!(window.values["chat"]["subtitle"], "online");

    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "On my *way*" }));
    let mine = |window: &Window| window.rows("timeline").iter().find(|row| row["text"] == "On my way").cloned();
    window.wait("the sent message", |window| mine(window).is_some());
    assert_eq!(mine(&window).unwrap()["spans"], json!([[6, 3, 1, ""]]));
    window.wait("two blue ticks", |window| mine(window).unwrap()["status"] == "read");
    window.wait("typing", |window| window.values["chat"]["subtitle"] == "typing…");
    window.wait("the answer", |window| {
        window.rows("timeline").last().is_some_and(|row| row["kind"] == "text" && row["out"].is_null())
    });
    assert!(window.happened("notify").is_none(), "nobody needs a notification for a chat they are reading");
    assert_eq!(window.rows("chats").iter().find(|row| row["id"] == EMMA).unwrap()["unread"], 0);
}

#[test]
fn lists_search_and_settings_follow_the_requests() {
    let (mut window, _folder) = demo();
    // Another chat gets a message while the window is in the background
    window.ask(json!({ "do": "open_chat", "chat": HIKE, "message": "120363000000000001-1" }));
    window.wait("the message to show", |window| window.happened("show").is_some());
    assert!(window.rows("timeline").iter().any(|row| row["kind"] == "unread"));
    assert_eq!(window.values["chat"]["pins"].as_array().unwrap().len(), 1);

    window.ask(json!({ "do": "search", "text": "lake" }));
    window.wait("found messages", |window| window.rows("chats").iter().any(|row| row["kind"] == "message"));
    window.ask(json!({ "do": "search", "text": "" }));
    window.wait("the list again", |window| window.rows("chats").iter().all(|row| row["kind"] == "chat"));

    window.ask(json!({ "do": "set", "key": "filter", "value": "groups" }));
    window.wait("only groups", |window| {
        !window.rows("chats").is_empty() && window.rows("chats").iter().all(|row| row["group"] == true)
    });
    window.ask(json!({ "do": "set", "key": "filter", "value": "all" }));
    window.ask(json!({ "do": "archive", "chat": EMMA, "on": true }));
    window.wait("the archived chat to leave", |window| {
        window.rows("chats").len() > 4 && window.rows("chats").iter().all(|row| row["id"] != EMMA)
    });

    window.ask(json!({ "do": "send_text", "chat": HIKE, "text": "Hello all" }));
    window.wait("a notification", |window| window.happened("notify").is_some());
    assert_eq!(window.happened("notify").unwrap()["title"], "Weekend hike 🥾");

    window.ask(json!({ "do": "info", "chat": HIKE }));
    window.wait("the members", |window| window.values["info"]["members"].as_array().is_some_and(|all| all.len() == 6));
    window.ask(json!({ "do": "call", "chat": EMMA, "video": false }));
    window.wait("the call", |window| window.values["call"]["active"] == true);
    window.ask(json!({ "do": "hang_up" }));
    window.wait("the end of the call", |window| window.values["call"].is_null());
}

#[test]
fn an_unlinked_app_shows_a_code() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Window::open(json!({ "demo": true, "unlinked": true, "folder": folder.path() }));
    window.wait("the QR code", |window| window.values.get("link").is_some_and(|link| link["qr"]["size"].is_u64()));
    let qr = &window.values["link"]["qr"];
    let size = qr["size"].as_u64().unwrap() as usize;
    assert_eq!(qr["bits"].as_str().unwrap().len(), size * size);
    window.ask(json!({ "do": "pair_phone", "phone": "+49 170 0000001" }));
    window.wait("the pairing code", |window| window.values["link"]["code"].is_string());
}
