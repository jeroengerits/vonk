//! Optional tools for observing game state without modifying simulation input.
//!
//! Route debugger actions through [`Controls`] before advancing the game clock.
//! While paused, [`Advance::Steps`] delivers only the requested fixed updates.
//! The first elapsed interval after resuming is discarded so the game does
//! not catch up on wall time spent inspecting a frame.
//!
//! Apply controls before advancing the game. Keep debugger actions out of the
//! gameplay command batch so stepping through a replay preserves its recorded
//! input.
//!
//! ```
//! use vonk_debug::{Action, Advance, Controls};
//!
//! let mut controls = Controls::default();
//! controls.apply(Action::Pause);
//! controls.apply(Action::Step);
//! assert_eq!(controls.advance(500_000_000), Advance::Steps(1));
//! assert_eq!(controls.advance(500_000_000), Advance::Steps(0));
//!
//! controls.apply(Action::Resume);
//! assert_eq!(controls.advance(500_000_000), Advance::Elapsed(0));
//! assert_eq!(controls.advance(16_000_000), Advance::Elapsed(16_000_000));
//! ```
//!
//! Use [`Metrics`] and [`overlay`] for frame timing, [`DrawList`] for world
//! geometry and [`Inspector`] to examine a recorded simulation.
#![forbid(unsafe_code)]
mod controls;
mod draw;
mod metrics;
mod overlay;
mod profile;
mod replay;
pub use controls::{Action, Advance, Controls};
pub use draw::{DrawList, Shape};
pub use metrics::{Metrics, Sample};
pub use overlay::overlay;
pub use profile::Profile;
pub use replay::{Inspector, Mismatch, diagnostics};
