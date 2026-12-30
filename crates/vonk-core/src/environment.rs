//! Fixed-tick sunlight and weather for simulation and rendering.
//!
//! ```
//! use vonk_core::environment::{Environment, Weather};
//! let mut sky = Environment::new(86400).unwrap();
//! sky.transition(Weather::Storm, 60);
//! sky.advance(30);
//! assert_eq!(sky.sample().rain, 0.5);
//! ```

/// Target conditions for a weather transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    /// Full sunlight with light atmospheric haze.
    Clear,
    /// Diffuse lighting under cloud cover.
    Overcast,
    /// Dense, dry fog.
    Mist,
    /// Heavy rain and reduced daylight.
    Storm,
}

impl Weather {
    fn conditions(self) -> Conditions {
        let (cloud, density, rain) = match self {
            Self::Clear => (0., 0.008, 0.),
            Self::Overcast => (0.7, 0.035, 0.),
            Self::Mist => (0.55, 0.16, 0.),
            Self::Storm => (1., 0.085, 1.),
        };
        Conditions {
            cloud,
            density,
            rain,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Conditions {
    cloud: f32,
    density: f32,
    rain: f32,
}

/// Linear RGB lighting, atmospheric extinction and normalized precipitation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atmosphere {
    /// Unit direction toward the sun in a Y-up world.
    pub to_light: [f32; 3],
    /// Direct sunlight, zero below twilight.
    pub directional: [f32; 3],
    /// Indirect illumination including nighttime skylight.
    pub ambient: [f32; 3],
    /// Horizon and fog color.
    pub sky: [f32; 3],
    /// Fog extinction per world unit.
    pub density: f32,
    /// Rain intensity from zero to one for game and particle systems.
    pub rain: f32,
}

/// A replayable clock and weather transition. Clone to checkpoint both.
#[derive(Clone, Debug)]
pub struct Environment {
    day: u64,
    tick: u64,
    start: Conditions,
    target: Conditions,
    elapsed: u32,
    duration: u32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Environment {
    /// Starts at clear midnight. Returns `None` for a zero-length day.
    pub fn new(ticks_per_day: u64) -> Option<Self> {
        let clear = Weather::Clear.conditions();
        (ticks_per_day != 0).then_some(Self {
            day: ticks_per_day,
            tick: 0,
            start: clear,
            target: clear,
            elapsed: 0,
            duration: 0,
        })
    }
    /// Ticks since the most recent midnight.
    pub fn tick(&self) -> u64 {
        self.tick
    }
    /// Advances both clocks, including across day boundaries and large skips.
    pub fn advance(&mut self, ticks: u64) {
        self.tick = ((u128::from(self.tick) + u128::from(ticks)) % u128::from(self.day)) as u64;
        self.elapsed = self
            .elapsed
            .saturating_add(u32::try_from(ticks).unwrap_or(u32::MAX))
            .min(self.duration);
    }
    /// Blends from current conditions over the given ticks. Zero switches instantly.
    pub fn transition(&mut self, weather: Weather, ticks: u32) {
        self.start = self.conditions();
        self.target = weather.conditions();
        self.elapsed = 0;
        self.duration = ticks;
    }
    fn conditions(&self) -> Conditions {
        if self.elapsed == self.duration {
            return self.target;
        }
        let t = smooth(self.elapsed as f32 / self.duration as f32);
        let (a, b) = (self.start, self.target);
        Conditions {
            cloud: mix(a.cloud, b.cloud, t),
            density: mix(a.density, b.density, t),
            rain: mix(a.rain, b.rain, t),
        }
    }
    /// Samples without advancing. Sunrise and sunset occur at quarter and three-quarter day.
    pub fn sample(&self) -> Atmosphere {
        let phase = self.tick as f64 / self.day as f64;
        let (up, east) = ((phase - 0.25) * std::f64::consts::TAU).sin_cos();
        let up = up as f32;
        let c = self.conditions();
        let day = smooth((up + 0.12) / 0.42);
        let warm = 1. - smooth(up.abs() / 0.38);
        let sun = smooth((up + 0.04) / 0.48) * (1. - 0.96 * c.cloud) * 4.;
        let sky = std::array::from_fn(|i| {
            let clear = mix([0.009, 0.018, 0.055][i], [0.28, 0.62, 1.25][i], day);
            let horizon = mix(clear, [1.15, 0.28, 0.09][i], warm);
            mix(
                horizon,
                [0.46, 0.53, 0.62][i] * (0.035 + day) * (1. - 0.7 * c.rain),
                c.cloud,
            )
        });
        Atmosphere {
            to_light: [east as f32, up, 0.],
            directional: [sun, sun * (1. - 0.53 * warm), sun * (1. - 0.83 * warm)],
            ambient: sky.map(|v| 0.012 + 0.55 * v),
            sky,
            density: c.density,
            rain: c.rain,
        }
    }
}
