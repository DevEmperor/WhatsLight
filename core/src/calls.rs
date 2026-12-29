//! The current call. Tones are played by the window, which gets told which one belongs to the moment.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use engine::backend::Command;
use engine::calls::{CallPhase, CallUpdate, DeviceKind, GroupCall, PeerAudio, next_generation};
use engine::model::{CallDirection, CallStatus, ChatKind};
use engine::util;
use serde_json::{Value, json};

use crate::app::App;
use crate::language::{locale, say, tr};

/// How a call ended stays readable for this long.
const FAREWELL: Duration = Duration::from_millis(2500);

/// WhatsApp's limit, with ourselves
const MOST_IN_A_CALL: usize = 32;

impl App {
    pub(crate) fn call_changed(&mut self, update: CallUpdate) {
        if self.call_dismissed == Some(update.generation) {
            return;
        }
        if let Some(current) = &self.call {
            let older = current.generation > update.generation && current.phase != CallPhase::Placing;
            let other_ended =
                !update.phase.is_live() && current.generation != update.generation && current.phase.is_live();
            if older || other_ended {
                return;
            }
        }
        let known = self.call.as_ref().is_some_and(|current| current.generation == update.generation);
        if !known {
            self.more.call = Default::default();
        }
        if update.phase != CallPhase::Incoming && self.call.as_ref().is_some_and(|call| call.phase == CallPhase::Incoming)
        {
            self.out.event("call_answered", json!({ "chat": update.chat }));
        }
        if update.phase == CallPhase::Incoming && !known && !std::mem::take(&mut self.more.second_known) {
            self.announce_call(&update);
        }
        if update.phase.is_live() {
            self.call_farewell = None;
        } else {
            self.call_cancel = None;
            if self.call.is_none() {
                return;
            }
            self.call_farewell = Some(Instant::now() + FAREWELL);
            self.clear_call_pictures(|_| false);
        }
        if !update.camera_on {
            self.clear_call_pictures(|slot| slot != "local");
        }
        if !update.remote_video {
            self.clear_call_pictures(|slot| slot != "remote");
        }
        if let Some(group) = &update.group {
            let sending: Vec<&str> =
                group.participants.iter().filter(|person| person.video).map(|person| person.id.as_str()).collect();
            self.clear_call_pictures(|slot| slot == "local" || slot == "remote" || sending.contains(&slot));
        }
        self.call = Some(update);
        self.changes.side = true;
    }

    fn clear_call_pictures(&mut self, keep: impl Fn(&str) -> bool) {
        let gone: Vec<String> = self.call_slots.iter().filter(|slot| !keep(slot)).cloned().collect();
        for slot in gone {
            self.out.frame(&slot, None);
            self.call_slots.remove(&slot);
        }
    }

    pub(crate) fn call_picture(
        &mut self,
        local: Option<Arc<egui::ColorImage>>,
        remote: Option<Arc<egui::ColorImage>>,
        from: Option<String>,
    ) {
        if !self.call.as_ref().is_some_and(|call| call.phase.is_live()) {
            return;
        }
        let remote_slot = from.unwrap_or_else(|| "remote".into());
        for (slot, image) in [("local", local), (remote_slot.as_str(), remote)] {
            if let Some(image) = image {
                self.out.frame(slot, Some(&image));
                self.call_slots.insert(slot.to_owned());
            }
        }
    }

    /// Somebody calls while a call is running, or stopped doing so.
    pub(crate) fn second_call(&mut self, call: Option<CallUpdate>) {
        match &call {
            // The setting is about being called at all, so a stranger does not get through here either
            Some(call) if self.call_is_quiet(&call.chat) => return,
            Some(call) => {
                self.want_picture(&call.chat);
                self.announce_call(call);
            }
            None if !self.more.second_known => self.out.event("call_answered", Value::Null),
            None => {}
        }
        self.more.second = call;
        self.changes.side = true;
    }

    fn announce_call(&mut self, call: &CallUpdate) {
        if self.call_is_quiet(&call.chat) {
            return;
        }
        let picture = self.dirs.avatar_file(&call.chat, false);
        let picture = picture.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(picture);
        let view = json!({
            "chat": call.chat,
            "title": if self.settings.previews { self.title_of(&call.chat) } else { "WhatsLight".into() },
            "body": self.incoming_text(call),
            "picture": picture.filter(|_| self.settings.previews),
            "notify": self.settings.notifications && self.settings.notify_calls,
        });
        self.out.event("call", view);
    }

    /// Whether somebody takes part in the running call.
    pub(crate) fn is_calling(&self, id: &str) -> bool {
        let people = self.call.iter().chain(&self.more.second).flat_map(|call| {
            let group = call.group.iter().flat_map(|group| &group.participants).map(|person| person.id.as_str());
            std::iter::once(call.chat.as_str()).chain(group)
        });
        people.chain(self.me.as_deref()).any(|known| known == id)
    }

