//! Voice messages as text. The model is downloaded only when the user asks for it, and a helper program runs it, see
//! `ai/`. Everything happens on this computer.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use engine::backend::Command;
use engine::model::Content;
use engine::more::Spoken;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Input;
use crate::app::App;
use crate::language::{say, tr};

/// How long a model takes for a second of sound, until it was measured here
const PACE: f32 = 0.04;
const RATE: usize = 16_000;
/// Longer recordings are cut here
const LONGEST: Duration = Duration::from_secs(90 * 60);
/// What the helper calls it, all other devices are graphics cards
const PROCESSOR: &str = "cpu";

pub(crate) struct Model {
    pub id: &'static str,
    name: &'static str,
    /// So many European languages it knows
    languages: u32,
    /// Ends with a slash and names one state of the repository, so the file stays the one with this sum
    source: &'static str,
    file: &'static str,
    /// The folder of the repository in the store that Handy and others share, see [`stores`]
    shared: &'static str,
    size: u64,
    sha256: &'static str,
}

/// The first one is used until somebody chooses another
pub(crate) static MODELS: [Model; 1] = [Model {
    id: "parakeet-ultra",
    name: "Parakeet Ultra",
    languages: 25,
    source: "https://huggingface.co/handy-computer/parakeet-ultra-gguf/resolve/a1539be1b849ea7463b88343e5277b373d0c4ea9/",
    file: "parakeet-ultra-Q8_0.gguf",
    shared: "models--handy-computer--parakeet-ultra-gguf",
    size: 740_363_168,
    sha256: "007a59761e9258779f189df396b50d12b83bb5b79e66df4b955c230d2f2a0a59",
}];

/// Folders of models that versions before 0.5 downloaded and nothing reads any more
const RETIRED: [&str; 2] = ["cohere-transcribe-2-nano", "fluid-speech-pro"];

impl Model {
    fn whole(&self, path: PathBuf) -> Option<PathBuf> {
        path.metadata().is_ok_and(|found| found.len() == self.size).then_some(path)
    }

    /// The file WhatsLight downloaded itself.
    fn own(&self, folder: &Path) -> Option<PathBuf> {
        self.whole(folder.join(self.id).join(self.file))
    }

    /// The same file, downloaded by the dictation program Handy. It is only read.
    fn of_handy(&self, stores: &[PathBuf]) -> Option<PathBuf> {
        stores
            .iter()
            .filter_map(|store| std::fs::read_dir(store.join(self.shared).join("snapshots")).ok())
            .flat_map(|states| states.flatten())
            .find_map(|state| self.whole(state.path().join(self.file)))
    }
}

/// Where programs keep what they load from Hugging Face, so they do not load it twice. The variables are the ones of its
/// own tools.
fn stores() -> Vec<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    if let Some(store) = folder("HF_HUB_CACHE") {
        return vec![store];
    }
    if let Some(home) = folder("HF_HOME") {
        return vec![home.join("hub")];
    }
    let caches = [folder("XDG_CACHE_HOME"), folder("HOME").map(|home| home.join(".cache"))];
    let mut stores: Vec<PathBuf> = caches.into_iter().flatten().map(|cache| cache.join("huggingface/hub")).collect();
    stores.dedup();
    stores
}

