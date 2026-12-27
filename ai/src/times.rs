//! When each word of a transcript is said, so a click on it can jump there.

use crate::speech::RATE;

/// So long is one step of the search for speech
const STEP: usize = RATE / 50;

/// The start of every word in seconds. The model says when its own words start, in milliseconds. If it counts them
/// differently from the text, the words are spread over the stretches where somebody speaks, longer words taking more of
/// it. That is a guess, but rarely off by more than a second, and nobody clicks more precisely.
pub fn of_words(text: &str, starts: &[i64], samples: &[f32]) -> Vec<f32> {
    if starts.len() == text.split_whitespace().count() {
        return starts.iter().map(|start| *start.max(&0) as f32 / 1000.0).collect();
    }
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
    fn the_times_of_the_model_are_used() {
        assert_eq!(of_words("Hello you.", &[100, 900], &tone(2.0)), [0.1, 0.9]);
    }

    #[test]
    fn without_them_the_pauses_are_left_out() {
        let mut samples = tone(1.0);
        samples.extend(vec![0.0; 3 * RATE]);
        samples.extend(tone(1.0));
        let times = of_words("aaaa bbbb cccc dddd", &[0, 500], &samples);
        assert_eq!(times[0], 0.0);
        assert!((0.4..0.6).contains(&times[1]), "{times:?}");
        assert!((3.9..4.2).contains(&times[2]), "{times:?}");
        assert!((4.4..4.6).contains(&times[3]), "{times:?}");
    }

    #[test]
    fn silence_and_nothing_do_no_harm() {
        assert!(of_words("", &[], &[]).is_empty());
        assert_eq!(of_words("a b", &[], &[]).len(), 2);
        assert_eq!(of_words("a b", &[1], &[0.0; 4_000]).len(), 2);
    }
}
