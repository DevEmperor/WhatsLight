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
    // Names are found without their capital letters and accents
    for (typed, title) in [("emma", "Emma Clarke"), ("cafe", "Harbour Café")] {
        window.ask(json!({ "do": "search", "text": typed }));
        window.wait(title, |window| window.rows("chats").iter().any(|row| row["kind"] == "chat" && row["title"] == title));
    }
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
fn a_reaction_notifies_unless_it_is_not_wanted() {
    let (mut window, _folder) = demo();
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Done 🎉" }));
    window.wait("a notification", |window| window.happened("notify").is_some());
    let told = window.happened("notify").unwrap();
    assert_eq!(told["title"], "Emma Clarke");
    assert_eq!(told["body"], "Reacted ❤️ to: “Done 🎉”");

    window.events.clear();
    window.ask(json!({ "do": "set", "key": "notify_reactions", "value": false }));
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Again 🎉" }));
    window.ask(json!({ "do": "send_text", "chat": HIKE, "text": "Hello all" }));
    window.wait("the answer in the group", |window| window.happened("notify").is_some());
    assert!(window.events.iter().all(|(name, told)| name != "notify" || told["chat"] == HIKE));
}

/// WhatsApp still passes on when others read. Its own apps do not show that while read receipts are off.
#[test]
fn without_read_receipts_nobody_sees_who_read() {
    let (mut window, _folder) = demo();
    window.ask(json!({ "do": "open_chat", "chat": EMMA }));
    let mine = |window: &Window, kind: &str| {
        window.rows("timeline").iter().filter(|row| row["out"] == true && row["status"] == "read" && row["kind"] == kind).count()
    };
    let read = |window: &Window| mine(window, "text");
    window.wait("blue ticks", |window| read(window) > 0);
    let before = read(&window);
    window.ask(json!({ "do": "load_privacy" }));
    window.wait("the settings", |window| {
        let rows = window.values.get("privacy").and_then(|privacy| privacy["rows"].as_array());
        rows.is_some_and(|rows| rows.iter().any(|row| row["kind"] == "readreceipts" && row["chosen"] == "Everyone"))
    });
    window.ask(json!({ "do": "privacy", "kind": "readreceipts", "choice": "Nobody" }));
    window.wait("gray ticks", |window| read(window) == 0);
    assert_eq!(mine(&window, "voice"), 1, "WhatsApp always tells that a voice message was heard");
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Are you there?" }));
    let sent = |window: &Window| window.rows("timeline").iter().find(|row| row["text"] == "Are you there?").cloned();
    window.wait("the answer", |window| {
        sent(window).is_some() && window.rows("timeline").last().is_some_and(|row| row["kind"] == "text" && row["out"].is_null())
    });
    assert_eq!(sent(&window).unwrap()["status"], "delivered");

    window.ask(json!({ "do": "privacy", "kind": "readreceipts", "choice": "Everyone" }));
    window.wait("all of them again", |window| read(window) == before + 1);
}

#[test]
fn contacts_can_be_left_out_of_a_privacy_setting() {
    let (mut window, _folder) = demo();
    let row = |window: &Window, kind: &str| {
        window.values.get("privacy")?["rows"].as_array()?.iter().find(|row| row["kind"] == kind).cloned()
    };
    window.ask(json!({ "do": "load_privacy" }));
    window.wait("the settings", |window| row(window, "profile").is_some_and(|row| row["chosen"] == "Contacts"));
    assert_eq!(row(&window, "profile").unwrap()["exceptions"], true);
    assert_eq!(row(&window, "calladd").unwrap()["exceptions"], false);
    window.ask(json!({ "do": "load_except", "kind": "profile" }));
    window.wait("nobody in the list", |window| window.happened("privacy_except").is_some());
    assert_eq!(window.happened("privacy_except").unwrap()["people"], json!([]));
    window.ask(json!({ "do": "save_except", "kind": "profile", "people": [EMMA] }));
    window.wait("the new value", |window| row(window, "profile").is_some_and(|row| row["chosen"] == "Except"));
    assert_eq!(window.happened("privacy_except").unwrap()["people"], json!([EMMA]));
}

