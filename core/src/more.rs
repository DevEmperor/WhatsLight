//! What WhatsLight can do beyond the engine it started from: the state behind the commands and answers of
//! `engine/src/more.rs`.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use engine::backend::Command;
use engine::calls::CallUpdate;
use engine::model::{Delivery, Label, Message};
use engine::more::{Ask, Hunt, Notice, Scheduled, Tell};
use engine::util;
use serde_json::{Value, json};

use crate::app::App;
use crate::names::LOCALE;

/// A reaction in a call flies up and is gone.
const REACTION: Duration = Duration::from_secs(4);

/// Files that did not reach WhatsApp. The same command sends them again.
pub(crate) struct Failed {
    pub id: u64,
    pub chat: String,
    pub name: String,
    pub error: String,
    pub files: Command,
}

/// What a group call shows about the people in it.
#[derive(Default)]
pub(crate) struct CallExtras {
    pub hands: HashSet<String>,
    pub muted: HashSet<String>,
    pub screens: HashSet<String>,
    pub reactions: Vec<(String, String, Instant)>,
    /// on, admin, people who want to come in
    pub waiting: Value,
}

#[derive(Default)]
pub(crate) struct More {
    /// The archive could not be cleared when the account was unlinked
    pub chats_kept: bool,
    /// More about messages than their content says, by their ids
    pub details: HashMap<String, Value>,
    /// Disappearing messages somebody kept, by chat
    pub kept: HashMap<String, HashSet<String>>,
    pub notices: HashMap<String, Vec<Notice>>,
    pub scheduled: Vec<Scheduled>,
    pub failed: Vec<Failed>,
    pub lists: Vec<Label>,
    pub muted_status: HashSet<String>,
    pub status_details: Value,
    pub audience: Value,
    pub join_requests: HashMap<String, Vec<(String, i64)>>,
    /// Groups whose new members get the last messages as soon as they are in
    pub share_with_new: HashSet<String>,
    /// Tags people gave themselves, by group: {person: tag}
    pub tags: HashMap<String, Value>,
    pub people: HashMap<String, Value>,
    pub channels: HashMap<String, Value>,
    /// Who follows the channels of ours
    pub followers: HashMap<String, Value>,
    pub insights: HashMap<String, Value>,
    /// When a group was last in a notification, until it is read
    pub announced: HashMap<String, i64>,
    pub account: Value,
    pub username: Value,
    /// The reports WhatsApp makes about the "account" and its "channels"
    pub reports: HashMap<String, Value>,
    pub limits: Value,
    pub pin_limit: usize,
    pub call: CallExtras,
    /// The call that rings beside the running one
    pub second: Option<CallUpdate>,
    /// It takes the place of the running one now, so nobody has to hear of it again
    pub second_known: bool,
    /// The number that is looked up is not for a new chat
    pub stay: bool,
    /// When the window last heard how loud the microphone is, if it wants to know
    pub level_told: Option<Instant>,
    /// The calls page shows only calls with these words, or only missed ones
    pub calls_with: (String, bool),
    /// The search in the chat list goes on with this one
    pub hunt: Hunt,
    pub chat_hunt: Hunt,
    /// Goes into the composer of the chat a link opens
    pub words: Option<String>,
    /// "saving" or "restoring" while the engine works on a backup
    pub backup: Option<&'static str>,
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

impl More {
    pub fn pause(&self) -> Option<Duration> {
        self.call.reactions.first().map(|(_, _, since)| REACTION.saturating_sub(since.elapsed()))
    }
}

impl App {
    /// The window asks the engine for something the core has no part in, or only a small one.
    pub(crate) fn ask(&mut self, mut ask: Ask) {
        match &mut ask {
            Ask::Retry { chat, id } => {
                if let Some(message) = self.conversations.get_mut(chat).and_then(|known| known.get_mut(id)) {
                    message.status = Delivery::Pending;
                }
                self.timeline_changed = true;
            }
            Ask::SendCards { chat, .. }
            | Ask::SendPollWith { chat, .. }
            | Ask::SendEvent { chat, .. }
            | Ask::SendPlace { chat, .. }
            | Ask::PostToChannel { chat, .. } => {
                let chat = chat.clone();
                return self.send_out(&chat, Command::More(ask));
            }
            Ask::StatusVideo { attempt, .. } | Ask::StatusVoice { attempt, .. } | Ask::StatusText { attempt, .. } => {
                self.status_attempt += 1;
                *attempt = self.status_attempt;
            }
            _ => {}
        }
        self.send(Command::More(ask));
    }

