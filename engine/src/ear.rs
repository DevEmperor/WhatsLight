//! What a microphone delivers, made fit for a recording or a call.
//!
//! The digital microphones of many laptops are far from what a recording expects. They start with
//! a click at full scale, one of their channels lies beside zero by more than a voice moves it,
//! and the voice itself is some 45 dB below full scale. Taken as it comes, the click passes for
//! the loudest word and the offset for the volume: the voice is never raised, the bars stand
//! still, and the other side hears nothing. So every channel loses what lies below a voice, and
//! the click at the start becomes silence, before anything measures the sound.

use std::f32::consts::{PI, SQRT_2};

/// Below this, in Hz, there is no voice, only the offset, rumble and hum.
const LOWEST: f32 = 60.0;
/// How long after the start a full-scale sample is taken for the click of waking up, in ms.
const WAKING_MS: usize = 700;
/// How long the sound stays away after such a sample, in ms.
const HUSH_MS: usize = 30;
/// How long the sound takes to come back, in ms.
const FADE_MS: usize = 10;
/// A sample at the end of the scale.
const FULL: f32 = 0.98;

/// A second-order high-pass filter for one channel.
#[derive(Clone, Copy, Debug)]
struct HighPass {
    b: [f32; 3],
    a: [f32; 2],
    state: [f32; 2],
}

impl HighPass {
    fn new(rate: u32) -> Self {
        let k = (PI * LOWEST / rate.max(1) as f32).tan();
        let norm = 1.0 / (1.0 + SQRT_2 * k + k * k);
        Self {
            b: [norm, -2.0 * norm, norm],
            a: [2.0 * (k * k - 1.0) * norm, (1.0 - SQRT_2 * k + k * k) * norm],
            state: [0.0; 2],
        }
    }

    /// Goes on as if `sample` had been there forever, so that it does not thump.
    fn rest_at(&mut self, sample: f32) {
        self.state = [-self.b[0] * sample, self.b[2] * sample];
    }

    fn pass(&mut self, sample: f32) -> f32 {
        let out = self.b[0] * sample + self.state[0];
        self.state[0] = self.b[1] * sample - self.a[0] * out + self.state[1];
        self.state[1] = self.b[2] * sample - self.a[1] * out;
        out
    }
}

/// Turns the interleaved samples of one microphone stream into one clean channel at its rate.
pub struct Ear {
    channels: Vec<HighPass>,
    /// Samples of a frame that is not whole yet.
    rest: Vec<f32>,
    /// Frames in one millisecond.
    ms: usize,
    /// Frames for which a click still counts as one of the start.
    waking: usize,
    /// Frames that stay silent.
    hush: usize,
    /// Frames since the sound came back.
    back: usize,
}

impl Ear {
    pub fn new(channels: u16, rate: u32) -> Self {
        let ms = (rate as usize / 1_000).max(1);
        Self {
            channels: vec![HighPass::new(rate); usize::from(channels.max(1))],
            rest: Vec::new(),
            ms,
            waking: WAKING_MS * ms,
            hush: 1,
            back: 0,
        }
    }

    /// Takes what the microphone delivered, and gives as many samples as that has whole frames.
    pub fn hear(&mut self, interleaved: &[f32]) -> Vec<f32> {
        let channels = self.channels.len();
        let mut out = Vec::with_capacity(interleaved.len() / channels + 1);
        let mut rest = std::mem::take(&mut self.rest);
        let mut left = interleaved;
        if !rest.is_empty() {
            let missing = (channels - rest.len()).min(left.len());
            rest.extend_from_slice(&left[..missing]);
            left = &left[missing..];
            if rest.len() < channels {
                self.rest = rest;
                return out;
            }
            out.push(self.frame(&rest));
        }
        let frames = left.chunks_exact(channels);
        self.rest = frames.remainder().to_vec();
        out.extend(frames.map(|frame| self.frame(frame)));
        out
    }

    fn frame(&mut self, frame: &[f32]) -> f32 {
        if self.waking > 0 {
            self.waking -= 1;
            if frame.iter().any(|sample| sample.abs() >= FULL) {
                self.hush = HUSH_MS * self.ms;
            }
        }
        if self.hush > 0 {
            self.hush -= 1;
            self.back = 0;
            for (channel, sample) in self.channels.iter_mut().zip(frame) {
                channel.rest_at(*sample);
            }
            return 0.0;
        }
        let sum: f32 = self.channels.iter_mut().zip(frame).map(|(channel, sample)| channel.pass(*sample)).sum();
        let mixed = sum / self.channels.len() as f32;
        let fade = FADE_MS * self.ms;
        if self.back < fade {
            self.back += 1;
            return mixed * self.back as f32 / fade as f32;
        }
        mixed
    }
}

