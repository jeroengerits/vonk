//! Deterministic typed components for single-threaded games.
//!
//! ```
//! use vonk_ecs::World;
//! let mut world = World::default();
//! let player = world.spawn()?;
//! world.insert(player, 100u16)?;
//! assert_eq!(world.get::<u16>(player), Some(&100));
//! # Ok::<(), vonk_ecs::Error>(())
//! ```
#![forbid(unsafe_code)]
mod commands;
mod entity;
mod query;
mod schedule;
mod storage;
mod world;
pub use commands::Commands;
pub use entity::Entity;
pub use schedule::{Phase, Schedule};
pub use world::{Error, World};