    pub(crate) fn told(&mut self, tell: Tell) {
        match tell {
            Tell::Reminders(_)
            | Tell::Marks { .. }
            | Tell::MarkedWith { .. }
            | Tell::Versions { .. }
            | Tell::Deleted(_)
            | Tell::ShowDeleted(_)
            | Tell::Portraits { .. } => self.kept(tell),
            Tell::UploadFailed { files, chat, name, error } => {
                let id = self.next_request();
                self.more.failed.push(Failed { id, chat, name, error, files: *files });
                self.changes.side = true;
            }
            Tell::Details(list) => {
                self.more.details.extend(list);
                self.timeline_changed = true;
            }
            Tell::Kept { chat, ids } => {
                self.more.kept.insert(chat, ids.into_iter().collect());
                self.timeline_changed = true;
            }
            Tell::Notices { chat, items, all } => {
                let known = self.more.notices.entry(chat).or_default();
                if all {
                    *known = items;
                } else {
                    known.extend(items);
                }
                known.sort_by_key(|notice| notice.at);
                known.dedup_by(|a, b| a.id == b.id);
                self.timeline_changed = true;
            }
            Tell::Files(files) => self.files_measured(files),
            Tell::FilesDeleted(files) => self.files_deleted(&files),
            Tell::AskingPhone(id) => self.asking_phone(&id),
            Tell::BackedUp(result) => self.backed_up(result),
            Tell::Restored(result) => self.restored(result),
            Tell::Found { hunt, messages } => {
                let messages = match self.library_found(&hunt, messages) {
                    Ok(()) => return,
                    Err(messages) => messages,
                };
                if hunt.chat.is_empty() && hunt == self.more.hunt {
                    self.search_hits = messages;
                    self.search_hits_for = hunt.text;
                    self.changes.chats = true;
                } else if let Some(pane) = self.pane_where(|app| app.more.chat_hunt == hunt) {
                    self.in_pane(pane, |app| app.chat_search_hits = messages);
                    self.changes.side = true;
                }
            }
            Tell::JoinRequests { chat, people } => {
                self.more.join_requests.insert(chat, people);
                self.changes.side = true;
            }
            Tell::Scheduled(list) => {
                self.more.scheduled = list;
                self.changes.side = true;
            }
            Tell::MutedStatus(people) => {
                self.more.muted_status = people.into_iter().collect();
                self.changes.side = true;
                self.changes.chats = true;
            }
            Tell::StatusViewers { id, people } => {
                let people: Vec<Value> = people
                    .iter()
                    .map(|view| {
                        json!({
                            "id": view.person, "name": self.person(&view.person, None), "reaction": view.reaction,
                            "time": util::moment_stamp(LOCALE, view.at),
                        })
                    })
                    .collect();
                self.out.event("status_viewers", json!({ "id": id, "people": people }));
            }
            Tell::Readers(receipts) => self.tell_readers(&receipts),
            Tell::FoundDay { chat, from, found } => self.found_day(&chat, from, found),
            Tell::SecondCall(call) => self.second_call(call.map(|call| *call)),
            Tell::Open(chat) => self.open_chat(chat, None),
            Tell::Done(text) => self.toast(text),
            Tell::Event(name, value) => self.told_event(name, value),
        }
    }