#[test]
fn notifications_keep_to_the_tone_the_quiet_time_and_the_lock() {
    let (mut window, _folder) = demo();
    let set = |window: &Window, key: &str, value: Value| window.ask(json!({ "do": "set", "key": key, "value": value }));
    set(&window, "group_tone", json!("tone-bell"));
    window.ask(json!({ "do": "send_text", "chat": HIKE, "text": "Hello all" }));
    window.wait("the tone of groups", |window| window.happened("notify").is_some_and(|told| told["tone"] == "tone-bell"));
    window.ask(json!({ "do": "set_for", "key": "tones", "chat": HIKE, "value": "none" }));
    window.events.clear();
    window.ask(json!({ "do": "send_text", "chat": HIKE, "text": "Hello again" }));
    window.wait("the silent chat", |window| window.happened("notify").is_some_and(|told| told["tone"] == "none"));

    // Until a second from now
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    set(&window, "quiet_until", json!(now + 2));
    window.wait("quiet", |window| window.values["more"]["quiet"] == true);
    window.wait("loud again by itself", |window| {
        window.values["more"]["quiet"] == false && window.values["settings"]["quiet_until"] == 0
    });

    window.ask(json!({ "do": "set_app_lock", "code": "secret1" }));
    window.wait("a code", |window| window.happened("code_set").is_some());
    window.ask(json!({ "do": "lock" }));
    window.wait("the lock", |window| window.values["more"]["locked"] == true);
    window.events.clear();
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Are you there?" }));
    window.wait("a notification", |window| window.happened("notify").is_some());
    let told = window.happened("notify").unwrap();
    assert_eq!((&told["title"], &told["reply"]), (&json!("WhatsLight"), &json!(false)));
    window.ask(json!({ "do": "unlock", "code": "wrong12" }));
    window.wait("the wrong code", |window| window.happened("code_wrong").is_some());
    assert_eq!(window.values["more"]["locked"], true);
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

fn unread(window: &Window, chat: &str) -> u64 {
    let row = window.rows("chats").iter().find(|row| row["id"] == chat);
    row.and_then(|row| row["unread"].as_u64()).unwrap_or_default()
}

#[test]
fn a_reminder_waits_for_its_time_and_for_the_end_of_the_quiet() {
    let (mut window, _folder) = demo();
    let of_it = |window: &Window| window.values["keep"].clone();
    window.wait("the one that is there", |window| of_it(window)["reminders"] == 1);
    let before = 1;
    window.ask(json!({ "do": "set", "key": "quiet_until", "value": now() + 4 }));
    window.wait("quiet", |window| window.values["more"]["quiet"] == true);
    window.ask(json!({ "do": "remind", "chat": HIKE, "message": "120363000000000001-1", "at": now() + 1 }));
    window.wait("one more", |window| of_it(window)["reminders"] == before + 1);
    let reminded = |window: &Window| {
        let told = |(name, with): &&(String, Value)| name == "notify" && with["about"].is_string();
        window.events.iter().find(told).map(|(_, with)| with.clone())
    };
    window.wait("the end of the quiet", |window| {
        assert!(window.values["more"]["quiet"] == false || reminded(window).is_none(), "nobody wanted to be disturbed");
        window.values["more"]["quiet"] == false && reminded(window).is_some()
    });
    let told = reminded(&window).unwrap();
    assert_eq!((&told["title"], &told["stays"]), (&json!("Reminder: Weekend hike 🥾"), &json!(true)));
    assert_eq!(told["buttons"].as_array().unwrap().len(), 2);
    window.ask(json!({ "do": "remind", "chat": HIKE, "message": "120363000000000001-1" }));
    window.wait("it is done", |window| of_it(window)["reminders"] == before && of_it(window)["due"] == 0);
}

#[test]
fn a_reminder_of_a_whole_chat_is_done_when_it_is_opened() {
    let (mut window, _folder) = demo();
    window.wait("the one that is there", |window| window.values["keep"]["reminders"] == 1);
    let come_back = |window: &Window| {
        let row = window.rows("chats").iter().find(|row| row["id"] == HIKE);
        row.map(|row| row["come_back"].clone()).unwrap_or_default()
    };
    window.ask(json!({ "do": "remind", "chat": HIKE, "at": now() + 1 }));
    window.wait("the clock in the list", |window| come_back(window)["due"] == false);
    window.wait("its time", |window| come_back(window)["due"] == true);
    window.wait("the notification", |window| window.events.iter().any(|(name, _)| name == "notify"));
    let (_, told) = window.events.iter().find(|(name, _)| name == "notify").unwrap().clone();
    assert_eq!((&told["title"], &told["message"]), (&json!("Reminder: Weekend hike 🥾"), &json!("")));
    window.ask(json!({ "do": "open_chat", "chat": HIKE }));
    window.wait("nothing to come back to", |window| come_back(window).is_null() && window.values["keep"]["reminders"] == 1);
    let closed = |(name, with): &(String, Value)| name == "notify_close" && with["chat"] == told["about"];
    assert!(window.events.iter().any(closed));
}

#[test]
fn an_open_chat_closes_before_it_is_marked_as_unread() {
    let (mut window, _folder) = demo();
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "open_chat", "chat": HIKE }));
    window.wait("read", |window| window.values["chat"]["id"] == HIKE && unread(window, HIKE) == 0);
    window.ask(json!({ "do": "mark_unread", "chat": HIKE }));
    let marked = |window: &Window| window.rows("chats").iter().any(|row| row["id"] == HIKE && row["marked"] == true);
    window.wait("closed and marked", |window| window.values["chat"].is_null() && marked(window));
    std::thread::sleep(Duration::from_millis(400));
    window.ask(json!({ "do": "set", "key": "theme", "value": "dark" }));
    window.wait("everything before it", |window| window.values["settings"]["theme"] == "dark");
    assert!(marked(&window));
}