/// What the threads of this module tell the core.
pub(crate) enum News {
    Loading { model: &'static str, bytes: u64 },
    Loaded { model: &'static str, result: Result<(), String> },
    /// The graphics cards a model could run on
    Cards(Value),
    Heard { run: u64, line: String },
    Ended { run: u64 },
}

struct Download {
    model: &'static Model,
    bytes: u64,
    cancel: Arc<AtomicBool>,
}

struct Waiting {
    chat: String,
    message: String,
    automatic: bool,
    /// Missing until the file is downloaded
    file: Option<PathBuf>,
}

struct Helper {
    run: u64,
    child: Child,
    /// Id and file of the next voice message. Closing it ends the helper.
    messages: Sender<(String, PathBuf)>,
    ready: bool,
    /// The model and what it runs on
    set_up: (&'static str, String),
}

/// The part of a message the model listens to. It tells nothing before it is through, so the window moves the bar from
/// `from` to `to` in the time the parts before took.
struct Work {
    from: f32,
    to: f32,
    /// Of sound
    seconds: f32,
    since: Instant,
    /// The same moment for the window, in milliseconds since 1970
    clock: u64,
    expected: Duration,
}

impl Work {
    fn new((from, to): (f32, f32), seconds: f32, pace: f32) -> Self {
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let expected = Duration::from_secs_f32((seconds * pace).clamp(0.2, 3600.0));
        Self { from, to, seconds, since: Instant::now(), clock: clock.as_millis() as u64, expected }
    }
}

/// What goes on for whichever account is shown.
pub(crate) struct Passed {
    download: Option<Download>,
    pretended: Vec<&'static str>,
}

/// Where the threads of one account send their news.
#[derive(Clone)]
struct Teller {
    account: Arc<str>,
    inputs: Sender<Input>,
}

impl Teller {
    /// Whether anybody still listens.
    fn tell(&self, news: News) -> bool {
        self.inputs.send(Input::Speech(self.account.clone(), news)).is_ok()
    }
}

pub(crate) struct Speech {
    folder: PathBuf,
    program: Option<PathBuf>,
    teller: Teller,
    download: Option<Download>,
    helper: Option<Helper>,
    runs: u64,
    /// The first one is being worked on
    waiting: VecDeque<Waiting>,
    /// Missing while the model is loaded
    work: Option<Work>,
    /// Since when the helper has nothing to do
    idle: Option<Instant>,
    /// Models the demo only claims to have
    pretended: Vec<&'static str>,
    /// Folders in which Handy may have a model
    stores: Vec<PathBuf>,
    /// As the helper tells them, missing until somebody opens the settings
    cards: Value,
    /// A graphics card made the helper crash, so the processor does it until WhatsLight starts again
    careful: bool,
}

impl Speech {
    /// `state` is the folder of all accounts, they share the models.
    pub fn new(state: &Path, account: &str, inputs: Sender<Input>) -> Self {
        let folder = state.join("speech");
        for old in RETIRED {
            let _ = std::fs::remove_dir_all(folder.join(old));
        }
        Self {
            folder,
            stores: stores(),
            cards: Value::Null,
            careful: false,
            program: program(),
            teller: Teller { account: account.into(), inputs },
            download: None,
            helper: None,
            runs: 0,
            waiting: VecDeque::new(),
            work: None,
            idle: None,
            pretended: Vec::new(),
        }
    }

    /// Whether news belong here. `own` are those from the threads of this account.
    pub fn is_for(&self, news: &News, own: bool) -> bool {
        match news {
            News::Loading { model, .. } | News::Loaded { model, .. } => {
                self.download.as_ref().is_some_and(|download| download.model.id == *model)
            }
            News::Cards(_) | News::Heard { .. } | News::Ended { .. } => own,
        }
    }

    /// Leaves the running download to the account that is shown from now on.
    pub fn pass_on(&mut self) -> Passed {
        if self.download.is_some() {
            self.waiting.clear();
        }
        Passed { download: self.download.take(), pretended: self.pretended.clone() }
    }

    pub fn take_over(&mut self, passed: Passed) {
        self.download = passed.download;
        self.pretended = passed.pretended;
    }

    fn owns(&self, model: &Model) -> bool {
        self.pretended.contains(&model.id) || model.own(&self.folder).is_some()
    }

    fn has(&self, model: &Model) -> bool {
        self.owns(model) || model.of_handy(&self.stores).is_some()
    }

    fn file(&self, model: &Model) -> Option<PathBuf> {
        model.own(&self.folder).or_else(|| model.of_handy(&self.stores))
    }

    /// How far a message is, if it waits or is worked on.
    pub fn progress(&self, message: &str) -> Option<Value> {
        let at = self.waiting.iter().position(|waiting| waiting.message == message)?;
        Some(match &self.work {
            _ if self.waiting[at].file.is_none() => json!({ "stage": "file" }),
            _ if at > 0 => json!({ "stage": "waiting" }),
            None => json!({ "stage": "model" }),
            Some(work) => json!({
                "stage": "listening", "from": work.from, "to": work.to,
                "since": work.clock, "expected": work.expected.as_millis() as u64,
            }),
        })
    }

    /// Until the helper goes, which rests for `rest` before.
    pub fn pause(&self, rest: Option<Duration>) -> Option<Duration> {
        Some(rest?.saturating_sub(self.idle?.elapsed()))
    }

    fn start(&mut self, file: &Path, set_up: (&'static str, String)) -> std::io::Result<()> {
        let program = self.program.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        let cores = std::thread::available_parallelism().map_or(4, usize::from);
        let mut child = engine::tools::with_large_pages(&mut std::process::Command::new("nice"))
            .arg("-n5")
            .arg(program)
            .arg(file)
            .arg(&set_up.1)
            .arg((cores / 2).clamp(2, 6).to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(std::io::ErrorKind::BrokenPipe.into());
        };
        self.runs += 1;
        let run = self.runs;
        let (messages, received) = std::sync::mpsc::channel::<(String, PathBuf)>();
        let teller = self.teller.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if !teller.tell(News::Heard { run, line }) {
                    return;
                }
            }
            teller.tell(News::Ended { run });
        });
        let teller = self.teller.clone();
        std::thread::spawn(move || {
            let mut input = input;
            for (id, path) in received {
                match sound_of(&path) {
                    Ok(samples) => {
                        if hand_over(&mut input, &id, &samples).is_err() {
                            return;
                        }
                    }
                    Err(error) => {
                        let line = json!({ "id": id, "error": error }).to_string();
                        teller.tell(News::Heard { run, line });
                    }
                }
            }
        });
        self.helper = Some(Helper { run, child, messages, ready: false, set_up });
        self.idle = Some(Instant::now());
        Ok(())
    }

    fn stop(&mut self) {
        self.idle = None;
        self.work = None;
        if let Some(mut helper) = self.helper.take() {
            drop(helper.messages);
            let _ = helper.child.kill();
            let _ = helper.child.wait();
        }
    }
}

impl Drop for Speech {
    fn drop(&mut self) {
        if let Some(download) = &self.download {
            download.cancel.store(true, Ordering::Relaxed);
        }
        self.stop();
    }
}

/// The helper has a folder of its own with its libraries, next to the app while developing.
fn program() -> Option<PathBuf> {
    engine::tools::own("whatslight-ai").or_else(|| {
        let own = std::env::current_exe().ok()?;
        let folder = own.parent()?;
        ["ai/whatslight-ai", "../lib/whatslight/whatslight-ai"].map(|path| folder.join(path)).into_iter().find(|path| path.is_file())
    })
}

impl App {
    fn model(&self) -> &'static Model {
        MODELS.iter().find(|model| model.id == self.settings.speech_model).unwrap_or(&MODELS[0])
    }