    fn told_event(&mut self, name: &str, mut value: Value) {
        let person = value["person"].as_str().unwrap_or_default().to_owned();
        let on = value["on"].as_bool().unwrap_or_default();
        let mark = |set: &mut HashSet<String>| if on { set.insert(person.clone()) } else { set.remove(&person) };
        self.changes.side = true;
        match name {
            "person" => {
                if let Some(id) = value["id"].as_str() {
                    self.more.people.insert(id.to_owned(), value);
                }
            }
            "channel" => {
                if let Some(id) = value["id"].as_str().map(str::to_owned) {
                    let looking = self.pane_where(|app| app.info.as_ref().is_some_and(|info| info.chat == id)).is_some();
                    if looking && matches!(value["role"].as_str(), Some("owner" | "admin")) {
                        self.ask(Ask::LoadFollowers { chat: id.clone() });
                        self.ask(Ask::LoadInsights { chat: id.clone() });
                    }
                    // An invitation to run it may be on the screen
                    self.timeline_changed = true;
                    self.more.channels.insert(id, value);
                }
            }
            "followers" => {
                if let Some(id) = value["id"].as_str() {
                    self.more.followers.insert(id.to_owned(), value["people"].clone());
                }
            }
            "insights" => {
                if let Some(id) = value["id"].as_str() {
                    self.more.insights.insert(id.to_owned(), value["insights"].clone());
                }
            }
            "tags" => {
                if let Some(chat) = value["chat"].as_str() {
                    self.more.tags.insert(chat.to_owned(), value["tags"].clone());
                    self.timeline_changed = true;
                }
            }
            "account" => self.more.account = value,
            "own_username" => self.more.username = value,
            "report" => {
                if let Some(at) = value["at"].as_i64().filter(|at| *at > 0) {
                    value["time"] = json!(util::moment_stamp(LOCALE, at));
                }
                if let Some(size) = value["size"].as_u64() {
                    value["size"] = json!(util::bytes(size));
                }
                if let Some(kind) = value["kind"].as_str().map(str::to_owned) {
                    self.more.reports.insert(kind, value);
                }
            }
            "limits" => self.more.limits = value,
            "status_details" => self.more.status_details = value,
            "status_audience" => self.more.audience = value,
            "call_hand" => {
                mark(&mut self.more.call.hands);
            }
            "call_muted" => {
                mark(&mut self.more.call.muted);
            }
            "call_screen" => {
                mark(&mut self.more.call.screens);
            }
            "call_reaction" => {
                self.more.call.reactions.retain(|(id, _, _)| *id != person);
                if let Some(emoji) = value["emoji"].as_str().filter(|emoji| !emoji.is_empty()) {
                    self.more.call.reactions.push((person, emoji.to_owned(), Instant::now()));
                }
            }
            "call_waiting" => self.more.call.waiting = value,
            "reaction" => self.notify_reaction(&value),
            // The window already knows "call_link" as a link somebody clicked
            "call_link" => self.out.event("own_call_link", value),
            "security_code" => {
                let id = value["id"].as_str().unwrap_or_default();
                value["name"] = json!(self.person(id, None).trim_start_matches('~'));
                self.out.event("security_code", value);
            }
            "channel_found" => {
                value["count"] = json!(crate::timeline::short_number(value["followers"].as_u64().unwrap_or_default()));
                self.out.event("channel_found", value);
            }
            "channels_found" => {
                for channel in value["channels"].as_array_mut().into_iter().flatten() {
                    channel["count"] = json!(crate::timeline::short_number(channel["followers"].as_u64().unwrap_or_default()));
                    let followed = channel["id"].as_str().and_then(|id| self.chat(id)).is_some_and(|chat| !chat.left);
                    channel["role"] = json!(if followed { "follower" } else { "" });
                }
                self.out.event("channels_found", value);
            }
            "username_found" => {
                if let Some(id) = value["id"].as_str() {
                    value["name"] = json!(self.person(id, None).trim_start_matches('~'));
                }
                self.out.event("username_found", value);
            }
            name => self.out.event(name, value),
        }
    }

    pub(crate) fn tick_more(&mut self) {
        let before = self.more.call.reactions.len();
        self.more.call.reactions.retain(|(_, _, since)| since.elapsed() < REACTION);
        self.changes.side |= before != self.more.call.reactions.len();
    }

    /// Sends files again that did not reach WhatsApp, or gives them up.
    pub(crate) fn failed_files(&mut self, id: u64, again: bool) {
        let Some(at) = self.more.failed.iter().position(|failed| failed.id == id) else { return };
        let failed = self.more.failed.remove(at);
        self.changes.side = true;
        if again {
            self.send(failed.files);
        }
    }

