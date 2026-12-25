//! Device-independent mixing of short, synthesized mono sound effects.
//!
//! ```
//! use vonk_audio::{Cue, Mixer};
//!
//! let mut mixer = Mixer::new(2);
//! assert!(mixer.set_volume(0.5));
//! assert!(mixer.play(Cue::Lock));
//! let mut samples = [0.0; 480];
//! mixer.render(&mut samples);
//! assert!(samples.iter().any(|s| s.abs() > 0.01));
//! ```

#![forbid(unsafe_code)]

use std::f32::consts::TAU;

/// Mono PCM samples per second produced by [`Mixer::render`].
pub const SAMPLE_RATE: u32 = 48_000;

/// A short impact or sweep, starting at the next rendered sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A 60 ms impact with a sharp initial burst.
    Lock,
    /// A 140 ms upward sweep.
    Clear,
    /// A 300 ms descending rumble.
    GameOver,
}

#[derive(Debug)]
struct Voice {
    position: u16,
    length: u16,
    start_hz: f32,
    end_hz: f32,
    noise_gain: f32,
    noise: u32,
}

impl Voice {
    fn new(cue: Cue) -> Self {
        let (length, start_hz, end_hz, noise_gain) = match cue {
            Cue::Lock => (2_880, 230.0, 55.0, 0.38),
            Cue::Clear => (6_720, 340.0, 2_100.0, 0.08),
            Cue::GameOver => (14_400, 165.0, 32.0, 0.22),
        };
        Self {
            position: 0,
            length,
            start_hz,
            end_hz,
            noise_gain,
            noise: 1,
        }
    }

    fn sample(&mut self) -> f32 {
        let frame = f32::from(self.position);
        let progress = frame / f32::from(self.length);
        let decay = 1.0 - progress;
        let attack = (frame / 24.0).min(1.0);
        // Integrate a linear frequency ramp so the sweep reaches its target pitch.
        let mean_hz = self.start_hz + 0.5 * (self.end_hz - self.start_hz) * progress;
        let phase = TAU * mean_hz * frame / SAMPLE_RATE as f32;
        self.noise = self
            .noise
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let noise = (self.noise >> 16) as f32 / 32_768.0 - 1.0;
        self.position += 1;
        attack * decay * decay * (0.55 * phase.sin() + self.noise_gain * noise * decay)
    }
}

/// A bounded mixer that allocates its voice pool at construction.
#[derive(Debug)]
pub struct Mixer {
    voices: Vec<Voice>,
    capacity: usize,
    volume: f32,
}

impl Mixer {
    /// Starts silent at full volume with room for `capacity` simultaneous cues.
    ///
    /// A capacity of zero rejects every cue.
    ///
    /// # Panics
    ///
    /// Panics if the voice pool would exceed `isize::MAX` bytes.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            voices: Vec::with_capacity(capacity),
            capacity,
            volume: 1.0,
        }
    }

    /// Starts a cue, returning `false` if full and leaving active voices intact.
    pub fn play(&mut self, cue: Cue) -> bool {
        if self.voices.len() == self.capacity {
            return false;
        }
        self.voices.push(Voice::new(cue));
        true
    }

    /// Sets linear gain, returning `false` without changing it for invalid values.
    ///
    /// Accepts finite values in `0.0..=1.0`. Muted voices continue to advance.
    pub fn set_volume(&mut self, volume: f32) -> bool {
        if !(0.0..=1.0).contains(&volume) {
            return false;
        }
        self.volume = volume;
        true
    }

    /// Stops all voices immediately and preserves the volume.
    pub fn clear(&mut self) {
        self.voices.clear();
    }

    /// Fills `output` with 48 kHz mono samples, continuing from the previous call.
    ///
    /// Applies volume to the sum, limits peaks to `-1.0..=1.0`, and writes
    /// silence where no voices remain. An empty slice advances no voices.
    pub fn render(&mut self, output: &mut [f32]) {
        output.fill(0.0);
        if self.voices.is_empty() {
            return;
        }
        self.voices.retain_mut(|voice| {
            let remaining = usize::from(voice.length - voice.position);
            for sample in output.iter_mut().take(remaining) {
                *sample += voice.sample();
            }
            voice.position < voice.length
        });
        for sample in output {
            *sample = (*sample * self.volume).clamp(-1.0, 1.0);
        }
    }
}