    /// What the model runs on, in the words of the helper.
    fn speech_device(&self) -> String {
        match self.settings.speech_device.as_str() {
            _ if self.speech.careful => PROCESSOR.into(),
            "" => "auto".into(),
            chosen => chosen.into(),
        }
    }

    pub(crate) fn speech_view(&self) -> Value {
        let model = self.model();
        json!({
            "available": self.speech.program.is_some() || self.demo.is_some(),
            "ready": self.speech.has(model),
            "model": model.id,
            "models": MODELS.iter().map(|model| {
                let loading = self.speech.download.as_ref().filter(|download| download.model.id == model.id);
                json!({
                    "id": model.id, "name": model.name,
                    "text": say!("Recognizes {number} European languages by itself", number = model.languages),
                    "size": crate::numbers::size(model.size),
                    "own": self.speech.owns(model),
                    "handy": model.of_handy(&self.speech.stores).is_some(),
                    "percent": loading.map(|download| download.bytes * 100 / model.size.max(1)),
                })
            }).collect::<Vec<_>>(),
            "cards": self.speech.cards,
            "kept": self.transcripts.len(),
        })
    }

    /// Asks the helper for the graphics cards. That loads their drivers, so it waits until somebody wants to see them.
    pub(crate) fn find_cards(&mut self) {
        if self.demo.is_some() {
            self.speech.cards = json!([{ "id": "0000:01:00.0", "name": "NVIDIA GeForce RTX 4070" }, { "id": "0000:04:00.0", "name": "AMD Radeon 780M Graphics" }]);
            self.changes.side = true;
            return;
        }
        let Some(program) = self.speech.program.clone() else { return };
        let teller = self.speech.teller.clone();
        std::thread::spawn(move || {
            let answer = std::process::Command::new(program).arg("cards").stdin(Stdio::null()).stderr(Stdio::null()).output();
            let cards = answer.ok().and_then(|answer| serde_json::from_slice(&answer.stdout).ok()).unwrap_or(json!([]));
            teller.tell(News::Cards(cards));
        });
    }

    /// Somebody chose what the model runs on.
    pub(crate) fn speech_device_changed(&mut self) {
        self.speech.careful = false;
    }

    /// What a bubble shows of a transcript, or of the work on it.
    pub(crate) fn spoken_view(&self, message: &str) -> Option<Value> {
        match self.transcripts.get(message) {
            Some(spoken) => Some(json!({ "transcript": spoken.text, "times": spoken.times })),
            None => self.speech.progress(message).map(|progress| json!({ "transcribing": progress })),
        }
    }

    /// How long the model stays in memory after a message. It takes several hundred megabytes, but loading it again
    /// takes seconds.
    pub(crate) fn speech_rest(&self) -> Option<Duration> {
        let minutes = u64::try_from(self.settings.speech_unload).ok()?;
        Some(Duration::from_secs(minutes * 60))
    }

    /// Turns what is said in a voice message, a recording or a video into text, or continues where a missing file or
    /// model stopped it.
    pub(crate) fn transcribe(&mut self, id: &str, automatic: bool) {
        let Some(message) = self.find(id) else { return };
        let speaks = matches!(message.content, Content::Audio { .. } | Content::Video { gif: false, .. });
        if !speaks || self.speech.progress(id).is_some() {
            return;
        }
        let Some(media) = message.content.media() else { return };
        let file = media.path.clone().filter(|path| path.exists());
        // Only a click can ask for a model or override the automatic download settings.
        if automatic
            && (self.transcripts.contains_key(id)
                || self.demo.is_none() && self.speech.program.is_none()
                || !self.speech.has(self.model())
                || file.is_none() && (!self.settings.auto_audio || !media.is_within_download_limit()))
        {
            return;
        }
        let chat = message.chat.clone();
        let missing = file.is_none();
        self.speech.waiting.push_back(Waiting { chat, message: id.to_owned(), automatic, file });
        self.timeline_changed = true;
        if missing && self.demo.is_none() {
            self.download(id, !automatic);
        }
        self.continue_speech();
    }

    pub(crate) fn stop_automatic_transcriptions(&mut self) {
        self.cancel_transcriptions(|one| one.automatic);
    }

    pub(crate) fn stop_transcribing(&mut self, id: &str) {
        self.cancel_transcriptions(|one| one.message == id);
    }

    /// The helper cannot stop in the middle, so it starts anew if its message was cancelled.
    fn cancel_transcriptions(&mut self, cancel: impl Fn(&Waiting) -> bool) {
        let queue = &self.speech.waiting;
        let before = queue.len();
        if let Some(first) = queue.front().filter(|one| cancel(one)) {
            if let Some(demo) = &mut self.demo {
                demo.stop_transcribing(&first.message);
            }
            if self.speech.idle.is_none() {
                self.speech.stop();
            }
        }
        self.speech.waiting.retain(|one| !cancel(one));
        if self.speech.waiting.len() != before {
            self.timeline_changed = true;
            self.continue_speech();
        }
    }

    /// The file of a voice message is there now, or cannot be had.
    pub(crate) fn speech_file(&mut self, message: &str, file: Result<&Path, &String>) {
        let Some(at) = self.speech.waiting.iter().position(|waiting| waiting.message == message) else { return };
        match file {
            Ok(file) => self.speech.waiting[at].file = Some(file.to_owned()),
            Err(why) => {
                let automatic = self.speech.waiting[at].automatic;
                self.speech.waiting.remove(at);
                self.timeline_changed = true;
                if !automatic {
                    self.fail(why.clone());
                }
            }
        }
        self.continue_speech();
    }