    pub(crate) fn more_view(&self) -> Value {
        let lists: Vec<Value> = self
            .more
            .lists
            .iter()
            .map(|list| {
                let chats: Vec<&str> = self
                    .chats
                    .iter()
                    .filter(|chat| chat.labels.contains(&list.id))
                    .map(|chat| chat.id.as_str())
                    .collect();
                json!({ "id": list.id, "name": list.name, "chats": chats })
            })
            .collect();
        let scheduled: Vec<Value> = self
            .more
            .scheduled
            .iter()
            .map(|one| {
                json!({
                    "chat": one.chat, "id": one.id, "text": one.text, "at": one.at,
                    "title": self.title_of(&one.chat), "time": util::moment_stamp(LOCALE, one.at),
                })
            })
            .collect();
        let failed: Vec<Value> = self
            .more
            .failed
            .iter()
            .map(|failed| json!({ "id": failed.id, "chat": failed.chat, "name": failed.name, "error": failed.error }))
            .collect();
        let mut limits = self.more.limits.clone();
        for key in ["locked_until", "again", "expires"] {
            if let Some(at) = limits[key].as_i64().filter(|at| *at > util::now()) {
                limits[format!("{key}_time")] = json!(util::moment_stamp(LOCALE, at));
            }
        }
        let quiet = match self.settings.quiet_until {
            _ if !self.quiet_now() => String::new(),
            until if until < 0 => "Until you turn it off".into(),
            until => format!("Until {}", util::moment_stamp(LOCALE, until)),
        };
        let audience = strings(&self.more.audience["people"]);
        let muted: Vec<Value> =
            self.more.muted_status.iter().map(|id| json!({ "id": id, "name": self.person(id, None) })).collect();
        json!({
            "lists": lists, "scheduled": scheduled, "failed": failed, "limits": limits, "mutedStatus": muted,
            "audience": { "mode": self.more.audience["mode"], "people": audience },
            "timer": self.more.account["timer"], "timerText":
                util::disappearing_value(LOCALE, self.more.account["timer"].as_u64().unwrap_or(0) as u32),
            "noPreviews": self.more.account["no_previews"], "username": self.more.username, "reports": self.more.reports,
            "pinLimit": self.more.pin_limit.max(3),
            "locked": self.locks.app, "lockedOpen": self.locks.chats_open, "quiet": self.quiet_now(), "quietText": quiet,
            "exporting": self.exporting.as_ref().map(|(_, view)| view),
            "ownGroups": self.own_groups(), "favorites": self.favorites(), "backup": self.more.backup,
            "backedUp": self.settings.backed_up.get(&self.out.account).map(|at| util::moment_stamp(LOCALE, *at)),
        })
    }

    /// Groups we can put into a community: we run them, and they are in none yet.
    fn own_groups(&self) -> Vec<Value> {
        let mut groups: Vec<Value> = self
            .chats
            .iter()
            .filter(|chat| chat.is_group() && chat.admin && !chat.left && !chat.is_parent_group)
            .filter(|chat| chat.parent_group_jid.is_none())
            .map(|chat| json!({ "id": chat.id, "name": self.title(chat), "count": chat.participants.len() }))
            .collect();
        groups.sort_by_cached_key(|group| group["name"].as_str().unwrap_or_default().to_lowercase());
        groups
    }

    /// Names in the middle of a sentence: "Anna, Ben and you".
    fn names(&self, ids: &[String]) -> String {
        let names: Vec<String> = ids
            .iter()
            .map(|id| if self.is_me(id) { "you".into() } else { self.person(id, None).trim_start_matches('~').to_owned() })
            .collect();
        match names.as_slice() {
            [] => "somebody".into(),
            [one] => one.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        }
    }

    /// The favorites in their order.
    fn favorites(&self) -> Vec<Value> {
        let mut chats: Vec<_> = self.chats.iter().filter(|chat| chat.favorite && !chat.is_channel() && !chat.locked).collect();
        chats.sort_by_key(|chat| chat.favorite_position);
        chats.into_iter().map(|chat| json!({ "id": chat.id, "title": self.title(chat), "group": chat.is_group() })).collect()
    }

