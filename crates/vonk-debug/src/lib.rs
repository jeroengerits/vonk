//! Optional tools for observing game state without modifying simulation input.
#![forbid(unsafe_code)]
mod controls;
mod draw;
mod metrics;
mod overlay;
mod replay;
pub use controls::{Action, Advance, Controls};
pub use draw::{DrawList, Shape};
pub use metrics::{Metrics, Sample};
pub use overlay::overlay;
pub use replay::{Inspector, Mismatch, diagnostics};
