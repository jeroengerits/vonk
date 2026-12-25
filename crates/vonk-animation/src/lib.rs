//! Sample animations from elapsed ticks without owning a clock.
//!
//! ```
//! use vonk_animation::{frame, Mode};
//! assert_eq!(frame(13, 3, 4, Mode::Repeat), 0);
//! ```
#![forbid(unsafe_code)]
/// Behavior after the last frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Hold the last frame.
    Once,
    /// Restart at frame zero.
    Repeat,
}
/// Samples a zero-based frame. Empty or zero-duration sequences return zero.
pub const fn frame(elapsed: u64, period: u64, count: u32, mode: Mode) -> u32 {
    if period == 0 || count == 0 {
        return 0;
    }
    let index = elapsed / period;
    match mode {
        Mode::Once if index >= count as u64 => count - 1,
        Mode::Once => index as u32,
        Mode::Repeat => (index % count as u64) as u32,
    }
}
/// Curve for interpolating scalar values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Cubic smoothstep with zero velocity at both ends.
    Smooth,
}
/// Interpolates scalar endpoints, clamping progress to the unit interval.
pub fn tween(start: f32, end: f32, progress: f32, easing: Easing) -> f32 {
    let t = progress.clamp(0., 1.);
    let t = match easing {
        Easing::Linear => t,
        Easing::Smooth => t * t * (3. - 2. * t),
    };
    start * (1. - t) + end * t
}