#[test]
fn the_votes_of_a_poll_stay_up_to_date() {
    let (mut window, _folder) = demo();
    let poll = "120363000000000001-6";
    window.ask(json!({ "do": "open_chat", "chat": HIKE }));
    window.wait("the poll", |window| window.rows("timeline").iter().any(|row| row["id"] == poll && row["kind"] == "poll"));
    window.ask(json!({ "do": "votes", "message": poll }));
    window.wait("its votes", |window| window.values["votes"]["message"] == poll);
    let votes = &window.values["votes"];
    assert_eq!((&votes["voters"], &votes["members"]), (&json!(6), &json!(6)));
    let people = votes["options"][1]["people"].as_array().unwrap();
    assert_eq!(people.len(), 3);
    assert_eq!(people[0]["name"], "You");
    // Another answer while they are shown
    window.ask(json!({ "do": "vote", "message": poll, "choices": [0] }));
    window.wait("our vote moves", |window| {
        let options = &window.values["votes"]["options"];
        options[0]["votes"] == 3 && options[0]["people"][0]["name"] == "You" && options[1]["people"].as_array().unwrap().len() == 2
    });
    window.ask(json!({ "do": "votes", "message": "" }));
    window.wait("nothing any more", |window| window.values["votes"].is_null());
}

#[test]
fn a_chat_that_is_only_looked_at_stays_unread() {
    let (mut window, _folder) = demo();
    let before = unread(&window, HIKE);
    assert!(before > 0);
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "peek", "chat": HIKE }));
    window.wait("the messages", |window| window.rows("timeline").len() > 5 && window.values["chat"]["peeking"] == true);
    std::thread::sleep(Duration::from_millis(500));
    window.ask(json!({ "do": "set", "key": "theme", "value": "dark" }));
    window.wait("everything before it", |window| window.values["settings"]["theme"] == "dark");
    assert_eq!(unread(&window, HIKE), before);
    window.ask(json!({ "do": "stop_peeking" }));
    window.wait("read for real", |window| unread(window, HIKE) == 0 && window.values["chat"]["peeking"] == false);
}

