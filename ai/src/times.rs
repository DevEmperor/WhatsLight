//! When each word of a transcript is said, so a click on it can jump there.

use crate::speech::RATE;

/// So long is one step of the search for speech
const STEP: usize = RATE / 50;

/// The start of every word in seconds. Some models say it themselves. For the others the words are spread over the
/// stretches where somebody speaks, longer words taking more of it. That is a guess, but rarely off by more than a
/// second, and nobody clicks more precisely.
pub fn of_words(text: &str, tokens: &[String], stamps: Option<&[f32]>, samples: &[f32]) -> Vec<f32> {
    let words = text.split_whitespace().count();
    if let Some(stamps) = stamps.filter(|stamps| stamps.len() == tokens.len()) {
        let starts: Vec<f32> = tokens
            .iter()
            .zip(stamps)
            .enumerate()
            .filter(|(at, (token, _))| *at == 0 || token.starts_with([' ', '▁']))
            .map(|(_, (_, stamp))| *stamp)
            .collect();
        if starts.len() == words {
            return starts;
        }
    }
    guessed(text, samples)
}

fn guessed(text: &str, samples: &[f32]) -> Vec<f32> {
    let loudness: Vec<f32> = samples
        .chunks(STEP)
        .map(|chunk| (chunk.iter().map(|sample| sample * sample).sum::<f32>() / chunk.len() as f32).sqrt())
        .collect();
    let loudest = loudness.iter().copied().fold(0.0, f32::max);
    let mut spoken: Vec<usize> =
        loudness.iter().enumerate().filter(|(_, level)| **level > loudest * 0.08).map(|(at, _)| at).collect();
    if spoken.is_empty() {
        spoken = (0..loudness.len().max(1)).collect();
    }
    let letters: usize = text.split_whitespace().map(|word| word.chars().count() + 1).sum();
    let mut before = 0;
    text.split_whitespace()
        .map(|word| {
            let at = spoken[(before * spoken.len() / letters.max(1)).min(spoken.len() - 1)];
            before += word.chars().count() + 1;
            (at * STEP) as f32 / RATE as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize).map(|at| (at as f32 * 0.2).sin() * 0.4).collect()
    }

    #[test]
    fn stamps_of_the_model_are_used() {
        let tokens = ["▁Hel", "lo", "▁you", "."].map(str::to_owned);
        assert_eq!(of_words("Hello you.", &tokens, Some(&[0.1, 0.3, 0.9, 1.2]), &tone(2.0)), [0.1, 0.9]);
    }

    #[test]
    fn without_stamps_the_pauses_are_left_out() {
        let mut samples = tone(1.0);
        samples.extend(vec![0.0; 3 * RATE]);
        samples.extend(tone(1.0));
        let times = of_words("aaaa bbbb cccc dddd", &[], None, &samples);
        assert_eq!(times[0], 0.0);
        assert!((0.4..0.6).contains(&times[1]), "{times:?}");
        assert!((3.9..4.2).contains(&times[2]), "{times:?}");
        assert!((4.4..4.6).contains(&times[3]), "{times:?}");
    }

    #[test]
    fn silence_and_nothing_do_no_harm() {
        assert!(of_words("", &[], None, &[]).is_empty());
        assert_eq!(of_words("a b", &[], None, &[]).len(), 2);
        assert_eq!(of_words("a b", &["x".into()], Some(&[]), &[0.0; 4_000]).len(), 2);
    }
}