    /// A call that nobody is told about.
    pub(crate) fn rings_quietly(&self) -> bool {
        self.call.as_ref().is_some_and(|call| call.phase == CallPhase::Incoming && self.call_is_quiet(&call.chat))
    }

    /// Whether a call from here neither rings nor shows a notification.
    fn call_is_quiet(&self, chat: &str) -> bool {
        if self.out.muted {
            return true;
        }
        let stranger = ChatKind::from_id(chat) == ChatKind::Direct
            && self.contacts.get(chat).is_none_or(|contact| contact.full_name.is_none());
        let hidden = self.chat(chat).is_some_and(|chat| chat.muted(util::now()) || chat.archived || chat.locked);
        hidden || self.quiet_now() || (stranger && self.settings.silence_unknown)
    }

    /// Do not disturb.
    pub(crate) fn quiet_now(&self) -> bool {
        self.settings.quiet_until < 0 || self.settings.quiet_until > util::now()
    }

    fn incoming_text(&self, call: &CallUpdate) -> String {
        match &call.group {
            Some(GroupCall { caller: Some(caller), .. }) => {
                let name = self.person(caller, None);
                let name = name.trim_start_matches('~');
                if call.video { say!("Group video call from {name}", name) } else { say!("Group voice call from {name}", name) }
            }
            Some(_) if call.video => tr("Incoming group video call").into(),
            Some(_) => tr("Incoming group voice call").into(),
            None if call.video => tr("Incoming video call").into(),
            None => tr("Incoming voice call").into(),
        }
    }

    pub(crate) fn phone_only_call(&mut self, call: &CallUpdate) {
        if call.phase == CallPhase::Incoming {
            let title = self.title_of(&call.chat);
            let text = self.incoming_text(call);
            self.toast(say!("{title}: {text}. Answer it on your phone", title, text));
        }
    }

    pub(crate) fn place_call(&mut self, chat: String, video: bool) {
        if self.call.as_ref().is_some_and(|call| call.phase.is_live()) {
            return self.fail(tr("You are already in a call"));
        }
        if self.blocklist.contains(&chat) {
            return self.fail(tr("Unblock this contact to call them"));
        }
        if self.chat(&chat).is_some_and(|chat| chat.is_group() && chat.participants.len() > MOST_IN_A_CALL) {
            return self.fail(say!("Group calls work with up to {most} people", most = MOST_IN_A_CALL));
        }
        let generation = next_generation();
        let cancel = Arc::new(AtomicBool::new(false));
        let mut call = CallUpdate::placing(generation, chat.clone(), video);
        if ChatKind::from_id(&chat) == ChatKind::Group {
            call.group = Some(GroupCall::default());
        }
        self.want_picture(&chat);
        self.send(Command::StartCall { chat, video, generation, cancel: cancel.clone() });
        self.call_changed(call);
        self.call_cancel = Some(cancel);
    }

    pub(crate) fn join_call(&mut self, token: String, video: bool) {
        if self.call.as_ref().is_some_and(|call| call.phase.is_live()) {
            return self.fail(tr("You are already in a call"));
        }
        let generation = next_generation();
        let cancel = Arc::new(AtomicBool::new(false));
        self.send(Command::JoinCallLink { token, video, generation, cancel: cancel.clone() });
        let mut call = CallUpdate::placing(generation, String::new(), video);
        call.group = Some(GroupCall { link: true, ..GroupCall::default() });
        self.call_changed(call);
        self.call_cancel = Some(cancel);
    }

    /// Whoever hangs up knows how the call ended, so the window closes at once.
    pub(crate) fn dismiss_call(&mut self) {
        if let Some(cancel) = self.call_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        if let Some(call) = self.call.take() {
            self.call_dismissed = Some(call.generation);
            self.out.event("call_answered", json!({ "chat": call.chat }));
        }
        self.call_farewell = None;
        self.clear_call_pictures(|_| false);
        self.changes.side = true;
    }

    pub(crate) fn tick_call(&mut self) {
        if self.call_farewell.is_some_and(|until| Instant::now() >= until) {
            self.call_farewell = None;
            self.call = None;
            self.changes.side = true;
        }
        self.changes.side |= self.call.as_ref().is_some_and(|call| call.started.is_some());
    }

    /// Calls ask the worker for their devices, voice messages open them on their own.
    pub(crate) fn tell_devices(&mut self) {
        let devices = self.settings.devices.clone();
        engine::audio::set_preferred(engine::audio::Preferred {
            microphone: devices.microphone.clone(),
            speaker: devices.speaker.clone(),
        });
        self.send(Command::SetPreferredDevices(devices));
    }