#[test]
fn nobody_gets_what_was_taken_back() {
    let (mut window, _folder) = demo();
    window.ask(json!({ "do": "set", "key": "undo_send", "value": 2 }));
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "open_chat", "chat": EMMA }));
    window.wait("the messages", |window| window.rows("timeline").len() > 10);
    let row = |window: &Window, text: &str| window.rows("timeline").iter().find(|row| row["text"] == text).cloned();
    let waits = |window: &Window, text: &str| row(window, text).is_some_and(|row| row["id"].as_str().unwrap().starts_with("held"));
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Oh no" }));
    window.wait("the waiting message", |window| waits(window, "Oh no"));
    window.ask(json!({ "do": "unsend" }));
    window.wait("it is gone", |window| row(window, "Oh no").is_none());
    window.ask(json!({ "do": "send_text", "chat": EMMA, "text": "Better so" }));
    window.wait("the next one", |window| waits(window, "Better so"));
    window.wait("it goes by itself", |window| row(window, "Better so").is_some_and(|row| row["status"] == "read"));
    assert!(row(&window, "Oh no").is_none());
}

#[test]
fn a_picture_behind_the_messages_is_a_copy_and_goes_when_nobody_needs_it() {
    let (mut window, folder) = demo();
    let picture = folder.path().join("lake.png");
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/pictures/preview.png"), &picture).unwrap();
    let shown = |window: &Window| window.values["settings"]["looks"][EMMA]["wallpaper"].as_str().map(str::to_owned);
    window.ask(json!({ "do": "wallpaper_picture", "path": picture, "chat": EMMA }));
    window.wait("the picture", |window| shown(window).is_some());
    let copy = std::path::PathBuf::from(shown(&window).unwrap());
    assert!(copy.exists() && copy != picture);
    assert_eq!(window.values["settings"]["wallpaper"], "default");

    window.ask(json!({ "do": "set_for", "key": "looks", "chat": EMMA, "value": null }));
    window.wait("no look of its own", |window| shown(window).is_none());
    window.wait("the copy to go", |_| !copy.exists());

    std::fs::write(&picture, "no picture").unwrap();
    window.ask(json!({ "do": "wallpaper_picture", "path": picture }));
    window.wait("the reason", |window| window.events.iter().any(|(_, with)| with["text"].as_str().is_some_and(|text| text.contains("cannot be used"))));
}

const PRIYA: &str = "447700900120@s.whatsapp.net";

fn accounts(window: &Window) -> &[Value] {
    window.values["accounts"]["list"].as_array().unwrap()
}

/// Links a second account, which is shown afterwards.
fn with_two_accounts() -> (Window, tempfile::TempDir) {
    let (mut window, folder) = demo();
    window.ask(json!({ "do": "add_account" }));
    window.wait("the code of the new account", |window| window.values["link"]["qr"]["size"].is_u64());
    assert_eq!((accounts(&window).len(), window.rows("chats").len()), (2, 0));
    window.ask(json!({ "do": "pair_phone", "phone": "+49 170 0000002" }));
    window.wait("the chats of the new account", |window| window.rows("chats").len() == 3);
    (window, folder)
}