    /// Starts the next message, if model, file and helper are there.
    pub(crate) fn continue_speech(&mut self) {
        let model = self.model();
        if !self.speech.has(model) {
            return;
        }
        // A missing file in another chat must not hold up a message that is ready.
        let queue = &mut self.speech.waiting;
        if self.demo.is_none()
            && queue.front().is_some_and(|one| one.automatic && one.file.is_none())
            && let Some(at) = queue.iter().position(|one| one.file.is_some())
        {
            queue.swap(0, at);
        }
        let Some(waiting) = queue.front() else { return };
        if let Some(demo) = &mut self.demo {
            if self.speech.work.is_some() {
                return;
            }
            demo.transcribe(&waiting.message);
            self.speech.work = Some(Work::new((0.0, 1.0), 2.0, 1.0));
            self.timeline_changed = true;
            return;
        }
        let Some(file) = waiting.file.clone() else { return };
        let message = waiting.message.clone();
        let set_up = (model.id, self.speech_device());
        if self.speech.helper.as_ref().is_some_and(|helper| helper.set_up != set_up) {
            self.speech.stop();
        }
        if self.speech.helper.is_none()
            && let Some(place) = self.speech.file(model)
            && let Err(error) = self.speech.start(&place, set_up)
        {
            log::warn!("the transcription helper did not start: {error}");
            self.forget_waiting();
            return self.fail(tr("Transcription could not be started"));
        }
        // One at a time, the answer starts the next one
        if self.speech.idle.take().is_some()
            && let Some(helper) = &self.speech.helper
        {
            self.speech.work = None;
            let _ = helper.messages.send((message, file));
        }
    }

    pub(crate) fn speech_news(&mut self, news: News) {
        match news {
            News::Loading { model, bytes } => {
                if let Some(download) = self.speech.download.as_mut().filter(|download| download.model.id == model) {
                    download.bytes = bytes;
                    self.changes.side = true;
                }
            }
            News::Loaded { model, result } => {
                let Some(download) = self.speech.download.take_if(|download| download.model.id == model) else { return };
                self.changes.side = true;
                match result {
                    Ok(()) => {
                        if self.demo.is_some() {
                            self.speech.pretended.push(model);
                        }
                        self.continue_speech();
                    }
                    Err(_) if download.cancel.load(Ordering::Relaxed) => self.forget_waiting(),
                    Err(error) => {
                        log::warn!("the speech model could not be downloaded: {error}");
                        self.forget_waiting();
                        self.fail(tr("The speech model could not be downloaded"));
                    }
                }
            }
            News::Heard { run, line } => {
                if self.speech.helper.as_ref().is_some_and(|helper| helper.run == run)
                    && let Ok(answer) = serde_json::from_str::<Value>(&line)
                {
                    self.heard(&answer);
                }
            }
            News::Cards(cards) => {
                self.speech.cards = cards;
                self.changes.side = true;
            }
            News::Ended { run } => {
                if let Some(helper) = self.speech.helper.as_ref().filter(|helper| helper.run == run) {
                    let (ready, device) = (helper.ready, helper.set_up.1.clone());
                    self.speech.stop();
                    log::warn!("the transcription helper ended, ready: {ready}, on {device}");
                    if !self.speech.waiting.is_empty() && device != PROCESSOR {
                        // Most likely the driver of the graphics card. The processor takes longer, but it works
                        self.speech.careful = true;
                        self.timeline_changed = true;
                        self.continue_speech();
                    } else if !self.speech.waiting.is_empty() {
                        self.forget_waiting();
                        self.fail(tr("Transcription stopped unexpectedly"));
                    }
                }
            }
        }
    }

    fn heard(&mut self, answer: &Value) {
        if answer["ready"].as_bool() == Some(true) {
            if let Some(helper) = &mut self.speech.helper {
                helper.ready = true;
                let card = answer["card"].as_str().filter(|card| !card.is_empty());
                log::info!("transcribing on {}", card.unwrap_or("the processor"));
            }
            return;
        }
        let Some(id) = answer["id"].as_str() else {
            if let Some(error) = answer["error"].as_str() {
                log::warn!("the transcription helper failed: {error}");
            }
            return;
        };
        let set_up = format!("{} on {}", self.model().id, self.speech_device());
        // The part before is through, which tells how fast this computer is
        if let Some(work) = self.speech.work.take().filter(|work| work.seconds > 1.0 && answer["error"].is_null()) {
            let pace = work.since.elapsed().as_secs_f32() / work.seconds;
            // A graphics driver prepares its programs once, which takes it seconds, so the faster time is the usual one
            let known = self.settings.speech_paces.get(&set_up).copied().unwrap_or(PACE);
            let pace = if pace < known { pace } else { (known + pace) / 2.0 };
            let mut paces = self.settings.speech_paces.clone();
            paces.insert(set_up.clone(), (pace * 1000.0).round() / 1000.0);
            self.change_setting("speech_paces", json!(paces));
        }
        if let (Some(from), Some(to), Some(seconds)) = (answer["from"].as_f64(), answer["to"].as_f64(), answer["seconds"].as_f64()) {
            let pace = self.settings.speech_paces.get(&set_up).copied().unwrap_or(PACE);
            self.speech.work = Some(Work::new((from as f32, to as f32), seconds as f32, pace));
            self.timeline_changed = true;
            return;
        }
        self.speech.idle = Some(Instant::now());
        self.timeline_changed = true;
        let done = self.speech.waiting.pop_front_if(|waiting| waiting.message == id);
        match (answer["text"].as_str(), done) {
            (Some(text), Some(Waiting { chat, message, .. })) => {
                let times = answer["times"].as_array().into_iter().flatten();
                let times = times.filter_map(|time| time.as_u64()?.try_into().ok()).collect();
                let spoken = Spoken { text: text.to_owned(), times };
                self.transcripts.insert(message.clone(), spoken.clone());
                self.send(Command::SaveTranscript { chat, message, spoken });
                self.changes.side = true;
            }
            (None, Some(_)) => {
                log::warn!("a message could not be transcribed");
                self.fail(tr("This message could not be transcribed"));
            }
            _ => {}
        }
        self.continue_speech();
    }

