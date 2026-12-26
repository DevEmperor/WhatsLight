//! The models, and what each of them wants to hear.

use std::path::Path;

use sherpa_onnx::{
    OfflineCohereTranscribeModelConfig, OfflineModelConfig, OfflineRecognizer, OfflineRecognizerConfig,
    OfflineTransducerModelConfig,
};

use crate::times;

pub const RATE: usize = 16_000;

/// Below this peak Cohere's model makes sentences up instead of staying silent
const QUIET: f32 = 0.1;
const RAISED: f32 = 0.5;
const MOST_GAIN: f32 = 500.0;

pub struct Recognizer {
    recognizer: OfflineRecognizer,
    /// Seconds the model understands in one go
    longest: usize,
    raises_quiet: bool,
    /// Silence behind every part, as a share of its length. Cohere's model may write six tokens per second at most, and
    /// long German words need more.
    silence: f32,
}

impl Recognizer {
    pub fn load(kind: &str, folder: &Path, language: &str, threads: i32) -> Result<Self, String> {
        let file = |name: &str| {
            let path = folder.join(name);
            if path.is_file() { Ok(Some(path.to_string_lossy().into_owned())) } else { Err(format!("{name} is missing")) }
        };
        let mut model = OfflineModelConfig { tokens: file("tokens.txt")?, num_threads: threads, ..Default::default() };
        let (longest, raises_quiet, silence) = match kind {
            "cohere" => {
                model.cohere_transcribe = OfflineCohereTranscribeModelConfig {
                    encoder: file("encoder.onnx")?,
                    decoder: file("decoder.onnx")?,
                    language: Some(language.to_owned()),
                    use_punct: true,
                    // Leaves out "um", "uh" and false starts
                    use_itn: true,
                };
                (28, true, 0.5)
            }
            "transducer" => {
                model.transducer = OfflineTransducerModelConfig {
                    encoder: file("encoder.onnx")?,
                    decoder: file("decoder.onnx")?,
                    joiner: file("joiner.onnx")?,
                };
                model.model_type = Some("nemo_transducer".into());
                (110, false, 0.0)
            }
            other => return Err(format!("unknown model {other}")),
        };
        let config = OfflineRecognizerConfig { model_config: model, ..Default::default() };
        let recognizer = OfflineRecognizer::create(&config).ok_or("the model could not be loaded")?;
        Ok(Self { recognizer, longest, raises_quiet, silence })
    }

    /// `begins` hears of every part before the model does: where it starts and ends as shares of the whole, and its
    /// length in seconds.
    pub fn text(&self, samples: &[f32], begins: impl Fn(f32, f32, f32)) -> Result<Heard, String> {
        let raised = if self.raises_quiet { raise(samples) } else { None };
        let samples = raised.as_deref().unwrap_or(samples);
        let parts = parts(samples, self.longest * RATE);
        let mut texts = Vec::new();
        let mut times = Vec::new();
        let mut before = 0;
        for part in &parts {
            let share = |sample: usize| sample as f32 / samples.len().max(1) as f32;
            begins(share(before), share(before + part.len()), part.len() as f32 / RATE as f32);
            let mut heard = part.to_vec();
            heard.resize(part.len() + (part.len() as f32 * self.silence) as usize, 0.0);
            let stream = self.recognizer.create_stream();
            stream.accept_waveform(RATE as i32, &heard);
            self.recognizer.decode(&stream);
            let result = stream.get_result().ok_or("the model gave no answer")?;
            let text = result.text.trim();
            if !text.is_empty() {
                let start = before as f32 / RATE as f32;
                let words = times::of_words(text, &result.tokens, result.timestamps.as_deref(), part);
                times.extend(words.into_iter().map(|time| ((start + time) * 10.0) as u32));
                texts.push(text.to_owned());
            }
            before += part.len();
        }
        Ok(Heard { text: texts.join(" "), times })
    }
}

pub struct Heard {
    pub text: String,
    /// The start of every word in tenths of a second
    pub times: Vec<u32>,
}

fn raise(samples: &[f32]) -> Option<Vec<f32>> {
    let peak = samples.iter().fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    if peak <= 0.0 || peak >= QUIET {
        return None;
    }
    let gain = (RAISED / peak).min(MOST_GAIN);
    Some(samples.iter().map(|sample| sample * gain).collect())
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
    fn only_a_quiet_message_is_raised() {
        assert!(raise(&tone(0.1)).is_none());
        assert!(raise(&[0.0; 100]).is_none());
        let raised = raise(&[0.01, -0.02, 0.0]).unwrap();
        assert!((raised[1] + 0.5).abs() < 1e-6);
    }
}
