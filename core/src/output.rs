//! What the window was told last. A view is written out again and only sent if it differs.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::value::RawValue;

use crate::Window;

/// One row of a list, already written as JSON.
#[derive(Clone, PartialEq)]
pub(crate) struct Line {
    pub key: String,
    pub json: String,
}

impl Line {
    pub fn new(key: impl Into<String>, row: &impl Serialize) -> Self {
        Self { key: key.into(), json: serde_json::to_string(row).unwrap_or_default() }
    }
}

#[derive(Default)]
struct List {
    /// Which list this is, for example the chat a timeline belongs to. A different one starts from scratch.
    of: String,
    lines: Vec<Line>,
}

/// What the desktop shows outside the window, for every account, and the windows themselves. All of it goes to the window
/// with the list of chats.
const OUTSIDE: [&str; 7] = ["notify", "notify_close", "call", "call_answered", "pane_opened", "pane_closed", "pane_raise"];
/// The call has a window of its own and may belong to another account than the chats.
const CALL: [&str; 2] = ["call", "devices"];
const DURING_CALL: [&str; 3] = ["picture", "call_level", "toast"];
/// Not the name of anything a list can belong to, so the next rows start from scratch.
const NOTHING: &str = "\u{0}";

/// What one account tells one window. Of an account that is not shown only notifications and calls get through.
pub(crate) struct Output {
    window: Window,
    /// Which window, see `panes.rs`
    pub pane: u64,
    pub account: String,
    /// Name of the account in notifications, empty if it is the only one
    pub label: String,
    /// No notifications of messages
    pub muted: bool,
    shown: bool,
    calls: bool,
    sent: HashMap<&'static str, String>,
    lists: HashMap<&'static str, List>,
    /// Values the window still has from the account it showed before
    left: Vec<&'static str>,
    batch: Vec<String>,
    /// From the window of a single chat: what belongs to the desktop
    outside: Vec<String>,
}

/// What the window knows of an account that it no longer shows.
#[derive(Default)]
pub(crate) struct Left {
    values: Vec<&'static str>,
    lists: Vec<&'static str>,
}

#[derive(Serialize)]
struct Value<'a> {
    set: &'a str,
    to: &'a RawValue,
}

#[derive(Serialize)]
struct Happened<'a, T: Serialize> {
    event: &'a str,
    with: T,
}

impl Output {
    pub fn new(window: Window, account: &str) -> Self {
        Self {
            window,
            pane: 0,
            account: account.to_owned(),
            label: String::new(),
            muted: false,
            shown: false,
            calls: false,
            sent: HashMap::new(),
            lists: HashMap::new(),
            left: Vec::new(),
            batch: Vec::new(),
            outside: Vec::new(),
        }
    }

    /// For another window of the same account. It always shows this one.
    pub fn for_pane(main: &Self, pane: u64) -> Self {
        Self { pane, label: main.label.clone(), muted: main.muted, shown: true, ..Self::new(main.window, &main.account) }
    }

    pub fn shown(&self) -> bool {
        self.shown
    }

    /// The window shows the call of this account.
    pub fn calls(&self) -> bool {
        self.calls
    }

    pub fn set_calls(&mut self, on: bool) {
        self.calls = on;
        for name in CALL {
            self.sent.remove(name);
        }
    }

    pub fn show(&mut self, left: Left) {
        self.shown = true;
        self.left = left.values;
        self.lists = left.lists.into_iter().map(|name| (name, List { of: NOTHING.into(), lines: Vec::new() })).collect();
    }

    pub fn hide(&mut self) -> Left {
        self.flush();
        self.shown = false;
        let known = |name: &&'static str| !CALL.contains(name);
        let left = Left {
            values: self.sent.keys().copied().filter(known).collect(),
            lists: self.lists.keys().copied().collect(),
        };
        self.sent.retain(|name, _| CALL.contains(name));
        self.lists.clear();
        left
    }

