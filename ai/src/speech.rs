//! The model, and where it runs.

use std::path::Path;

use transcribe_cpp::{
    Backend, BackendMask, Device, DeviceType, Model, ModelOptions, RunOptions, Session, SessionOptions, TimestampKind,
};

use crate::times;

pub const RATE: usize = 16_000;

/// Longer messages are worked on in parts, so the window can show how far it is
const LONGEST: usize = 60 * RATE;

/// What the settings call the processor. Every graphics card has its address on the bus as a name, which stays the same.
pub const PROCESSOR: &str = "cpu";

pub struct Card {
    pub id: String,
    pub name: String,
}

/// The graphics cards a model can run on.
pub fn cards() -> Vec<Card> {
    // Without a card there is still the processor, so this is no reason to complain
    let _ = transcribe_cpp::init_backends_default();
    let cards = transcribe_cpp::devices().into_iter().filter(|device| is_card(device));
    cards.map(|device| Card { id: id_of(&device), name: name_of(&device) }).collect()
}

fn is_card(device: &Device) -> bool {
    matches!(device.device_type, DeviceType::Gpu | DeviceType::Igpu)
}

fn id_of(device: &Device) -> String {
    device.device_id.clone().unwrap_or_else(|| device.description.clone())
}

/// The library takes the strongest card. In a laptop that one sleeps until a game wakes it, and its driver needs up to ten
/// seconds for the first message. The card in the processor is awake anyway and needs less than one.
fn spared(cards: &[Device], laptop: bool) -> Option<&Device> {
    cards.iter().find(|card| laptop && card.device_type == DeviceType::Igpu)
}

fn on_a_laptop() -> bool {
    let supplies = std::fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten();
    supplies.into_iter().any(|supply| supply.file_name().to_string_lossy().starts_with("BAT"))
}

/// "AMD Radeon 860M Graphics (RADV KRACKAN1)" names the driver as well, which says nothing to most people.
fn name_of(device: &Device) -> String {
    let name = if device.description.is_empty() { &device.name } else { &device.description };
    name.split(" (").next().unwrap_or(name).trim().to_owned()
}

pub struct Recognizer {
    session: Session,
    model: std::path::PathBuf,
    threads: i32,
    /// Whether it runs on a graphics card, which can still fail
    card: bool,
    /// The name of what it runs on
    pub device: String,
}

impl Recognizer {
    /// `wish` is the processor, the id of a card or anything else for the best there is. A card that is gone or does not
    /// work is no reason to fail, the processor always does.
    pub fn load(model: &Path, wish: &str, threads: i32) -> Result<Self, String> {
        if wish == PROCESSOR {
            // Then no graphics driver is even loaded
            transcribe_cpp::init_backends_with(None::<&Path>, BackendMask::for_backend(Backend::Cpu)).map_err(text_of)?;
            return Self::open(model, threads, &ModelOptions { backend: Backend::Cpu, ..Default::default() });
        }
        transcribe_cpp::init_backends_default().map_err(text_of)?;
        let cards: Vec<Device> = transcribe_cpp::devices().into_iter().filter(is_card).collect();
        let device = cards.iter().find(|card| id_of(card) == wish).or_else(|| spared(&cards, on_a_laptop())).cloned();
        Self::open(model, threads, &ModelOptions { device, ..Default::default() })
            .or_else(|_| Self::open(model, threads, &ModelOptions { backend: Backend::Cpu, ..Default::default() }))
    }

    fn open(path: &Path, threads: i32, options: &ModelOptions) -> Result<Self, String> {
        let model = Model::load_with(path, options).map_err(text_of)?;
        let session = model.session_with(&SessionOptions { n_threads: threads, ..Default::default() }).map_err(text_of)?;
        let device = model.device().ok();
        let card = device.as_ref().is_some_and(is_card);
        let device = device.filter(is_card).map(|device| name_of(&device)).unwrap_or_default();
        Ok(Self { session, model: path.to_owned(), threads, card, device })
    }