    pub(crate) fn choose_device(&mut self, kind: &str, id: Option<String>, name: Option<String>) {
        let id = id.filter(|id| !id.is_empty());
        let (kind, command) = match kind {
            "microphone" => (DeviceKind::Microphone, Command::SetCallMicrophone(id.clone())),
            "speaker" => (DeviceKind::Speaker, Command::SetCallSpeaker(id.clone())),
            _ => (DeviceKind::Camera, Command::SetCallCameraDevice(id.clone())),
        };
        let mut devices = self.settings.devices.clone();
        devices.set(kind, id, name);
        self.change_setting("devices", serde_json::to_value(devices).unwrap_or_default());
        if self.call.is_some() {
            self.send(command);
        }
    }

    pub(crate) fn call_view(&self) -> Value {
        let Some(call) = &self.call else { return Value::Null };
        let outgoing = call.direction == CallDirection::Outgoing;
        let seconds = call.started.map(|started| started.elapsed().as_secs());
        let text = match call.phase {
            CallPhase::Placing | CallPhase::Dialing => tr("Calling…").into(),
            CallPhase::Ringing => tr("Ringing…").into(),
            CallPhase::Incoming => self.incoming_text(call),
            CallPhase::Connecting | CallPhase::Accepted => tr("Connecting…").into(),
            CallPhase::Active => match call.peer_audio {
                Some(PeerAudio::Stalled) => tr("Reconnecting…").into(),
                _ => seconds.map(util::call_duration).unwrap_or_default(),
            },
            CallPhase::Ended | CallPhase::Failed => match call.outcome {
                Some(CallStatus::Busy) => tr("Line busy"),
                Some(CallStatus::Declined) if outgoing => tr("Call declined"),
                Some(CallStatus::NoAnswer | CallStatus::Missed) if outgoing => tr("No answer"),
                Some(CallStatus::AnsweredElsewhere) => tr("Answered on another device"),
                Some(CallStatus::DeclinedElsewhere) => tr("Declined on another device"),
                Some(CallStatus::ConnectionLost) => tr("Connection lost"),
                Some(CallStatus::Failed) => tr("Could not connect"),
                _ => tr("Call ended"),
            }
            .into(),
        };
        let quiet = self.call_is_quiet(&call.chat);
        let tone = match call.phase {
            CallPhase::Ringing if outgoing => "ringback",
            CallPhase::Incoming if self.settings.ringtone && !quiet => "ringtone",
            _ => "",
        };
        let people: Vec<Value> = call
            .group
            .iter()
            .flat_map(|group| &group.participants)
            .map(|person| {
                let extras = &self.more.call;
                json!({
                    "id": person.id, "name": self.person(&person.id, None).trim_start_matches('~'),
                    "joined": person.joined, "video": person.video, "hand": extras.hands.contains(&person.id),
                    "muted": extras.muted.contains(&person.id), "screen": extras.screens.contains(&person.id),
                })
            })
            .collect();
        let reactions: Vec<Value> = self
            .more
            .call
            .reactions
            .iter()
            .map(|(id, emoji, _)| {
                let name = if id == "me" { tr("You").into() } else { self.person(id, None) };
                json!({ "id": id, "emoji": emoji, "name": name.trim_start_matches('~') })
            })
            .collect();
        let mut waiting = self.more.call.waiting.clone();
        if let Some(people) = waiting["people"].as_array_mut() {
            for person in people {
                let id = person.as_str().unwrap_or_default().to_owned();
                *person = json!({ "id": id, "name": self.person(&id, None) });
            }
        }
        let title = if call.group.as_ref().is_some_and(|group| group.link) {
            tr("Call link").into()
        } else {
            self.title_of(&call.chat)
        };
        let second = self.more.second.as_ref().map(|call| {
            json!({
                "chat": call.chat, "title": self.title_of(&call.chat), "text": self.incoming_text(call),
                "group": call.group.is_some(), "video": call.video,
            })
        });
        json!({
            "account": self.out.account, "accountName": self.out.label, "me": self.me,
            "second": second, "screen": self.more.call.screens.contains("me"),
            "chat": call.chat, "title": title, "text": text, "tone": tone, "quiet": quiet,
            "phase": format!("{:?}", call.phase).to_lowercase(),
            "live": call.phase.is_live(), "active": call.phase == CallPhase::Active,
            "incoming": call.phase == CallPhase::Incoming, "video": call.video,
            "muted": call.muted, "camera": call.camera_on, "speakerMuted": call.speaker_muted,
            "remoteVideo": call.remote_video, "videoRequested": call.video_requested,
            "group": call.group.is_some(), "people": people, "hand": self.more.call.hands.contains("me"),
            "reactions": reactions, "waiting": waiting, "outgoing": outgoing,
            "peerMuted": self.more.call.muted.contains(&call.chat), "peerScreen": self.more.call.screens.contains(&call.chat),
            "lost": call.lost_devices.iter().map(|device| device.name.as_str()).collect::<Vec<_>>(),
            "microphone": call.microphone, "speaker": call.speaker, "cameraDevice": call.camera,
            "disappearing": util::disappearing_value(locale(), 0),
        })
    }
}