    pub(crate) fn load_model(&mut self, id: &str) {
        let Some(model) = MODELS.iter().find(|model| model.id == id) else { return };
        if self.speech.download.is_some() || self.speech.has(model) {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.speech.download = Some(Download { model, bytes: 0, cancel: cancel.clone() });
        self.changes.side = true;
        let folder = self.speech.folder.join(model.id);
        let teller = self.speech.teller.clone();
        let demo = self.demo.is_some();
        std::thread::spawn(move || {
            if demo {
                return pretend(model, &cancel, &teller);
            }
            let mut told = Instant::now();
            let result = fetch(model, &folder, &cancel, |bytes| {
                if told.elapsed() > Duration::from_millis(200) {
                    told = Instant::now();
                    teller.tell(News::Loading { model: model.id, bytes });
                }
            });
            teller.tell(News::Loaded { model: model.id, result });
        });
    }

    /// Stops the download. What is there already stays, so it can go on later.
    pub(crate) fn cancel_model(&mut self) {
        if let Some(download) = &self.speech.download {
            download.cancel.store(true, Ordering::Relaxed);
        }
        self.forget_waiting();
    }

    pub(crate) fn delete_model(&mut self, id: &str) {
        let Some(model) = MODELS.iter().find(|model| model.id == id) else { return };
        if self.speech.helper.as_ref().is_some_and(|helper| helper.set_up.0 == model.id) {
            self.speech.stop();
            self.forget_waiting();
        }
        self.speech.pretended.retain(|known| *known != model.id);
        let folder = self.speech.folder.join(model.id);
        if folder.exists()
            && let Err(error) = std::fs::remove_dir_all(&folder)
        {
            self.fail(say!("The model could not be deleted: {error}", error));
        }
        // A voice message may still be downloading before the helper has even started.
        if !self.speech.has(self.model()) {
            self.stop_automatic_transcriptions();
        }
        self.changes.side = true;
    }

    /// Transcripts from the archive, or from the demo.
    pub(crate) fn speech_done(&mut self, list: &[(String, Spoken)]) {
        self.speech.waiting.retain(|waiting| list.iter().all(|(message, _)| *message != waiting.message));
        if self.demo.is_some() {
            self.speech.work = None;
            self.continue_speech();
        }
    }

    pub(crate) fn forget_waiting(&mut self) {
        if !self.speech.waiting.is_empty() {
            self.speech.waiting.clear();
            self.timeline_changed = true;
        }
    }

    pub(crate) fn tick_speech(&mut self) {
        if self.speech.pause(self.speech_rest()).is_some_and(|left| left.is_zero()) {
            self.speech.stop();
        }
    }

    pub(crate) fn end_speech(&mut self) {
        if let Some(download) = &self.speech.download {
            download.cancel.store(true, Ordering::Relaxed);
        }
        self.speech.stop();
    }
}

/// The demo shows a download without one.
fn pretend(model: &Model, cancel: &AtomicBool, teller: &Teller) {
    for step in 1..20 {
        std::thread::sleep(Duration::from_millis(100));
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        teller.tell(News::Loading { model: model.id, bytes: model.size * step / 20 });
    }
    let result = if cancel.load(Ordering::Relaxed) { Err("cancelled".into()) } else { Ok(()) };
    teller.tell(News::Loaded { model: model.id, result });
}

fn hand_over(input: &mut impl Write, id: &str, samples: &[f32]) -> std::io::Result<()> {
    writeln!(input, "{}", json!({ "id": id, "samples": samples.len() }))?;
    let bytes: Vec<u8> = samples.iter().flat_map(|sample| sample.to_le_bytes()).collect();
    input.write_all(&bytes)?;
    input.flush()
}

/// The format of a recording or video by its name. ffmpeg is told, because a file that only claims to be a sound could
/// otherwise be a playlist that fetches something from the internet.
fn format_of(path: &Path) -> Option<&'static str> {
    Some(match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" | "mov" | "3gp" | "3gpp" | "quicktime" | "x-m4v" | "m4a" => "mov",
        "webm" | "mkv" | "x-matroska" => "matroska",
        "mp3" | "mpeg" => "mp3",
        "ogg" | "oga" | "opus" => "ogg",
        "wav" => "wav",
        "flac" => "flac",
        "aac" => "aac",
        "amr" => "amr",
        _ => return None,
    })
}