    /// `begins` hears of every part before the model does: where it starts and ends as shares of the whole, and its
    /// length in seconds.
    pub fn text(&mut self, samples: &[f32], begins: impl Fn(f32, f32, f32)) -> Result<Heard, String> {
        let options = RunOptions { timestamps: TimestampKind::Word, ..Default::default() };
        let mut texts = Vec::new();
        let mut times = Vec::new();
        let mut before = 0;
        for part in parts(samples, LONGEST) {
            let share = |sample: usize| sample as f32 / samples.len().max(1) as f32;
            begins(share(before), share(before + part.len()), part.len() as f32 / RATE as f32);
            let mut heard = self.session.run(part, &options);
            if heard.is_err() && self.card {
                // Too little memory on the card, or its driver gave up
                let options = ModelOptions { backend: Backend::Cpu, ..Default::default() };
                *self = Self::open(&self.model, self.threads, &options)?;
                heard = self.session.run(part, &RunOptions { timestamps: TimestampKind::Word, ..Default::default() });
            }
            let heard = heard.map_err(text_of)?;
            let text = heard.text.trim();
            if !text.is_empty() {
                let start = before as f32 / RATE as f32;
                let starts: Vec<i64> = heard.words.iter().map(|word| word.t0_ms).collect();
                times.extend(times::of_words(text, &starts, part).into_iter().map(|time| ((start + time) * 10.0) as u32));
                texts.push(text.to_owned());
            }
            before += part.len();
        }
        Ok(Heard { text: texts.join(" "), times })
    }
}

fn text_of(error: transcribe_cpp::Error) -> String {
    error.to_string()
}

pub struct Heard {
    pub text: String,
    /// The start of every word in tenths of a second
    pub times: Vec<u32>,
}

/// Cuts a long message where it is quietest, so no word is cut in half.
fn parts(samples: &[f32], longest: usize) -> Vec<&[f32]> {
    const STEP: usize = RATE / 50;
    // A pause between two words is about this long
    const PAUSE: usize = 12;
    let mut parts = Vec::new();
    let mut rest = samples;
    while rest.len() > longest {
        let loudness: Vec<f32> =
            rest[..longest].chunks(STEP).map(|chunk| chunk.iter().map(|sample| sample * sample).sum()).collect();
        // Never in the first half, or the parts get so short that the model lacks the sentence around a word
        let from = loudness.len() / 2;
        let quietest = (from..loudness.len().saturating_sub(PAUSE))
            .min_by(|&a, &b| {
                let sum = |at: usize| loudness[at..at + PAUSE].iter().sum::<f32>();
                sum(a).total_cmp(&sum(b))
            })
            .unwrap_or(from);
        let (part, behind) = rest.split_at((quietest + PAUSE / 2) * STEP);
        parts.push(part);
        rest = behind;
    }
    parts.push(rest);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize).map(|at| (at as f32 * 0.2).sin() * 0.4).collect()
    }

    #[test]
    fn long_messages_are_cut_in_a_pause() {
        let mut samples = tone(20.0);
        samples.extend(vec![0.0; RATE / 2]);
        samples.extend(tone(20.0));
        let parts = parts(&samples, 28 * RATE);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].len() + parts[1].len(), samples.len());
        let cut = parts[0].len() as f32 / RATE as f32;
        assert!((20.0..20.5).contains(&cut), "{cut}");
    }

    #[test]
    fn every_part_is_short_enough() {
        let samples = tone(130.0);
        let parts = parts(&samples, 28 * RATE);
        assert!(parts.iter().all(|part| part.len() <= 28 * RATE && !part.is_empty()));
        assert_eq!(parts.iter().map(|part| part.len()).sum::<usize>(), samples.len());
    }

    #[test]
    fn a_missing_model_is_an_error() {
        assert!(Recognizer::load(Path::new("/nowhere/model.gguf"), PROCESSOR, 2).is_err());
    }
}