    /// A change in a chat in words, nothing if it stays out of sight.
    pub(crate) fn notice_text(&self, notice: &Notice) -> Option<String> {
        let first = |text: String| {
            let mut letters = text.chars();
            letters.next().map(|letter| letter.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default()
        };
        let known = !notice.who.is_empty();
        let who = first(self.names(std::slice::from_ref(&notice.who)));
        let whom = self.names(&notice.whom);
        let one = notice.whom.len() == 1;
        let us = one && self.is_me(&notice.whom[0]);
        let (was, is, they) = if us || !one { ("were", "are", "their") } else { ("was", "is", "their") };
        let settings = |text: &str| format!("{who} changed this group's settings to allow {text}");
        Some(match notice.kind.as_str() {
            "create" if known && notice.text.is_empty() => format!("{who} created this group"),
            "create" if known => format!("{who} created group “{}”", notice.text),
            "create" => "This group was created".into(),
            "add" if known => format!("{who} added {whom}"),
            "add" => format!("{} {was} added", first(whom)),
            "join" => format!("{} joined using this group's invite link", first(whom)),
            "leave" => format!("{} left", first(whom)),
            "remove" if known => format!("{who} removed {whom}"),
            "remove" => format!("{} {was} removed", first(whom)),
            "promote" => format!("{} {is} now {}", first(whom), if one { "an admin" } else { "admins" }),
            "demote" => format!("{} {is} no longer {}", first(whom), if one { "an admin" } else { "admins" }),
            "subject" => format!("{who} changed the group name to “{}”", notice.text),
            "icon" => format!("{who} changed this group's icon"),
            "description" => format!("{who} changed the group description"),
            "link" => format!("{who} reset this group's invite link"),
            "locked" => settings("only admins to edit this group's settings"),
            "unlocked" => settings("all members to edit this group's settings"),
            "announce" => settings("only admins to send messages to this group"),
            "everyone" => settings("all members to send messages to this group"),
            "approval" => format!("{who} turned on admin approval to join this group"),
            "no_approval" => format!("{who} turned off admin approval to join this group"),
            "request" => format!("{} asked to join", first(whom)),
            "security" if !self.settings.security_notices => return None,
            "security" => format!("Your security code with {} changed. Click to learn more", self.names(&[notice.who.clone()])),
            "number" => format!("{who} changed {they} phone number"),
            "delete" => format!("{who} deleted this group"),
            "history" if notice.whom.is_empty() => format!("{who} sent message history to new members"),
            "history" => format!("{who} sent {} message history", self.names(&notice.whom)),
            _ => return None,
        })
    }

    /// Looks for messages of a kind or a person, or only for words if neither is set.
    pub(crate) fn hunt(&mut self, hunt: Hunt) {
        if hunt.chat.is_empty() {
            self.more.hunt = hunt.clone();
        } else {
            self.more.chat_hunt = hunt.clone();
        }
        self.send(Command::More(Ask::Hunt(hunt)));
    }

    /// Whether we may post to a channel.
    pub(crate) fn runs_channel(&self, chat: &str) -> bool {
        self.more
            .channels
            .get(chat)
            .is_some_and(|channel| matches!(channel["role"].as_str(), Some("owner" | "admin")))
    }

    /// What the menu of a message offers beyond the usual.
    pub(crate) fn more_actions(&self, chat: &engine::model::Chat, message: &Message, can: &mut Vec<&'static str>) {
        if message.from_me && message.status == Delivery::Failed {
            can.insert(0, "retry");
        }
        let real = message.known_to_phone() && !matches!(message.content, engine::model::Content::Revoked);
        if !real || chat.is_channel() {
            return;
        }
        if chat.disappearing_timer().is_some_and(|seconds| seconds > 0) {
            let kept = self.more.kept.get(&chat.id).is_some_and(|kept| kept.contains(&message.id));
            can.push(if kept { "unkeep" } else { "keep" });
        }
        if !message.from_me {
            if chat.is_group() && chat.admin {
                can.push("remove");
            }
            can.push("report");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_of_ids_are_read() {
        assert_eq!(strings(&json!(["a", 1, "b"])), ["a", "b"]);
        assert!(strings(&Value::Null).is_empty());
    }
}
