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

/// How long a model takes for a second of sound, until it was measured here
const PACE: f32 = 0.15;
const RATE: usize = 16_000;
/// Longer recordings are cut here
const LONGEST: Duration = Duration::from_secs(90 * 60);

pub(crate) struct Model {
    pub id: &'static str,
    name: &'static str,
    /// What the helper calls it
    kind: &'static str,
    text: &'static str,
    /// Empty if the model finds out itself
    languages: &'static [&'static str],
    source: &'static str,
    files: &'static [File],
}

struct File {
    source: &'static str,
    name: &'static str,
    size: u64,
    sha256: &'static str,
}

const SOURCE: &str = "https://github.com/DevEmperor/DictateKeyboard/releases/download/whisper-models-v1/";

pub(crate) static MODELS: [Model; 2] = [
    Model {
        id: "cohere-transcribe-2-nano",
        name: "Cohere Transcribe 2 Nano",
        kind: "cohere",
        text: "Most accurate, for one chosen language",
        languages: &["en", "de", "fr", "es", "it", "pt", "nl", "ja", "ko", "vi"],
        source: SOURCE,
        files: &[
            File {
                source: "cohere-transcribe-2-nano-encoder.int4.onnx",
                name: "encoder.onnx",
                size: 375_455_050,
                sha256: "6a59a6ba741b73bc1b3060e9a137badc2a5098cdb3bcf359104a6a2f57b24948",
            },
            File {
                source: "cohere-transcribe-2-nano-decoder.int4.onnx",
                name: "decoder.onnx",
                size: 140_889_175,
                sha256: "3a5745d0e614ceab601573267a718266935345d1b1ff0a808e832465497e0a5e",
            },
            File {
                source: "cohere-transcribe-2-nano-tokens.txt",
                name: "tokens.txt",
                size: 207_432,
                sha256: "21ab6cd6f8e45f78021764f2e904e66434ff3a82508463a7f0a218eada320899",
            },
        ],
    },
    Model {
        id: "fluid-speech-pro",
        name: "Fluid Speech Pro",
        kind: "transducer",
        text: "Recognizes 25 European languages by itself",
        languages: &[],
        source: SOURCE,
        files: &[
            File {
                source: "fluid-speech-pro-encoder.int8.onnx",
                name: "encoder.onnx",
                size: 674_000_326,
                sha256: "fe24c491cea76d0ebc51895677366bf302a5175c4210c397788da91790681878",
            },
            File {
                source: "fluid-speech-pro-decoder.int8.onnx",
                name: "decoder.onnx",
                size: 47_234_001,
                sha256: "d13b4731d9c85f95cdd7a19bf1ccd1c9ed287a9f5830cdb365cd1db8ca699687",
            },
            File {
                source: "fluid-speech-pro-joiner.int8.onnx",
                name: "joiner.onnx",
                size: 6_549_306,
                sha256: "021aabcc9c2ab64cbe7ad8611640d84ccd4b69a89f70f06a047a92c8e675acf3",
            },
            File {
                source: "fluid-speech-pro-tokens.txt",
                name: "tokens.txt",
                size: 93_939,
                sha256: "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
            },
        ],
    },
];

impl Model {
    fn size(&self) -> u64 {
        self.files.iter().map(|file| file.size).sum()
    }

    fn installed(&self, folder: &Path) -> bool {
        let folder = folder.join(self.id);
        self.files.iter().all(|file| folder.join(file.name).metadata().is_ok_and(|found| found.len() == file.size))
    }

    /// The language the model is told, "" if it needs none.
    fn language(&self, wish: &str) -> &'static str {
        let known = |code: &str| self.languages.iter().copied().find(|language| *language == code);
        known(wish).or_else(|| known(&system_language())).or_else(|| known("en")).unwrap_or_default()
    }
}

fn system_language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .and_then(|value| value.split(['_', '.', '@']).next().map(str::to_lowercase))
        .unwrap_or_default()
}

