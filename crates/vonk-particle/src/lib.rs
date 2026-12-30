//! Sample pixel particles and schedule world emitters at arbitrary replay ticks.
//!
//! Use `position` for a one-shot spark and `repeating` for a looping effect.
//! Keep offsets stable across frames so rewinding to a tick reproduces the same
//! pattern.
//!
//! ```
//! let spark = vonk_particle::Particle {origin:[5,9], velocity:[1,-2], lifetime:4};
//! assert_eq!(spark.position(2), Some([7,5]));
//! ```
#![forbid(unsafe_code)]

/// Editable screen-space effect sampled at 60 ticks per second.
///
/// Edits apply to the entire effect at the requested tick, including older births.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Emitter {
    /// Births per second. Zero disables emission.
    pub rate: u16,
    /// Exclusive lifetime in ticks, at least one.
    pub lifetime: u16,
    /// Top-left pixel at birth, positive Y down.
    pub origin: [i32; 2],
    /// Pixel displacement per tick.
    pub velocity: [i16; 2],
    /// Maximum absolute random velocity offset on each axis.
    pub spread: [u16; 2],
    /// Stable variation across births.
    pub seed: u32,
    /// Straight RGBA at birth and expiry.
    pub color: [[u8; 4]; 2],
    /// Square side lengths at birth and expiry, in pixels.
    pub size: [u16; 2],
}

impl Default for Emitter {
    fn default() -> Self {
        Self {
            rate: 60,
            lifetime: 30,
            origin: [0; 2],
            velocity: [0, -1],
            spread: [0; 2],
            seed: 0,
            color: [[255; 4], [255, 255, 255, 0]],
            size: [4, 0],
        }
    }
}

/// A 60 Hz world-space emitter of camera-facing squares with linear motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldEmitter {
    /// Births per second. Zero disables emission.
    pub rate: u16,
    /// Exclusive lifetime in ticks.
    pub lifetime: u16,
    /// World coordinates of the center at birth.
    pub origin: [f32; 3],
    /// World displacement per tick.
    pub velocity: [f32; 3],
    /// Nonnegative maximum random velocity offset per axis.
    pub spread: [f32; 3],
    /// Stable variation across births.
    pub seed: u32,
    /// Straight RGBA at birth and expiry.
    pub color: [[u8; 4]; 2],
    /// Nonnegative world-space side lengths at birth and expiry.
    pub size: [f32; 2],
    /// Projected side limit in pixels (1–1,024), also used for frame budgeting.
    pub max_pixels: u16,
}

impl Default for WorldEmitter {
    fn default() -> Self {
        Self {
            rate: 60,
            lifetime: 30,
            origin: [0.; 3],
            velocity: [0.; 3],
            spread: [0.; 3],
            seed: 0,
            color: Emitter::default().color,
            size: [0.1, 0.],
            max_pixels: 128,
        }
    }
}

impl WorldEmitter {
    /// Computes the live range with the same absolute tick schedule as [`Emitter::frame`].
    ///
    /// Returns `None` for invalid schedules, pixel caps, nonfinite components,
    /// magnitudes over one million world units, or negative sizes or spread.
    #[must_use]
    pub fn frame(&self, tick: u64) -> Option<Emission> {
        if !(1..=1024).contains(&self.max_pixels)
            || self
                .origin
                .iter()
                .chain(&self.velocity)
                .any(|x| !x.is_finite() || x.abs() > 1_000_000.)
            || self
                .size
                .iter()
                .chain(&self.spread)
                .any(|x| !(0.0..=1_000_000.).contains(x))
        {
            return None;
        }
        schedule(self.rate, self.lifetime, tick)
    }
}

/// Compact emission schedule shared with the GPU vertex shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emission {
    /// Number of live instances, oldest first.
    pub count: u32,
    /// Fractional birth accumulator in sixtieths.
    pub phase: u32,
    /// Cumulative birth count modulo 2³².
    pub births: u32,
}

/// One visible particle's raster parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    /// Top-left pixel before clipping.
    pub position: [i32; 2],
    /// Square side length in pixels.
    pub size: u16,
    /// Straight RGBA.
    pub color: [u8; 4],
}

impl Emitter {
    /// Returns the live window after this tick's births, independent of previous frames.
    ///
    /// Returns `None` for zero lifetime, over 65,536 simultaneous particles,
    /// origins beyond ±1,000,000, speed including spread above 128 pixels per
    /// axis per tick or sides over 1,024 pixels.
    #[must_use]
    pub fn frame(&self, tick: u64) -> Option<Emission> {
        if self.origin.iter().any(|v| v.unsigned_abs() > 1_000_000)
            || self
                .velocity
                .into_iter()
                .zip(self.spread)
                .any(|(v, s)| v.unsigned_abs().saturating_add(s) > 128)
            || self.size.iter().any(|&s| s > 1024)
        {
            return None;
        }
        schedule(self.rate, self.lifetime, tick)
    }

    /// Samples a live instance by index, returning `None` outside the frame.
    #[must_use]
    pub fn sample(&self, tick: u64, index: u32) -> Option<Sample> {
        let frame = self.frame(tick)?;
        if index >= frame.count {
            return None;
        }
        let back = frame.count - 1 - index;
        let age = (frame.phase + 60 * back) / u32::from(self.rate);
        let id = frame.births.wrapping_sub(back + 1);
        let mut state = self.seed ^ id;
        let position = std::array::from_fn(|i| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let spread = i32::from(self.spread[i]);
            let jitter = (state >> 16) as i32 % (2 * spread + 1) - spread;
            self.origin[i] + (i32::from(self.velocity[i]) + jitter) * age as i32
        });
        let life = u32::from(self.lifetime);
        let mix = |a: u32, b: u32| (a * (life - age) + b * age) / life;
        Some(Sample {
            position,
            size: mix(self.size[0].into(), self.size[1].into()) as u16,
            color: std::array::from_fn(|i| {
                mix(self.color[0][i].into(), self.color[1][i].into()) as u8
            }),
        })
    }
}

fn schedule(rate: u16, lifetime: u16, tick: u64) -> Option<Emission> {
    let rate = u128::from(rate);
    let life = u128::from(lifetime);
    if life == 0 || (rate * life).div_ceil(60) > 65_536 {
        return None;
    }
    let elapsed = u128::from(tick) + 1;
    let total = elapsed * rate;
    let births = total / 60;
    let expired = elapsed.saturating_sub(life) * rate / 60;
    Some(Emission {
        count: (births - expired) as u32,
        phase: (total % 60) as u32,
        births: births as u32,
    })
}

/// A linear particle with an exclusive lifetime and saturating pixel coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Particle {
    /// Starting x and y.
    pub origin: [i32; 2],
    /// Pixel displacement per tick.
    pub velocity: [i32; 2],
    /// Number of visible ticks.
    pub lifetime: u32,
}
impl Particle {
    /// Returns the position while alive.
    pub fn position(&self, age: u32) -> Option<[i32; 2]> {
        (age < self.lifetime).then(|| {
            std::array::from_fn(|i| {
                let v = i64::from(self.origin[i]) + i64::from(self.velocity[i]) * i64::from(age);
                v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            })
        })
    }
    /// Recycles at expiry with a per-particle phase offset. Zero lifetime stays invisible.
    pub fn repeating(&self, tick: u64, offset: u32) -> Option<[i32; 2]> {
        let period = u64::from(self.lifetime);
        let age = (tick.checked_rem(period)? + u64::from(offset)) % period;
        self.position(age as u32)
    }
}