/// What is heard in a file, mono with 16 kHz. Voice messages need no help, everything else goes through ffmpeg.
fn sound_of(path: &Path) -> Result<Vec<f32>, String> {
    let own = |path: &Path| engine::audio::decode_file(path).map(|samples| lower(&samples));
    let mut start = [0; 4];
    let _ = std::fs::File::open(path).and_then(|mut file| file.read_exact(&mut start));
    let Some(format) = format_of(path).filter(|_| start != *b"OggS") else { return own(path) };
    let output = engine::tools::command("ffmpeg")
        .args(["-nostdin", "-v", "error", "-protocol_whitelist", "file,pipe", "-f", format, "-i"])
        .arg(path)
        .args(["-t", &LONGEST.as_secs().to_string(), "-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "pipe:1"])
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(output) if output.status.success() && !output.stdout.is_empty() => Ok(output
            .stdout
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .collect()),
        _ => own(path),
    }
}

/// 48 kHz to 16 kHz. What lies above 8 kHz has to go first, or it comes back as noise.
fn lower(samples: &[f32]) -> Vec<f32> {
    const REACH: i32 = 36;
    let cut = 7_400.0 / (3 * RATE) as f32;
    let filter: Vec<f32> = (-REACH..=REACH)
        .map(|at| {
            let x = std::f32::consts::PI * at as f32;
            let ideal = if at == 0 { 2.0 * cut } else { (2.0 * cut * x).sin() / x };
            ideal * (0.5 + 0.5 * (x / (REACH + 1) as f32).cos())
        })
        .collect();
    let gain: f32 = filter.iter().sum();
    (0..samples.len() / 3)
        .map(|at| {
            let first = at as i64 * 3 - i64::from(REACH);
            let sum: f32 = filter
                .iter()
                .enumerate()
                .map(|(tap, weight)| {
                    let sample = usize::try_from(first + tap as i64).ok().and_then(|place| samples.get(place));
                    sample.copied().unwrap_or_default() * weight
                })
                .sum();
            sum / gain
        })
        .collect()
}

/// Loads a model, goes on where a stopped download ended and checks the result.
fn fetch(model: &Model, folder: &Path, cancel: &AtomicBool, mut progress: impl FnMut(u64)) -> Result<(), String> {
    let text = |error: std::io::Error| error.to_string();
    std::fs::create_dir_all(folder).map_err(text)?;
    let half = folder.join(format!("{}.part", model.file));
    let mut hash = Sha256::new();
    let mut size = 0;
    if let Ok(mut known) = std::fs::File::open(&half) {
        size = std::io::copy(&mut known, &mut Hashing(&mut hash)).map_err(text)?;
        if size >= model.size {
            (size, hash) = (0, Sha256::new());
        }
    }
    let mut request = engine::proxy::agent().get(format!("{}{}", model.source, model.file));
    if size > 0 {
        request = request.header("Range", format!("bytes={size}-"));
    }
    let answer = request.call().map_err(|error| error.to_string())?;
    // Some servers send everything again
    let goes_on = answer.status().as_u16() == 206;
    if !goes_on {
        (size, hash) = (0, Sha256::new());
    }
    let mut output = std::fs::File::options()
        .create(true)
        .write(true)
        .append(goes_on)
        .truncate(!goes_on)
        .open(&half)
        .map_err(text)?;
    let mut input = answer.into_body().into_reader();
    let mut block = vec![0; 128 * 1024];
    while size <= model.size {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let read = input.read(&mut block).map_err(text)?;
        if read == 0 {
            break;
        }
        size += read as u64;
        hash.update(&block[..read]);
        output.write_all(&block[..read]).map_err(text)?;
        progress(size.min(model.size));
    }
    output.sync_all().map_err(text)?;
    if size < model.size {
        return Err("the connection ended too early".into());
    }
    let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if size != model.size || found != model.sha256 {
        let _ = std::fs::remove_file(&half);
        return Err(format!("{} does not have the expected content", model.file));
    }
    std::fs::rename(&half, folder.join(model.file)).map_err(text)
}

struct Hashing<'a>(&'a mut Sha256);

