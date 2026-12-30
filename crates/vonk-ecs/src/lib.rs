//! Deterministic typed components for single-threaded games.
//!
//! Use `World::get_mut` to edit an existing component immediately. Queue
//! structural changes when the current query must finish observing the original
//! entity set.
//!
//! ```
//! use vonk_ecs::World;
//! let mut world = World::default();
//! let entity = world.spawn()?;
//! world.insert(entity, 100u16)?;
//! assert_eq!(world.get::<u16>(entity), Some(&100));
//! # Ok::<(), vonk_ecs::Error>(())
//! ```
#![forbid(unsafe_code)]
mod commands;
mod entity;
mod query;
mod schedule;
mod storage;
#[cfg(feature = "tasks")]
mod tasks;
mod world;
pub use commands::Commands;
pub use entity::Entity;
pub use schedule::{Phase, PluginError, Schedule};
#[cfg(feature = "tasks")]
pub use tasks::{TaskError, Tasks};
pub use world::{Error, World};
