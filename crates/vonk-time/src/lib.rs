#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod clock;
mod fixed;
mod timer;

pub use clock::{Clock, ClockError, ClockState};
pub use fixed::{FixedStep, FixedStepError, FixedStepState};
pub use timer::{Timer, TimerError, TimerState};