#[test]
fn two_accounts_stay_apart() {
    let (mut window, _folder) = with_two_accounts();
    assert!(window.happened("account_shown").is_some_and(|with| with["account"] == "2"));
    assert_eq!(window.values["me"]["name"], "Robin at work");
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "open_chat", "chat": PRIYA }));
    window.wait("the messages of the new account", |window| window.rows("timeline").len() > 1);
    window.ask(json!({ "do": "send_text", "chat": PRIYA, "text": "On my way" }));
    window.ask(json!({ "do": "set", "key": "theme", "value": "dark" }));
    window.ask(json!({ "do": "compose", "chat": PRIYA, "text": "Half of a sen" }));

    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.wait("the first account", |window| window.values["me"]["name"] == "Robin Hale");
    assert!(window.rows("chats").len() > 5 && window.rows("timeline").is_empty());
    assert!(window.values["chat"].is_null());
    assert_eq!(window.values["settings"]["theme"], "dark", "settings belong to all accounts");
    let before = accounts(&window)[1]["messages"].as_u64().unwrap();
    window.wait("a notification of the account in the background", |window| {
        window.happened("notify").is_some_and(|with| with["account"] == "2" && with["label"] == "Robin at work")
    });
    window.wait("its number", |window| accounts(window)[1]["messages"].as_u64().unwrap() > before);
    let sum: u64 = accounts(&window).iter().map(|account| account["messages"].as_u64().unwrap()).sum();
    assert_eq!(window.values["accounts"]["messages"], sum);
    assert!(window.rows("chats").iter().all(|row| row["id"] != PRIYA));

    // The answer in the notification and a click on it
    window.ask(json!({ "do": "mark_read", "chat": PRIYA, "account": "2" }));
    window.wait("nothing unread", |window| accounts(window)[1]["messages"].as_u64().unwrap() == before);
    window.ask(json!({ "do": "open_chat", "chat": PRIYA, "account": "2" }));
    window.wait("the chat of the other account", |window| window.values["chat"]["id"] == PRIYA);
    window.ask(json!({ "do": "restore_draft" }));
    window.wait("the draft", |window| window.happened("restore").is_some_and(|with| with["text"] == "Half of a sen"));
}

#[test]
fn the_tray_only_tells_what_came_while_nobody_looked() {
    let (mut window, _folder) = with_two_accounts();
    let unseen = |window: &Window| window.values["accounts"]["unseen"] == true;
    let number = |window: &Window| window.values["accounts"]["messages"].as_u64().unwrap();
    let before = number(&window);
    assert!(before > 0 && !unseen(&window), "unread chats alone are nothing new");

    // Somebody looks while the answer comes
    window.ask(json!({ "do": "focus", "on": true }));
    window.ask(json!({ "do": "send_text", "chat": PRIYA, "text": "Hello" }));
    window.wait("the answer", |window| number(window) > before);
    assert!(!unseen(&window));

    // It comes to the account that is not shown while nobody looks
    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.ask(json!({ "do": "focus", "on": false }));
    window.ask(json!({ "do": "send_text", "chat": PRIYA, "text": "Still there?", "account": "2" }));
    window.wait("something new", unseen);
    let before = number(&window);
    window.ask(json!({ "do": "focus", "on": true }));
    window.wait("a look at it", |window| !unseen(window));
    assert!(before > 0 && number(&window) == before, "a look at the window reads nothing");

    // Read on the phone
    window.ask(json!({ "do": "focus", "on": false }));
    window.ask(json!({ "do": "send_text", "chat": PRIYA, "text": "Fine", "account": "2" }));
    window.wait("something new again", unseen);
    window.ask(json!({ "do": "mark_read", "chat": PRIYA, "account": "2" }));
    window.wait("nothing left to see", |window| !unseen(window));
}

#[test]
fn a_backup_is_made_and_put_back() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("Chats.whatslight");
    let mut window = Window::open(json!({ "demo": true, "folder": folder.path() }));
    window.ask(json!({ "do": "backup", "path": file, "password": "lighthouse" }));
    window.wait("it is written", |window| window.happened("backed_up").is_some_and(|with| with["path"] == json!(file)));
    window.wait("the time of the last one", |window| window.values["more"]["backedUp"].is_string());
    window.ask(json!({ "do": "restore", "path": file, "password": "Lighthouse" }));
    window.wait("the wrong password", |window| {
        window.happened("not_restored").is_some_and(|with| with["text"].as_str().unwrap().contains("password is wrong"))
    });
    assert!(window.values["more"]["backup"].is_null());

    window.ask(json!({ "do": "open_chat", "chat": EMMA }));
    window.wait("a chat", |window| window.rows("timeline").len() > 1);
    window.ask(json!({ "do": "restore", "path": file, "password": "lighthouse" }));
    window.wait("the account starts anew", |window| {
        window.happened("account_shown").is_some_and(|with| with["account"] == "1" && with["text"] == "1240 messages added")
    });
    window.wait("nothing is open", |window| window.values["chat"].is_null() && window.rows("timeline").is_empty());
    assert!(window.rows("chats").len() > 5 && window.values["more"]["backedUp"].is_string());
    window.ask(json!({ "do": "open_chat", "chat": EMMA }));
    window.wait("the chat opens again", |window| window.rows("timeline").len() > 1);
}