fn language_name(code: &str) -> &'static str {
    match code {
        "de" => "German",
        "en" => "English",
        "es" => "Spanish",
        "fr" => "French",
        "it" => "Italian",
        "ja" => "Japanese",
        "ko" => "Korean",
        "nl" => "Dutch",
        "pt" => "Portuguese",
        "vi" => "Vietnamese",
        _ => "",
    }
}

/// What the threads of this module tell the core.
pub(crate) enum News {
    Loading { model: &'static str, bytes: u64 },
    Loaded { model: &'static str, result: Result<(), String> },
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
    /// Missing until the file is downloaded
    file: Option<PathBuf>,
}

struct Helper {
    run: u64,
    child: Child,
    /// Id and file of the next voice message. Closing it ends the helper.
    messages: Sender<(String, PathBuf)>,
    ready: bool,
    set_up: (&'static str, &'static str),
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
}

impl Speech {
    /// `state` is the folder of all accounts, they share the models.
    pub fn new(state: &Path, account: &str, inputs: Sender<Input>) -> Self {
        Self {
            folder: state.join("speech"),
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
            News::Heard { .. } | News::Ended { .. } => own,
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

    fn has(&self, model: &Model) -> bool {
        self.pretended.contains(&model.id) || model.installed(&self.folder)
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

    fn start(&mut self, model: &'static Model, set_up: (&'static str, &'static str)) -> std::io::Result<()> {
        let program = self.program.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        let cores = std::thread::available_parallelism().map_or(4, usize::from);
        let mut child = std::process::Command::new("nice")
            .arg("-n5")
            .arg(program)
            .args([model.kind.as_ref(), self.folder.join(model.id).as_os_str(), set_up.1.as_ref()])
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

/// The helper is next to the app while developing, and in a folder of its own once installed.
fn program() -> Option<PathBuf> {
    let own = std::env::current_exe().ok()?;
    let folder = own.parent()?;
    [folder.join("whatslight-ai"), folder.join("../lib/whatslight/whatslight-ai")].into_iter().find(|path| path.is_file())
}

impl App {
    fn model(&self) -> &'static Model {
        MODELS.iter().find(|model| model.id == self.settings.speech_model).unwrap_or(&MODELS[0])
    }

    pub(crate) fn speech_view(&self) -> Value {
        let model = self.model();
        let language = model.language(&self.settings.speech_language);
        json!({
            "available": self.speech.program.is_some() || self.demo.is_some(),
            "ready": self.speech.has(model),
            "model": model.id,
            "language": language,
            "languageName": language_name(language),
            "languages": model.languages.iter().map(|code| json!({ "key": code, "label": language_name(code) })).collect::<Vec<_>>(),
            "models": MODELS.iter().map(|model| {
                let loading = self.speech.download.as_ref().filter(|download| download.model.id == model.id);
                json!({
                    "id": model.id, "name": model.name, "text": model.text,
                    "size": engine::util::bytes(model.size()),
                    "installed": self.speech.has(model),
                    "percent": loading.map(|download| download.bytes * 100 / model.size().max(1)),
                })
            }).collect::<Vec<_>>(),
            "kept": self.transcripts.len(),
        })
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

    /// The language somebody chose for the voice messages of a chat, or for all of them.
    fn wished_language(&self, chat: &str) -> &str {
        self.settings.speech_languages.get(chat).unwrap_or(&self.settings.speech_language)
    }

    /// Turns what is said in a voice message, a recording or a video into text, or continues where a missing file or
    /// model stopped it.
    pub(crate) fn transcribe(&mut self, id: &str) {
        let Some(message) = self.find(id) else { return };
        let speaks = matches!(message.content, Content::Audio { .. } | Content::Video { gif: false, .. });
        if !speaks || self.speech.progress(id).is_some() {
            return;
        }
        let chat = message.chat.clone();
        let file = self.file_of(id).map(|(_, path)| path).filter(|path| path.exists());
        let missing = file.is_none();
        self.speech.waiting.push_back(Waiting { chat, message: id.to_owned(), file });
        self.timeline_changed = true;
        if missing && self.demo.is_none() {
            self.download(id, true);
        }
        self.continue_speech();
    }

    /// Somebody changed their mind. The helper cannot stop in the middle, so it starts anew for the next one.
    pub(crate) fn stop_transcribing(&mut self, id: &str) {
        let Some(at) = self.speech.waiting.iter().position(|waiting| waiting.message == id) else { return };
        self.speech.waiting.remove(at);
        if at == 0 && self.speech.idle.is_none() {
            self.speech.stop();
        }
        if let Some(demo) = &mut self.demo {
            demo.stop_transcribing(id);
        }
        self.timeline_changed = true;
        self.continue_speech();
    }

    /// The file of a voice message is there now, or cannot be had.
    pub(crate) fn speech_file(&mut self, message: &str, file: Result<&Path, &String>) {
        let Some(at) = self.speech.waiting.iter().position(|waiting| waiting.message == message) else { return };
        match file {
            Ok(file) => self.speech.waiting[at].file = Some(file.to_owned()),
            Err(why) => {
                self.speech.waiting.remove(at);
                self.timeline_changed = true;
                self.fail(why.clone());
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
        let Some(waiting) = self.speech.waiting.front() else { return };
        if let Some(demo) = &mut self.demo {
            demo.transcribe(&waiting.message);
            self.speech.work = Some(Work::new((0.0, 1.0), 2.0, 1.0));
            self.timeline_changed = true;
            return;
        }
        let Some(file) = waiting.file.clone() else { return };
        let message = waiting.message.clone();
        let set_up = (model.id, model.language(self.wished_language(&waiting.chat)));
        if self.speech.helper.as_ref().is_some_and(|helper| helper.set_up != set_up) {
            self.speech.stop();
        }
        if self.speech.helper.is_none()
            && let Err(error) = self.speech.start(model, set_up)
        {
            log::warn!("the transcription helper did not start: {error}");
            self.forget_waiting();
            return self.fail("Transcription could not be started");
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
                        self.fail("The speech model could not be downloaded");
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
            News::Ended { run } => {
                if self.speech.helper.as_ref().is_some_and(|helper| helper.run == run) {
                    let ready = self.speech.helper.as_ref().is_some_and(|helper| helper.ready);
                    self.speech.stop();
                    log::warn!("the transcription helper ended, ready: {ready}");
                    if !self.speech.waiting.is_empty() {
                        self.forget_waiting();
                        self.fail("Transcription stopped unexpectedly");
                    }
                }
            }
        }
    }

    fn heard(&mut self, answer: &Value) {
        if answer["ready"].as_bool() == Some(true) {
            if let Some(helper) = &mut self.speech.helper {
                helper.ready = true;
            }
            return;
        }
        let Some(id) = answer["id"].as_str() else {
            if let Some(error) = answer["error"].as_str() {
                log::warn!("the transcription helper failed: {error}");
            }
            return;
        };
        let model = self.model().id;
        // The part before is through, which tells how fast this computer is
        if let Some(work) = self.speech.work.take().filter(|work| work.seconds > 1.0 && answer["error"].is_null()) {
            let pace = work.since.elapsed().as_secs_f32() / work.seconds;
            let pace = self.settings.speech_paces.get(model).map_or(pace, |known| (known + pace) / 2.0);
            let mut paces = self.settings.speech_paces.clone();
            paces.insert(model.to_owned(), (pace * 1000.0).round() / 1000.0);
            self.change_setting("speech_paces", json!(paces));
        }
        if let (Some(from), Some(to), Some(seconds)) = (answer["from"].as_f64(), answer["to"].as_f64(), answer["seconds"].as_f64()) {
            let pace = self.settings.speech_paces.get(model).copied().unwrap_or(PACE);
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
                self.fail("This message could not be transcribed");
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
            self.fail(format!("The model could not be deleted: {error}"));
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
        teller.tell(News::Loading { model: model.id, bytes: model.size() * step / 20 });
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
    let output = std::process::Command::new("ffmpeg")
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

/// Loads every file of a model that is not there yet, goes on where a stopped download ended and checks the result.
fn fetch(model: &Model, folder: &Path, cancel: &AtomicBool, mut progress: impl FnMut(u64)) -> Result<(), String> {
    let text = |error: std::io::Error| error.to_string();
    std::fs::create_dir_all(folder).map_err(text)?;
    let mut before = 0;
    for file in model.files {
        let target = folder.join(file.name);
        if target.metadata().is_ok_and(|found| found.len() == file.size) {
            before += file.size;
            continue;
        }
        let half = folder.join(format!("{}.part", file.name));
        let mut hash = Sha256::new();
        let mut size = 0;
        if let Ok(mut known) = std::fs::File::open(&half) {
            size = std::io::copy(&mut known, &mut Hashing(&mut hash)).map_err(text)?;
            if size >= file.size {
                (size, hash) = (0, Sha256::new());
            }
        }
        let url = format!("{}{}", model.source, file.source);
        let mut request = engine::proxy::agent().get(&url);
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
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let read = input.read(&mut block).map_err(text)?;
            if read == 0 {
                break;
            }
            size += read as u64;
            if size > file.size {
                break;
            }
            hash.update(&block[..read]);
            output.write_all(&block[..read]).map_err(text)?;
            progress(before + size);
        }
        output.sync_all().map_err(text)?;
        if size < file.size {
            return Err("the connection ended too early".into());
        }
        let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        if size != file.size || found != file.sha256 {
            let _ = std::fs::remove_file(&half);
            return Err(format!("{} does not have the expected content", file.name));
        }
        std::fs::rename(&half, &target).map_err(text)?;
        before += file.size;
    }
    Ok(())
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
        let files = vec![File { source: "words", name: "encoder.onnx", size: 11, sha256 }];
        Model { id: "test", name: "", kind: "", text: "", languages: &[], source, files: files.leak() }
    }

    const HELLO: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

    #[test]
    fn a_model_is_downloaded_and_a_stopped_download_goes_on() {
        let folder = tempfile::tempdir().unwrap();
        let model = model(serve(b"hello world"), HELLO);
        let place = folder.path().join("test");
        std::fs::create_dir_all(&place).unwrap();
        std::fs::write(place.join("encoder.onnx.part"), "hello ").unwrap();
        assert!(!model.installed(folder.path()));
        let mut seen = 0;
        fetch(&model, &place, &AtomicBool::new(false), |bytes| seen = bytes).unwrap();
        assert_eq!(seen, 11);
        assert_eq!(std::fs::read(place.join("encoder.onnx")).unwrap(), b"hello world");
        assert!(model.installed(folder.path()) && !place.join("encoder.onnx.part").exists());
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
                      echo \"{\\\"id\\\":\\\"one\\\",\\\"text\\\":\\\"$1 $3 $bytes\\\"}\"\n";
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
        speech.start(&MODELS[0], (MODELS[0].id, "de")).unwrap();
        speech.helper.as_ref().unwrap().messages.send(("one".into(), sound)).unwrap();
        let mut lines = Vec::new();
        while let Ok(Input::Speech(_, news)) = received.recv_timeout(Duration::from_secs(10)) {
            match news {
                News::Heard { run: 1, line } => lines.push(line),
                News::Ended { run: 1 } => break,
                _ => panic!("something else"),
            }
        }
        assert_eq!(lines, [r#"{"ready":true}"#, r#"{"id":"one","text":"cohere de 64000"}"#]);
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

    #[test]
    fn every_message_says_how_far_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let (inputs, _received) = std::sync::mpsc::channel();
        let mut speech = Speech::new(folder.path(), "1", inputs);
        for (message, file) in [("first", Some(PathBuf::from("a.ogg"))), ("second", Some("b.ogg".into())), ("third", None)] {
            speech.waiting.push_back(Waiting { chat: "chat".into(), message: message.into(), file });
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

    #[test]
    fn a_model_gets_a_language_it_knows() {
        assert_eq!(MODELS[0].language("de"), "de");
        assert!(MODELS[0].languages.contains(&MODELS[0].language("xx")));
        assert_eq!(MODELS[1].language("de"), "");
    }
}
