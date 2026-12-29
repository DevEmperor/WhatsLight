//! Voice messages: playing them one after the other, and recording.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use engine::audio::{Player, Recorder, SPEEDS, State};
use engine::backend::{Command, Waker};
use engine::model::{Content, Delivery, Message, ReplyTarget};
use serde_json::{Value, json};

use crate::app::App;
use crate::language::tr;
use crate::requests::Reply;

/// While something plays or records, the window hears about it this often.
const BEAT: Duration = Duration::from_millis(100);
/// Shorter recordings are a slip of the finger.
const SHORTEST: usize = 48_000 / 2;

/// So many bars show how loud a recording is.
const BARS: usize = 120;
/// The player knows what is recorded so far under this name.
const DRAFT: &str = "recording";

/// The same for the test of microphone and speaker.
const TEST: &str = "test";
/// So long the test listens before it plays back what it heard.
const TEST_TIME: Duration = Duration::from_secs(4);

/// Somebody tries the microphone or the speaker in the settings.
struct Test {
    microphone: bool,
    /// Gone as soon as the test plays
    recorder: Option<Recorder>,
    file: Option<PathBuf>,
}

impl Drop for Test {
    fn drop(&mut self) {
        if let Some(file) = &self.file {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// Three rising notes that fade out.
fn chime() -> Vec<f32> {
    let rate = engine::voice::RATE as f32;
    let mut samples = Vec::new();
    for pitch in [523.25_f32, 659.25, 783.99] {
        samples.extend((0..(rate * 0.35) as u32).map(|n| {
            let t = n as f32 / rate;
            0.25 * (t * pitch * std::f32::consts::TAU).sin() * (t * 60.0).min(1.0) * (-t * 7.0).exp()
        }));
    }
    samples.extend(std::iter::repeat_n(0.0, (rate * 0.2) as usize));
    samples
}

/// A voice message in the making. While it is paused there is no recorder, and it can be listened to.
struct Take {
    chat: String,
    recorder: Option<Recorder>,
    /// What was recorded before the last pause
    samples: Vec<f32>,
    levels: Vec<f32>,
    /// The part so far as a file, for listening
    file: Option<PathBuf>,
}

impl Take {
    fn seconds(&self) -> u64 {
        let now = self.recorder.as_ref().map_or(Duration::ZERO, Recorder::elapsed);
        (now + Duration::from_secs_f64(self.samples.len() as f64 / f64::from(engine::voice::RATE))).as_secs()
    }

    /// Lets the microphone go and keeps what was said.
    fn stop(&mut self) -> Result<(), String> {
        if let Some(recorder) = self.recorder.take() {
            self.levels.extend(recorder.levels());
            self.samples.extend(recorder.finish()?);
        }
        Ok(())
    }
}

impl Drop for Take {
    fn drop(&mut self) {
        if let Some(file) = &self.file {
            let _ = std::fs::remove_file(file);
        }
    }
}

pub(crate) struct Voice {
    player: Player,
    waker: Waker,
    speed: f32,
    /// The message in the player, or waited for
    current: Option<String>,
    /// Plays as soon as its file is here
    wanted: Option<String>,
    told: HashSet<String>,
    take: Option<Take>,
    /// A recording that could not be sent
    kept: Option<Vec<f32>>,
    test: Option<Test>,
}

impl Voice {
    pub fn new(waker: Waker, speed: f32) -> Self {
        let mut player = Player::new(waker.clone());
        let speed = player.set_speed(speed);
        Self { player, waker, speed, current: None, wanted: None, told: HashSet::new(), take: None, kept: None, test: None }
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
        let recording = self.take.as_ref().is_some_and(|take| take.recorder.is_some());
        (recording || self.test.is_some() || self.player.is_playing()).then_some(BEAT)
    }
}

impl App {
    /// The chat of a message if its voice messages have a speed of their own.
    fn chat_with_speed(&self, message: &str) -> Option<String> {
        let chat = &self.find(message)?.chat;
        self.settings.voice_speeds.contains_key(chat).then(|| chat.clone())
    }

    /// 1×, 1.5×, 2× and again from the start, for this chat if it has its own speed, or for all of them.
    pub(crate) fn next_speed(&mut self, by: i32) {
        let now = self.voice.speed();
        let speed = match by.signum() {
            0 => Some(engine::audio::next_cycled_speed(now)),
            1 => SPEEDS.into_iter().find(|&speed| speed > now),
            _ => SPEEDS.into_iter().rev().find(|&speed| speed < now),
        };
        let Some(speed) = speed else { return };
        self.voice.set_speed(speed);
        match self.voice.current.clone().and_then(|message| self.chat_with_speed(&message)) {
            Some(chat) => {
                let mut speeds = self.settings.voice_speeds.clone();
                speeds.insert(chat, speed);
                self.change_setting("voice_speeds", json!(speeds));
            }
            None => self.change_setting("voice_speed", json!(speed)),
        }
    }

    pub(crate) fn play(&mut self, message: &str) {
        let chat = self.chat_with_speed(message);
        let speed = chat.map_or(self.settings.voice_speed, |chat| self.settings.voice_speeds[&chat]);
        if speed != self.voice.speed() {
            self.voice.set_speed(speed);
        }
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

    pub(crate) fn voice_arrived(&mut self, message: &str) {
        if self.voice.wanted.as_deref() == Some(message) {
            self.play(message);
        }
    }

    /// The file of a message that should have been played cannot be had.
    pub(crate) fn voice_lost(&mut self, message: &str) {
        if self.voice.wanted.as_deref() == Some(message) {
            self.voice.wanted = None;
            self.voice.current = None;
            self.changes.side = true;
        }
    }

    /// The sender sees that we listened to it, once.
    fn tell_played(&mut self, id: &str) {
        let Some(message) = self.find(id) else { return };
        if message.from_me || message.status == Delivery::Played || self.is_shown_deleted(message) {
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
        let receipts = self.may_tell_played(&chat);
        self.send(Command::MarkPlayed { chat, message: id.to_owned(), sender, receipts });
    }

    /// The next voice message of somebody else that nobody listened to yet, if nothing else is in between.
    fn next_voice(&self, finished: &str) -> Option<String> {
        let chat = self.find(finished)?.chat.clone();
        self.pane_of(&chat)?;
        let messages = &self.conversations.get(&chat)?.messages;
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
        self.tick_test();
        if let Some(finished) = self.voice.player.take_finished() {
            if finished == TEST {
                self.voice.test = None;
            }
            self.voice.current = None;
            self.changes.side = true;
            if let Some(next) = self.next_voice(&finished) {
                self.play(&next);
            }
        }
        if let Some(take) = &mut self.voice.take
            && let Some(failure) = take.recorder.as_ref().and_then(Recorder::failure)
        {
            take.recorder = None;
            // What was said before a pause is still there
            if take.samples.is_empty() {
                self.voice.take = None;
            }
            self.changes.side = true;
            self.fail(failure);
        }
        self.changes.side |= self.voice.pause().is_some();
    }

    /// Listens for a moment and plays back what it heard, or only plays some notes.
    pub(crate) fn test_sound(&mut self, microphone: bool) {
        if self.voice.take.is_some() {
            return self.toast(tr("Finish your recording first"));
        }
        if self.call.is_some() {
            return self.toast(tr("Not possible during a call"));
        }
        self.voice.stop();
        self.changes.side = true;
        let recorder = microphone.then(|| self.recorder());
        self.voice.test = Some(Test { microphone, recorder, file: None });
        if !microphone {
            self.play_test(&chime());
        }
    }

    pub(crate) fn stop_test(&mut self) {
        if self.voice.test.take().is_some() {
            self.voice.player.stop();
            self.changes.side = true;
        }
    }

    fn play_test(&mut self, samples: &[f32]) {
        let folder = self.dirs.media_cache_dir();
        let file = folder.join(format!("test-{}.ogg", std::process::id()));
        let written = engine::voice::encode(samples).and_then(|sound| {
            std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, sound)).map_err(|error| error.to_string())
        });
        let played = written.and_then(|()| {
            if let Some(test) = &mut self.voice.test {
                test.file = Some(file.clone());
            }
            self.voice.player.toggle(TEST, &file)
        });
        if let Err(error) = played {
            self.voice.test = None;
            self.fail(error);
        }
    }

    fn tick_test(&mut self) {
        let Some(test) = &self.voice.test else { return };
        self.changes.side = true;
        let Some(recorder) = &test.recorder else {
            // Something else plays now
            if matches!(self.voice.player.status(TEST).state, State::Idle) {
                self.voice.test = None;
            }
            return;
        };
        if let Some(failure) = recorder.failure() {
            self.voice.test = None;
            return self.fail(failure);
        }
        if recorder.elapsed() < TEST_TIME {
            return;
        }
        let Some(recorder) = self.voice.test.as_mut().and_then(|test| test.recorder.take()) else { return };
        match recorder.finish() {
            // As loud as a voice message of it would be
            Ok(mut samples) => {
                engine::voice::normalize(&mut samples);
                self.play_test(&samples);
            }
            Err(error) => {
                self.voice.test = None;
                self.fail(error);
            }
        }
    }

    /// Records for a chat, or for a status update with "status".
    pub(crate) fn record(&mut self, chat: String) {
        self.voice.test = None;
        self.voice.player.stop();
        self.voice.current = None;
        let recorder = Some(self.recorder());
        self.voice.take = Some(Take { chat, recorder, samples: Vec::new(), levels: Vec::new(), file: None });
        self.changes.side = true;
    }

    fn recorder(&self) -> Recorder {
        let waker = self.voice.waker.clone();
        if self.demo.is_some() { Recorder::simulated(waker) } else { Recorder::start(waker) }
    }

    /// Pauses a recording, or goes on with it.
    pub(crate) fn pause_recording(&mut self) {
        self.voice.player.stop();
        let recorder = self.recorder();
        let Some(take) = &mut self.voice.take else { return };
        self.changes.side = true;
        if take.recorder.is_none() {
            take.recorder = Some(recorder);
            if let Some(file) = take.file.take() {
                let _ = std::fs::remove_file(file);
            }
        } else if let Err(error) = take.stop() {
            self.voice.take = None;
            self.fail(error);
        }
    }

    /// Plays what is recorded so far, or stops it. `to` jumps to a part of it.
    pub(crate) fn hear_recording(&mut self, to: Option<f32>) {
        let folder = self.dirs.media_cache_dir();
        let Some(take) = self.voice.take.as_mut().filter(|take| take.recorder.is_none()) else { return };
        let file = match &take.file {
            Some(file) => file.clone(),
            None => {
                let written = std::fs::create_dir_all(&folder).map_err(|error| error.to_string()).and_then(|()| {
                    let mut samples = take.samples.clone();
                    engine::voice::normalize(&mut samples);
                    let file = folder.join(format!("recording-{}.ogg", std::process::id()));
                    std::fs::write(&file, engine::voice::encode(&samples)?).map_err(|error| error.to_string())?;
                    Ok(file)
                });
                match written {
                    Ok(file) => take.file.insert(file).clone(),
                    Err(error) => return self.fail(error),
                }
            }
        };
        self.voice.current = None;
        let done = match to {
            Some(to) => self.voice.player.seek(DRAFT, &file, to.clamp(0.0, 1.0)),
            None => self.voice.player.toggle(DRAFT, &file),
        };
        if let Err(error) = done {
            self.fail(error);
        }
        self.changes.side = true;
    }

    pub(crate) fn cancel_recording(&mut self) {
        if self.voice.take.take().is_some() {
            self.voice.player.stop();
        }
        self.voice.kept = None;
        self.changes.side = true;
    }

    pub(crate) fn send_recording(&mut self, reply: Option<Reply>, once: bool, background: u32) {
        self.changes.side = true;
        let (chat, samples) = match (self.voice.take.take(), self.voice.kept.take()) {
            (Some(mut take), _) => {
                self.voice.player.stop();
                if let Err(error) = take.stop() {
                    return self.fail(error);
                }
                (std::mem::take(&mut take.chat), std::mem::take(&mut take.samples))
            }
            (None, Some(samples)) => match self.open_chat.clone() {
                Some(chat) => (chat, samples),
                None => return,
            },
            (None, None) => return,
        };
        if samples.len() < SHORTEST {
            return self.toast(tr("The recording is too short"));
        }
        if chat == "status" {
            return self.send_spoken_status(&samples, background);
        }
        let quoting = reply.map(|reply| ReplyTarget { id: reply.id, chat: reply.chat });
        self.send_out(&chat.clone(), Command::SendVoice { chat, samples, view_once: once, quoting });
    }

    /// The engine takes a status update from a file.
    fn send_spoken_status(&mut self, samples: &[f32], background: u32) {
        let folder = self.dirs.media_cache_dir();
        let path = folder.join(format!("status-recording-{}.ogg", std::process::id()));
        let written = engine::voice::encode(samples).and_then(|sound| {
            std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, sound)).map_err(|error| error.to_string())
        });
        match written {
            Ok(()) => self.ask(engine::more::Ask::StatusVoice { attempt: 0, path, background }),
            Err(error) => self.fail(error),
        }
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
                "title": found.map(|found| if found.from_me { tr("You").into() } else {
                    self.person(&found.sender, found.sender_name.as_deref())
                }),
            })
        });
        let recording = voice.take.as_ref().map(|take| {
            let mut levels = take.levels.clone();
            levels.extend(take.recorder.iter().flat_map(Recorder::levels));
            let bar = |level: f32| (level.clamp(0.0, 1.0) * 100.0) as u8;
            let paused = take.recorder.is_none();
            // While listening the whole take is one picture, while recording only its end is seen
            let levels: Vec<u8> = if paused && levels.len() > BARS {
                levels.chunks(levels.len().div_ceil(BARS)).map(|part| bar(part.iter().copied().fold(0.0, f32::max))).collect()
            } else {
                levels[levels.len().saturating_sub(BARS)..].iter().copied().map(bar).collect()
            };
            let status = voice.player.status(DRAFT);
            let total = status.total.as_secs_f64();
            json!({
                "chat": take.chat, "seconds": take.seconds(), "levels": levels, "paused": paused,
                "ready": take.recorder.as_ref().is_none_or(Recorder::listening),
                "playing": paused && matches!(status.state, State::Playing | State::Loading),
                "heard": if paused && total > 0.0 { status.position.as_secs_f64() / total } else { 0.0 },
            })
        });
        let test = voice.test.as_ref().map(|test| {
            let level = test.recorder.as_ref().and_then(|recorder| recorder.levels().last().copied());
            json!({
                "microphone": test.microphone, "listening": test.recorder.is_some(),
                "level": level.unwrap_or_default().clamp(0.0, 1.0),
            })
        });
        json!({
            "speed": voice.speed, "playing": playing, "recording": recording, "kept": voice.kept.is_some(), "test": test,
        })
    }
}