    /// Takes back what the account before had and this one has not.
    pub fn settle(&mut self) {
        for name in std::mem::take(&mut self.left) {
            if !self.sent.contains_key(name) {
                self.set(name, &());
            }
        }
        let empty: Vec<&'static str> =
            self.lists.iter().filter(|(_, list)| list.of == NOTHING).map(|(name, _)| *name).collect();
        for name in empty {
            self.list(name, "", Vec::new());
        }
    }

    /// Something the window keeps and shows until it changes.
    pub fn set(&mut self, name: &'static str, value: &impl Serialize) {
        if !(if CALL.contains(&name) { self.calls } else { self.shown }) {
            return;
        }
        let Ok(json) = serde_json::to_string(value) else { return };
        if self.sent.get(name) == Some(&json) {
            return;
        }
        if let Ok(raw) = RawValue::from_string(json.clone()) {
            self.batch.push(serde_json::to_string(&Value { set: name, to: &raw }).unwrap_or_default());
        }
        self.sent.insert(name, json);
    }

    /// Something that happens once, such as a notification.
    pub fn event(&mut self, name: &str, with: impl Serialize) {
        if OUTSIDE.contains(&name) {
            if self.muted && name == "notify" {
                return;
            }
            let mut with = serde_json::to_value(with).unwrap_or_default();
            if !with.is_object() {
                with = serde_json::json!({});
            }
            with["account"] = self.account.as_str().into();
            with["label"] = self.label.as_str().into();
            let batch = if self.pane == 0 { &mut self.batch } else { &mut self.outside };
            batch.push(serde_json::to_string(&Happened { event: name, with }).unwrap_or_default());
        } else if self.shown || self.calls && DURING_CALL.contains(&name) {
            self.batch.push(serde_json::to_string(&Happened { event: name, with }).unwrap_or_default());
        }
    }

    /// Sends what is different between the rows the window has and these.
    pub fn list(&mut self, name: &'static str, of: &str, lines: Vec<Line>) {
        if !self.shown {
            return;
        }
        let old = self.lists.entry(name).or_default();
        let quoted = |text: &str| serde_json::to_string(text).unwrap_or_default();
        let rows = |lines: &[Line]| {
            let mut json = String::from("[");
            for (index, line) in lines.iter().enumerate() {
                if index > 0 {
                    json.push(',');
                }
                json.push_str(&line.json);
            }
            json.push(']');
            json
        };
        if old.of != of || (old.lines.is_empty() && !lines.is_empty()) {
            self.batch.push(format!(
                "{{\"list\":{},\"of\":{},\"reset\":{}}}",
                quoted(name),
                quoted(of),
                rows(&lines)
            ));
            *old = List { of: of.to_owned(), lines };
            return;
        }
        let mut steps = Vec::new();
        for step in steps_between(&old.lines, &lines) {
            steps.push(match step {
                Step::Remove { at, count } => format!("{{\"remove\":{at},\"count\":{count}}}"),
                Step::Insert { at, count } => {
                    format!("{{\"insert\":{at},\"rows\":{}}}", rows(&lines[at..at + count]))
                }
                Step::Move { from, to } => format!("{{\"move\":{from},\"to\":{to}}}"),
                Step::Change { at } => format!("{{\"change\":{at},\"row\":{}}}", lines[at].json),
            });
        }
        if !steps.is_empty() {
            self.batch.push(format!("{{\"list\":{},\"steps\":[{}]}}", quoted(name), steps.join(",")));
            old.lines = lines;
        }
    }

    pub fn frame(&self, slot: &str, image: Option<&egui::ColorImage>) {
        if self.calls {
            self.window.frame(slot, image);
        }
    }

    pub fn flush(&mut self) {
        if !self.outside.is_empty() {
            self.window.changed(&format!("[{}]", self.outside.join(",")));
            self.outside.clear();
        }
        if !self.batch.is_empty() {
            let batch = self.batch.join(",");
            self.window.changed(&match self.pane {
                0 => format!("[{batch}]"),
                pane => format!("{{\"pane\":{pane},\"changes\":[{batch}]}}"),
            });
            self.batch.clear();
        }
    }

