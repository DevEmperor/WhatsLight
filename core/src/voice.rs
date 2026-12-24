//! Voice messages: playing them one after the other, and recording.

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use engine::audio::{Player, Recorder, State};
use engine::backend::{Command, Waker};
use engine::model::{Content, Delivery, Message, ReplyTarget};
use serde_json::{Value, json};

use crate::app::App;
use crate::requests::Reply;

/// While something plays or records, the window hears about it this often.
const BEAT: Duration = Duration::from_millis(100);
/// Shorter recordings are a slip of the finger.
const SHORTEST: usize = 48_000 / 2;

pub(crate) struct Voice {
    player: Player,
    waker: Waker,
    speed: f32,
    /// The message in the player, or waited for
    current: Option<String>,
    /// Plays as soon as its file is here
    wanted: Option<String>,
    told: HashSet<String>,
    recorder: Option<(String, Recorder)>,
    /// A recording that could not be sent
    kept: Option<Vec<f32>>,
}

impl Voice {
    pub fn new(waker: Waker, speed: f32) -> Self {
        let mut player = Player::new(waker.clone());
        let speed = player.set_speed(speed);
        Self { player, waker, speed, current: None, wanted: None, told: HashSet::new(), recorder: None, kept: None }
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = self.player.set_speed(speed);
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.current = None;
        self.wanted = None;
    }

    pub fn keep(&mut self, samples: Vec<f32>) {
        self.kept = Some(samples);
    }

    pub fn pause(&self) -> Option<Duration> {
        (self.recorder.is_some() || self.player.is_playing()).then_some(BEAT)
    }
}

impl App {
    pub(crate) fn play(&mut self, message: &str) {
        let Some((_, path)) = self.file_of(message).filter(|(_, path)| path.exists()) else {
            self.voice.wanted = Some(message.to_owned());
            self.voice.current = Some(message.to_owned());
            self.changes.side = true;
            return self.download(message, true);
        };
        self.voice.wanted = None;
        self.voice.current = Some(message.to_owned());
        if let Err(error) = self.voice.player.toggle(message, &path) {
            self.fail(error);
        }
        self.tell_played(message);
        self.changes.side = true;
    }

    pub(crate) fn seek(&mut self, message: &str, to: f32) {
        let Some((_, path)) = self.file_of(message).filter(|(_, path)| path.exists()) else { return };
        self.voice.current = Some(message.to_owned());
        if let Err(error) = self.voice.player.seek(message, &path, to.clamp(0.0, 1.0)) {
            self.fail(error);
        }
        self.changes.side = true;
    }

    pub(crate) fn voice_arrived(&mut self, message: &str, _path: &Path) {
        if self.voice.wanted.as_deref() == Some(message) {
            self.play(message);
        }
    }

    /// The sender sees that we listened to it, once.
    fn tell_played(&mut self, id: &str) {
        let Some(message) = self.find(id) else { return };
        if message.from_me || message.status == Delivery::Played {
            return;
        }
        let (chat, sender) = (message.chat.clone(), message.sender.clone());
        if !self.voice.told.insert(id.to_owned()) {
            return;
        }
        if let Some(message) = self.conversations.get_mut(&chat).and_then(|known| known.get_mut(id)) {
            message.status = Delivery::Played;
        }
        self.timeline_changed = true;
        self.send(Command::MarkPlayed { chat, message: id.to_owned(), sender, receipts: true });
    }

    /// The next voice message of somebody else that nobody listened to yet, if nothing else is in between.
    fn next_voice(&self, finished: &str) -> Option<String> {
        let chat = self.open_chat.as_ref()?;
        let messages = &self.conversations.get(chat)?.messages;
        let position = messages.iter().position(|message| message.id == finished)?;
        messages[position + 1..]
            .iter()
            .take_while(|message| matches!(message.content, Content::Audio { voice_note: true, .. }))
            .find(|message: &&Message| {
                !message.from_me && message.status != Delivery::Played && !self.voice.told.contains(&message.id)
            })
            .map(|message| message.id.clone())
    }

    pub(crate) fn tick_voice(&mut self) {
        if let Err(error) = self.voice.player.poll() {
            self.voice.current = None;
            self.changes.side = true;
            self.fail(error);
        }
        if let Some(finished) = self.voice.player.take_finished() {
            self.voice.current = None;
            self.changes.side = true;
            if let Some(next) = self.next_voice(&finished) {
                self.play(&next);
            }
        }
        let failure = self.voice.recorder.as_ref().and_then(|(_, recorder)| recorder.failure());
        if let Some(failure) = failure {
            self.voice.recorder = None;
            self.changes.side = true;
            self.fail(failure);
        }
        self.changes.side |= self.voice.pause().is_some();
    }

    pub(crate) fn record(&mut self) {
        let Some(chat) = self.open_chat.clone() else { return };
        self.voice.player.stop();
        self.voice.current = None;
        self.voice.recorder = Some((chat, Recorder::start(self.voice.waker.clone())));
        self.changes.side = true;
    }

    pub(crate) fn cancel_recording(&mut self) {
        self.voice.recorder = None;
        self.voice.kept = None;
        self.changes.side = true;
    }

    pub(crate) fn send_recording(&mut self, reply: Option<Reply>) {
        self.changes.side = true;
        let (chat, samples) = match (self.voice.recorder.take(), self.voice.kept.take()) {
            (Some((chat, recorder)), _) => match recorder.finish() {
                Ok(samples) => (chat, samples),
                Err(error) => return self.fail(error),
            },
            (None, Some(samples)) => match self.open_chat.clone() {
                Some(chat) => (chat, samples),
                None => return,
            },
            (None, None) => return,
        };
        if samples.len() < SHORTEST {
            return self.toast("The recording is too short");
        }
        let quoting = reply.map(|reply| ReplyTarget { id: reply.id, chat: reply.chat });
        self.send(Command::SendVoice { chat, samples, quoting });
    }

    pub(crate) fn voice_view(&self) -> Value {
        let voice = &self.voice;
        let playing = voice.current.as_deref().map(|message| {
            let status = voice.player.status(message);
            let state = match status.state {
                _ if voice.wanted.is_some() => "loading",
                State::Idle => "idle",
                State::Loading => "loading",
                State::Playing => "playing",
                State::Paused => "paused",
            };
            let found = self.find(message);
            json!({
                "message": message, "state": state,
                "position": status.position.as_millis() as u64, "total": status.total.as_millis() as u64,
                "chat": found.map(|found| &found.chat),
                "title": found.map(|found| if found.from_me { "You".into() } else {
                    self.person(&found.sender, found.sender_name.as_deref())
                }),
            })
        });
        let recording = voice.recorder.as_ref().map(|(chat, recorder)| {
            let levels = recorder.levels();
            let newest = levels.len().saturating_sub(120);
            let levels: Vec<u8> = levels[newest..].iter().map(|level| (level.clamp(0.0, 1.0) * 100.0) as u8).collect();
            json!({ "chat": chat, "seconds": recorder.elapsed().as_secs(), "ready": recorder.listening(), "levels": levels })
        });
        json!({ "speed": voice.speed, "playing": playing, "recording": recording, "kept": voice.kept.is_some() })
    }
}