/// Turns loudness into what the bars of a recording show. A voice moves them as far with a quiet
/// microphone as with a loud one, and the noise of the room does not.
#[derive(Debug, Default)]
pub struct Meter {
    loudest: f32,
    quietest: Option<f32>,
}

/// What a voice at a usual distance from a good microphone shows.
const USUAL: f32 = 0.25;
/// A microphone this quiet hears nobody.
const NOBODY: f32 = 0.002;

impl Meter {
    /// `loudness` is the root of the mean square of the last 50 ms.
    pub fn show(&mut self, loudness: f32) -> f32 {
        if loudness <= 0.0 {
            return 0.0;
        }
        let quietest = self.quietest.map_or(loudness, |before| loudness.min(before * 1.01));
        self.quietest = Some(quietest);
        self.loudest = loudness.max(self.loudest * 0.995);
        let most = self.loudest.max(quietest * 8.0).max(NOBODY);
        let share = (loudness - quietest) / (most - quietest);
        loudness.max(share * USUAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    fn voice(frame: usize, loud: f32) -> f32 {
        (frame as f32 * 220.0 * 2.0 * PI / RATE as f32).sin() * loud
    }

    /// Three seconds as a laptop delivers them: a click of 40 ms, an offset that dies away slowly
    /// on the left, and a voice far below both.
    fn laptop() -> Vec<f32> {
        (0..RATE as usize * 3)
            .flat_map(|frame| {
                let seconds = frame as f32 / RATE as f32;
                let voice = voice(frame, 0.006);
                let click = seconds < 0.04;
                let offset = 0.063 + 0.4 * (-seconds / 0.2).exp();
                [if click { 1.0 } else { offset + voice }, if click { -1.0 } else { voice + 0.3 * (-seconds / 0.2).exp() }]
            })
            .collect()
    }

    #[test]
    fn the_click_and_the_offset_of_a_laptop_go_and_the_voice_stays() {
        let mut ear = Ear::new(2, RATE);
        let heard = ear.hear(&laptop());
        assert_eq!(heard.len(), RATE as usize * 3);
        let peak = heard.iter().fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        assert!(peak < 0.012, "nothing is louder than the voice: {peak}");
        let level = rms(&heard[RATE as usize..]);
        assert!((level - 0.006 / SQRT_2).abs() < 0.000_3, "{level}");
        let mean = heard[RATE as usize..].iter().sum::<f32>() / (RATE * 2) as f32;
        assert!(mean.abs() < 1e-5, "{mean}");
        assert!(rms(&heard[RATE as usize / 10..RATE as usize / 5]) > 0.003, "the voice is there after a tenth of a second");
    }

    #[test]
    fn a_loud_word_later_on_is_no_click() {
        let mut ear = Ear::new(1, RATE);
        ear.hear(&vec![0.0; RATE as usize]);
        let loud: Vec<f32> = (0..RATE as usize / 10).map(|frame| voice(frame, 1.0)).collect();
        assert!(rms(&ear.hear(&loud)) > 0.6);
    }

    #[test]
    fn reads_of_any_length_give_the_same() {
        let sound = laptop();
        let whole = Ear::new(2, RATE).hear(&sound);
        let mut ear = Ear::new(2, RATE);
        let mut parts = Vec::new();
        let mut at = 0;
        for size in [1_usize, 7, 333, 960, 4_801].iter().cycle() {
            if at == sound.len() {
                break;
            }
            let end = (at + size).min(sound.len());
            parts.extend(ear.hear(&sound[at..end]));
            at = end;
        }
        assert_eq!(whole, parts);
    }

    #[test]
    fn a_quiet_voice_moves_the_bars_and_the_room_does_not() {
        for loud in [0.3_f32, 0.004] {
            let mut meter = Meter::default();
            let room: f32 = (0..40).map(|at| meter.show(loud / 20.0 * (1.0 + 0.1 * (at % 3) as f32))).fold(0.0, f32::max);
            let voice = (0..20).map(|_| meter.show(loud)).fold(0.0, f32::max);
            assert!(voice >= 0.2, "{loud}: {voice}");
            assert!(room < voice / 4.0, "{loud}: {room} {voice}");
        }
        assert_eq!(Meter::default().show(0.0), 0.0);
    }
}