    /// What the window would hear next.
    #[cfg(test)]
    pub fn take(&mut self) -> Vec<serde_json::Value> {
        self.batch.drain(..).map(|line| serde_json::from_str(&line).unwrap()).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Remove { at: usize, count: usize },
    Insert { at: usize, count: usize },
    Move { from: usize, to: usize },
    Change { at: usize },
}

/// Turns one list into the other. Applied in order, each step refers to the list as the steps before it left it.
/// Rows at both ends that stayed are found first, so the usual cases (new message, older page, one tick) are one step.
fn steps_between(old: &[Line], new: &[Line]) -> Vec<Step> {
    let mut steps = Vec::new();
    let start = old.iter().zip(new).take_while(|(a, b)| a.key == b.key).count();
    let end = old[start..]
        .iter()
        .rev()
        .zip(new[start..].iter().rev())
        .take_while(|(a, b)| a.key == b.key)
        .count();
    let (removed, added) = (old.len() - start - end, new.len() - start - end);
    let middle_old = &old[start..start + removed];
    let middle_new = &new[start..start + added];
    let mut contents: HashMap<&str, &str> = HashMap::new();

    let mut keys: Vec<&str> = middle_old.iter().map(|line| line.key.as_str()).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    let mut wanted: Vec<&str> = middle_new.iter().map(|line| line.key.as_str()).collect();
    let order = wanted.clone();
    wanted.sort_unstable();
    if removed > 0 && removed <= 400 && sorted == wanted {
        // The same rows in another order, as when a chat moves to the top
        for (to, key) in order.iter().enumerate() {
            let Some(from) = keys.iter().position(|known| known == key) else { continue };
            if from != to {
                let moved = keys.remove(from);
                keys.insert(to, moved);
                steps.push(Step::Move { from: start + from, to: start + to });
            }
        }
        contents = middle_old.iter().map(|line| (line.key.as_str(), line.json.as_str())).collect();
    } else {
        if removed > 0 {
            steps.push(Step::Remove { at: start, count: removed });
        }
        if added > 0 {
            steps.push(Step::Insert { at: start, count: added });
        }
    }
    for (at, line) in new.iter().enumerate() {
        let before = if at < start {
            Some(old[at].json.as_str())
        } else if at >= new.len() - end {
            Some(old[old.len() - (new.len() - at)].json.as_str())
        } else {
            contents.get(line.key.as_str()).copied()
        };
        if before.is_some_and(|before| before != line.json) {
            steps.push(Step::Change { at });
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<Line> {
        text.split_whitespace()
            .map(|word| {
                let (key, content) = word.split_once(':').unwrap_or((word, ""));
                Line { key: key.into(), json: content.into() }
            })
            .collect()
    }

    fn apply(old: &[Line], new: &[Line]) -> (Vec<Line>, usize) {
        let steps = steps_between(old, new);
        let mut list = old.to_vec();
        for step in &steps {
            match *step {
                Step::Remove { at, count } => drop(list.drain(at..at + count)),
                Step::Insert { at, count } => {
                    list.splice(at..at, new[at..at + count].iter().cloned());
                }
                Step::Move { from, to } => {
                    let line = list.remove(from);
                    list.insert(to, line);
                }
                Step::Change { at } => list[at] = new[at].clone(),
            }
        }
        (list, steps.len())
    }

    #[test]
    fn steps_lead_from_one_list_to_the_other() {
        for (old, new, most) in [
            ("", "a b", 1),
            ("a b", "", 1),
            ("a b c", "a b c", 0),
            ("a b c", "a b c d", 1),
            ("day c d", "day a b c d", 1),
            ("a:1 b:1 c:1", "a:1 b:2 c:1", 1),
            ("a:1 b:1 c:1", "a:2 b:1 c:2", 2),
            ("a b c d", "d a b c", 1),
            ("a:1 b:1 c:1 d:1", "a:1 d:2 b:1 c:1", 2),
            ("a b c d", "a d", 1),
            ("a:1 b:1 x:1 c:1", "a:2 b:1 y:1 z:1 c:3", 4),
        ] {
            let (old, new) = (lines(old), lines(new));
            let (result, steps) = apply(&old, &new);
            assert!(result == new);
            assert!(steps <= most, "{steps} steps instead of {most}");
        }
    }
}
