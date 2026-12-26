#![doc = include_str!("../README.md")]

use std::f64::consts::FRAC_1_SQRT_2;

/// A stateless gradient field identified by its algorithm and 64-bit seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise2 {
    /// Square cells with quintic interpolation between four corners.
    Perlin(u64),
    /// Triangular cells with radial falloff around three corners.
    Simplex(u64),
}

/// Relative scales and weights for [`Noise2::fractal`], checked on each call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fractal {
    /// Number of samples to combine, from 1 through 32.
    pub octaves: u8,
    /// Positive, finite lattice units per world unit for the first octave.
    pub frequency: f64,
    /// Positive, finite frequency multiplier between consecutive octaves.
    pub lacunarity: f64,
    /// Positive, finite amplitude multiplier between octaves, starting at unit amplitude.
    pub persistence: f64,
}

impl Noise2 {
    /// Samples a signed lattice position, returning a value in `[-1, 1]`.
    ///
    /// Returns `None` for nonfinite coordinates or if either lattice axis
    /// needs a corner outside `i32` after any simplex skew.
    #[must_use]
    pub fn sample(self, x: f64, y: f64) -> Option<f64> {
        let value = match self {
            Self::Perlin(seed) => perlin(mix(seed), x, y)?,
            Self::Simplex(seed) => simplex(mix(seed), x, y)?,
        };
        Some(value.clamp(-1.0, 1.0))
    }

    /// Returns the amplitude-weighted mean in `[-1, 1]` at a world position.
    ///
    /// Each octave uses the same seed. Returns `None` for invalid [`Fractal`]
    /// settings, nonfinite sums, frequency or weight overflow or underflow to
    /// zero, or if a scaled coordinate underflows to zero or fails [`Self::sample`].
    #[must_use]
    pub fn fractal(self, x: f64, y: f64, settings: Fractal) -> Option<f64> {
        let Fractal {
            octaves,
            mut frequency,
            lacunarity,
            persistence,
        } = settings;
        if !(1..=32).contains(&octaves)
            || ![frequency, lacunarity, persistence]
                .into_iter()
                .all(|v| v.is_finite() && v > 0.0)
        {
            return None;
        }

        let octave = |frequency: f64| {
            let (sx, sy) = (x * frequency, y * frequency);
            if (sx == 0.0 && x != 0.0) || (sy == 0.0 && y != 0.0) {
                return None;
            }
            self.sample(sx, sy)
        };
        let mut sum = octave(frequency)?;
        let mut amplitude = 1.0;
        let mut weight = 1.0;
        for _ in 1..octaves {
            frequency *= lacunarity;
            amplitude *= persistence;
            weight += amplitude;
            if frequency == 0.0 || amplitude == 0.0 || !weight.is_finite() {
                return None;
            }
            sum += amplitude * octave(frequency)?;
        }
        sum.is_finite().then(|| (sum / weight).clamp(-1.0, 1.0))
    }
}

fn cell(position: f64) -> Option<i32> {
    // Reserve room for the upper corner before converting to an integer.
    (f64::from(i32::MIN)..f64::from(i32::MAX))
        .contains(&position)
        .then(|| position.floor() as i32)
}

fn mix(mut bits: u64) -> u64 {
    // SplitMix64's finalizer fixes the gradient mapping across platforms and builds.
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    bits ^ (bits >> 31)
}

fn gradient_dot(key: u64, i: i32, j: i32, x: f64, y: f64) -> f64 {
    let packed = (u64::from(i.cast_unsigned()) << 32) | u64::from(j.cast_unsigned());
    match mix(key ^ packed) & 7 {
        0 => x,
        1 => (x + y) * FRAC_1_SQRT_2,
        2 => y,
        3 => (y - x) * FRAC_1_SQRT_2,
        4 => -x,
        5 => (-x - y) * FRAC_1_SQRT_2,
        6 => -y,
        _ => (x - y) * FRAC_1_SQRT_2,
    }
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}

fn perlin(key: u64, x: f64, y: f64) -> Option<f64> {
    let i = cell(x)?;
    let j = cell(y)?;
    let dx = x - f64::from(i);
    let dy = y - f64::from(j);
    let u = fade(dx);
    let row = |index, offset| {
        let left = gradient_dot(key, i, index, dx, offset);
        let right = gradient_dot(key, i + 1, index, dx - 1.0, offset);
        left + u * (right - left)
    };
    let bottom = row(j, dy);
    Some(bottom + fade(dy) * (row(j + 1, dy - 1.0) - bottom))
}

fn simplex(key: u64, x: f64, y: f64) -> Option<f64> {
    // (sqrt(3) - 1) / 2 and its inverse transform's (3 - sqrt(3)) / 6.
    const SKEW: f64 = 0.366_025_403_784_438_65;
    const UNSKEW: f64 = 0.211_324_865_405_187_1;
    let skew = (x + y) * SKEW;
    let i = cell(x + skew)?;
    let j = cell(y + skew)?;
    let unskew = (f64::from(i) + f64::from(j)) * UNSKEW;
    let dx = x - (f64::from(i) - unskew);
    let dy = y - (f64::from(j) - unskew);
    let (a, b) = if dx > dy { (1, 0) } else { (0, 1) };
    let corner = |a: i32, b: i32| {
        let shift = f64::from(a + b) * UNSKEW;
        let rx = dx - f64::from(a) + shift;
        let ry = dy - f64::from(b) + shift;
        let falloff = (0.5 - rx * rx - ry * ry).max(0.0);
        let squared = falloff * falloff;
        squared * squared * gradient_dot(key, i + a, j + b, rx, ry)
    };
    // Conventional 2D simplex gain for the fourth-power radial kernel.
    Some(70.0 * (corner(0, 0) + corner(a, b) + corner(1, 1)))
}