#[test]
fn a_muted_account_is_silent_and_a_removed_one_is_gone() {
    let (mut window, _folder) = with_two_accounts();
    window.ask(json!({ "do": "mute_account", "account": "2", "on": true }));
    window.ask(json!({ "do": "send_text", "chat": PRIYA, "text": "Hello" }));
    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.wait("the message", |window| accounts(window)[1]["messages"].as_u64().unwrap() > 1);
    assert_eq!(accounts(&window)[1]["muted"], true);
    assert_eq!(window.values["accounts"]["messages"], accounts(&window)[0]["messages"]);
    assert!(window.happened("notify").is_none());

    window.ask(json!({ "do": "ring", "account": "2" }));
    window.ask(json!({ "do": "remove_account", "account": "1" }));
    window.wait("the only account", |window| accounts(window).len() == 1);
    assert_eq!((&accounts(&window)[0]["id"], &window.values["me"]["name"]), (&json!("2"), &json!("Robin at work")));
    // The last one stays
    window.ask(json!({ "do": "remove_account", "account": "2" }));
    window.ask(json!({ "do": "unlink" }));
    window.wait("a new code", |window| window.values["link"]["qr"]["size"].is_u64());
    assert_eq!(accounts(&window).len(), 1);
}

#[test]
fn a_call_goes_on_while_another_account_is_shown() {
    let (mut window, _folder) = with_two_accounts();
    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.ask(json!({ "do": "ring", "account": "2" }));
    window.wait("the call", |window| window.values["call"]["phase"] == "incoming");
    assert_eq!((&window.values["call"]["account"], &window.values["call"]["title"]), (&json!("2"), &json!("Priya Nair")));
    assert!(window.happened("call").is_some_and(|with| with["account"] == "2"));
    window.ask(json!({ "do": "answer_call" }));
    window.wait("somebody to talk to", |window| window.values["call"]["active"] == true);
    window.ask(json!({ "do": "call", "chat": EMMA }));
    window.wait("the reason", |window| window.happened("toast").is_some_and(|with| with["error"] == true));
    window.ask(json!({ "do": "show_account", "account": "2" }));
    window.wait("its account", |window| window.values["me"]["name"] == "Robin at work");
    assert_eq!(window.values["call"]["active"], true);
    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.ask(json!({ "do": "hang_up" }));
    window.wait("the end", |window| window.values["call"].is_null());
    window.ask(json!({ "do": "call", "chat": EMMA }));
    window.wait("a call of this account", |window| window.values["call"]["account"] == "1");
}

#[test]
fn the_lock_covers_all_accounts() {
    let (mut window, _folder) = with_two_accounts();
    window.ask(json!({ "do": "set_app_lock", "code": "wild geese" }));
    window.wait("the code", |window| window.values["settings"]["app_lock"] == true);
    window.ask(json!({ "do": "lock" }));
    window.wait("the lock", |window| window.values["more"]["locked"] == true);
    window.ask(json!({ "do": "show_account", "account": "1" }));
    window.wait("the other account", |window| window.values["me"]["name"] == "Robin Hale");
    assert_eq!(window.values["more"]["locked"], true);
    window.ask(json!({ "do": "unlock", "code": "wild geese" }));
    window.wait("the way in", |window| window.values["more"]["locked"] == false);
    window.ask(json!({ "do": "show_account", "account": "2" }));
    window.wait("the second account", |window| window.values["me"]["name"] == "Robin at work");
    assert_eq!(window.values["more"]["locked"], false);

    // Without the code only everything together can go
    window.ask(json!({ "do": "lock" }));
    window.wait("the lock again", |window| window.values["more"]["locked"] == true);
    window.ask(json!({ "do": "unlink" }));
    window.wait("a new code", |window| window.values["link"]["qr"]["size"].is_u64());
    assert_eq!((accounts(&window).len(), &window.values["settings"]["app_lock"]), (1, &json!(false)));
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