impl Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Answers every request with the bytes, from the place it asks for.
    fn serve(bytes: &'static [u8]) -> &'static str {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut from = None;
                for line in BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok) {
                    if let Some(range) = line.to_lowercase().strip_prefix("range: bytes=") {
                        from = range.trim_end_matches('-').parse::<usize>().ok();
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                let status = if from.is_some() { "206 Partial Content" } else { "200 OK" };
                let rest = &bytes[from.unwrap_or(0)..];
                let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len());
                let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(rest));
            }
        });
        address.leak()
    }

    fn model(source: &'static str, sha256: &'static str) -> Model {
        Model { id: "test", name: "", languages: 1, source, file: "words.gguf", shared: "models--test", size: 11, sha256 }
    }

    const HELLO: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

    #[test]
    fn a_model_is_downloaded_and_a_stopped_download_goes_on() {
        let folder = tempfile::tempdir().unwrap();
        let model = model(serve(b"hello world"), HELLO);
        let place = folder.path().join("test");
        std::fs::create_dir_all(&place).unwrap();
        std::fs::write(place.join("words.gguf.part"), "hello ").unwrap();
        assert!(model.own(folder.path()).is_none());
        let mut seen = 0;
        fetch(&model, &place, &AtomicBool::new(false), |bytes| seen = bytes).unwrap();
        assert_eq!(seen, 11);
        assert_eq!(std::fs::read(place.join("words.gguf")).unwrap(), b"hello world");
        assert!(model.own(folder.path()).is_some() && !place.join("words.gguf.part").exists());
    }

    #[test]
    fn the_model_of_handy_is_found_once_it_is_whole() {
        let store = tempfile::tempdir().unwrap();
        let model = model("", HELLO);
        let stores = [store.path().join("nowhere"), store.path().to_owned()];
        let (blobs, state) = (store.path().join("models--test/blobs"), store.path().join("models--test/snapshots/a1"));
        std::fs::create_dir_all(&blobs).unwrap();
        std::fs::create_dir_all(&state).unwrap();
        assert_eq!(model.of_handy(&stores), None);
        // It keeps the file by its sum and links to it
        std::fs::write(blobs.join(HELLO), "hello").unwrap();
        std::os::unix::fs::symlink(blobs.join(HELLO), state.join("words.gguf")).unwrap();
        assert_eq!(model.of_handy(&stores), None);
        std::fs::write(blobs.join(HELLO), "hello world").unwrap();
        assert_eq!(model.of_handy(&stores), Some(state.join("words.gguf")));
    }

    #[test]
    fn models_nothing_reads_any_more_are_removed() {
        let folder = tempfile::tempdir().unwrap();
        let old = folder.path().join("speech").join(RETIRED[0]);
        let kept = folder.path().join("speech").join(MODELS[0].id);
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(old.join("encoder.onnx"), "old").unwrap();
        Speech::new(folder.path(), "1", std::sync::mpsc::channel().0);
        assert!(!old.exists() && kept.exists());
    }

    #[test]
    fn a_file_with_other_content_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let model = model(serve(b"hello w0rld"), HELLO);
        assert!(fetch(&model, folder.path(), &AtomicBool::new(false), |_| {}).is_err());
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_stopped_download_ends() {
        let folder = tempfile::tempdir().unwrap();
        let model = model(serve(b"hello world"), HELLO);
        assert_eq!(fetch(&model, folder.path(), &AtomicBool::new(true), |_| {}), Err("cancelled".into()));
    }

    /// A stand-in for the helper answers with the number of bytes it got, in the words of `ai/`.
    #[test]
    fn the_helper_gets_the_samples_and_its_answer_comes_back() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("whatslight-ai");
        let script = "#!/bin/sh\necho '{\"ready\":true}'\nread -r line\nbytes=$(head -c 64000 | wc -c)\n\
                      echo \"{\\\"id\\\":\\\"one\\\",\\\"text\\\":\\\"$1 $2 $bytes\\\"}\"\n";
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        // One second of silence, 16 bit at 48 kHz
        let sound = folder.path().join("sound.wav");
        let mut wav = b"RIFF\x24\x77\x01\x00WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0data\0\x77\x01\0".to_vec();
        wav.resize(44 + 96_000, 0);
        std::fs::write(&sound, wav).unwrap();

        let (inputs, received) = std::sync::mpsc::channel();
        let mut speech = Speech::new(folder.path(), "1", inputs);
        speech.program = Some(program);
        speech.start(Path::new("/model.gguf"), (MODELS[0].id, "0000:04:00.0".into())).unwrap();
        speech.helper.as_ref().unwrap().messages.send(("one".into(), sound)).unwrap();
        let mut lines = Vec::new();
        while let Ok(Input::Speech(_, news)) = received.recv_timeout(Duration::from_secs(10)) {
            match news {
                News::Heard { run: 1, line } => lines.push(line),
                News::Ended { run: 1 } => break,
                _ => panic!("something else"),
            }
        }
        assert_eq!(lines, [r#"{"ready":true}"#, r#"{"id":"one","text":"/model.gguf 0000:04:00.0 64000"}"#]);
    }

    #[test]
    fn the_lower_rate_keeps_a_voice_and_drops_what_it_cannot_hold() {
        let tone = |hertz: f32| -> Vec<f32> {
            (0..48_000).map(|at| (at as f32 / 48_000.0 * hertz * std::f32::consts::TAU).sin()).collect()
        };
        let loudest = |samples: Vec<f32>| samples[1000..15_000].iter().fold(0.0_f32, |most, one| most.max(one.abs()));
        let voice = lower(&tone(440.0));
        assert_eq!(voice.len(), 16_000);
        assert!((loudest(voice) - 1.0).abs() < 0.02);
        assert!(loudest(lower(&tone(10_500.0))) < 0.02);
    }

    fn voice(chat: &str, id: &str) -> engine::model::Message {
        use engine::model::{Media, MediaState};

        let mut message = crate::demo::text(id, chat, chat, engine::util::now(), "");
        message.content = Content::Audio {
            media: Media {
                mime: "audio/ogg".into(),
                size: 100,
                width: None,
                height: None,
                album: None,
                path: None,
                state: MediaState::Idle,
            },
            seconds: Some(5),
            voice_note: true,
            waveform: vec![],
        };
        message
    }

    /// The engine sends the message first. Only new arrivals also get Incoming, even in a quiet chat.
    fn arrive(app: &mut App, message: engine::model::Message) {
        use engine::backend::Event;

        let chat = message.chat.clone();
        app.event(Event::Messages { chat: chat.clone(), messages: vec![message.clone()], older: false, complete: false });
        app.event(Event::Incoming { chat, message: Box::new(message), notify: false });
    }

    #[test]
    fn only_new_incoming_voice_messages_are_transcribed_when_asked() {
        use engine::backend::Event;

        let mut app = crate::app::tests::app();
        let chat = app.chats.iter().find(|one| !one.locked && !one.is_group()).unwrap().id.clone();
        app.speech.stores.clear();
        arrive(&mut app, voice(&chat, "off"));
        app.change_setting("auto_transcribe", json!(true));
        arrive(&mut app, voice(&chat, "no model"));
        assert!(app.speech.download.is_none() && app.speech.waiting.is_empty());

        app.speech.pretended.push(MODELS[0].id);
        app.event(Event::Messages { chat: chat.clone(), messages: vec![voice(&chat, "history")], older: true, complete: false });
        let mut audio = voice(&chat, "audio file");
        if let Content::Audio { voice_note, .. } = &mut audio.content {
            *voice_note = false;
        }
        arrive(&mut app, audio);
        let mut own = voice(&chat, "own");
        own.from_me = true;
        arrive(&mut app, own);
        app.chat_mut(&chat).unwrap().locked = true;
        arrive(&mut app, voice(&chat, "locked"));
        app.chat_mut(&chat).unwrap().locked = false;
        app.settings.auto_audio = false;
        arrive(&mut app, voice(&chat, "no download"));
        app.settings.auto_audio = true;
        assert!(app.speech.waiting.is_empty());

        arrive(&mut app, voice(&chat, "new"));
        arrive(&mut app, voice(&chat, "new"));
        assert_eq!(app.speech.waiting.len(), 1);
        assert!(app.speech.work.is_some());
        app.event(Event::Transcripts(vec![("new".into(), Spoken { text: "Hello".into(), times: vec![0] })]));
        arrive(&mut app, voice(&chat, "new"));
        assert!(app.speech.waiting.is_empty());
    }

    #[test]
    fn incoming_audio_uses_background_downloads_and_waits_for_the_file() {
        use engine::model::MediaState;

        let mut app = crate::app::tests::app();
        let chat = app.chats.iter().find(|one| !one.locked && !one.is_group()).unwrap().id.clone();
        // Keep the detached backend, but exercise the actual download path.
        app.demo = None;
        app.speech.stores.clear();
        app.speech.program = Some("unused".into());
        app.speech.pretended.push(MODELS[0].id);
        app.settings.auto_transcribe = true;
        let mut large = voice(&chat, "large");
        large.content.media_mut().unwrap().size = u64::MAX;
        arrive(&mut app, large);
        assert!(app.speech.waiting.is_empty());

        arrive(&mut app, voice(&chat, "new"));
        assert!(!app.clicked.contains("new"));
        assert_eq!(app.find("new").unwrap().content.media().unwrap().state, MediaState::Downloading);
        assert_eq!(app.speech.progress("new").unwrap()["stage"], "file");
        app.delete_model(MODELS[0].id);
        app.speech_file("new", Ok(Path::new("late.ogg")));
        assert!(app.speech.waiting.is_empty());
    }

    #[test]
    fn turning_it_off_stops_automatic_work_but_keeps_manual_requests() {
        let mut app = crate::app::tests::app();
        let chat = app.chats.iter().find(|one| !one.locked && !one.is_group()).unwrap().id.clone();
        app.speech.pretended.push(MODELS[0].id);
        arrive(&mut app, voice(&chat, "manual"));
        assert!(app.speech.waiting.is_empty());
        app.change_setting("auto_transcribe", json!(true));
        arrive(&mut app, voice(&chat, "first"));
        app.transcribe("manual", false);
        arrive(&mut app, voice(&chat, "second"));
        assert_eq!(app.speech.waiting.len(), 3);
        app.change_setting("auto_transcribe", json!(false));
        assert_eq!(app.speech.waiting.len(), 1);
        assert_eq!(app.speech.waiting[0].message, "manual");
        assert!(app.speech.work.is_some());
    }

    #[test]
    fn every_message_says_how_far_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let (inputs, _received) = std::sync::mpsc::channel();
        let mut speech = Speech::new(folder.path(), "1", inputs);
        for (message, file) in [("first", Some(PathBuf::from("a.ogg"))), ("second", Some("b.ogg".into())), ("third", None)] {
            speech.waiting.push_back(Waiting { chat: "chat".into(), message: message.into(), automatic: false, file });
        }
        let stage = |speech: &Speech, message| speech.progress(message).map(|progress| progress["stage"].clone());
        assert_eq!(stage(&speech, "first"), Some("model".into()));
        assert_eq!(stage(&speech, "second"), Some("waiting".into()));
        assert_eq!(stage(&speech, "third"), Some("file".into()));
        assert_eq!(stage(&speech, "fourth"), None);

        // Thirty seconds of sound at a fifth of the time they last
        speech.work = Some(Work::new((0.25, 0.5), 30.0, 0.2));
        let progress = speech.progress("first").unwrap();
        assert_eq!((&progress["stage"], &progress["from"], &progress["to"]), (&json!("listening"), &json!(0.25), &json!(0.5)));
        assert_eq!(progress["expected"], 6000);
    }

    #[test]
    fn the_model_goes_after_its_rest() {
        let folder = tempfile::tempdir().unwrap();
        let (inputs, _received) = std::sync::mpsc::channel();
        let mut speech = Speech::new(folder.path(), "1", inputs);
        assert_eq!(speech.pause(Some(Duration::from_secs(60))), None, "it works or was never there");
        speech.idle = Some(Instant::now());
        assert_eq!(speech.pause(None), None, "it stays for good");
        assert_eq!(speech.pause(Some(Duration::ZERO)), Some(Duration::ZERO));
        assert!(speech.pause(Some(Duration::from_secs(60))).unwrap() > Duration::from_secs(50));
    }
}
