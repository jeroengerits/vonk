//! Simulation building blocks for the Vonk game engine.
//!
//! A game owns its clock, settings, identity domains, bus and persistence policy.
//! Linking the engine reads no environment variables and starts no clocks.
//! The `replay` example shows how to persist a confirmed game and restore it
//! on a fresh bus. Applications can also depend directly on individual crates.
//!
//! ```
//! use vonk_core::{event::Step, time::FixedStep};
//! let mut simulation = FixedStep::new(10, 4)?;
//! let ticks = simulation.advance(25)?;
//! assert_eq!(Step::new(u64::from(ticks), 0).tick, 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![forbid(unsafe_code)]

pub use vonk_config as config;
pub use vonk_event as event;
pub use vonk_id as id;
pub use vonk_serialization as serialization;
pub use vonk_time as time;
