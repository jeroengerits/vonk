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

pub use vonk_animation as animation;
pub use vonk_board as board;
#[cfg(feature = "debug-tools")]
pub use vonk_debug as debug;
#[cfg(feature = "ecs")]
pub use vonk_ecs as ecs;
#[cfg(feature = "ecs")]
pub use vonk_hierarchy as hierarchy;
pub use vonk_particle as particle;
pub use vonk_pathfinding as pathfinding;
pub use vonk_physics as physics;
#[cfg(feature = "ecs")]
pub use vonk_prefab as prefab;
pub use vonk_runtime as runtime;
pub use vonk_scene as scene;
pub use vonk_score as score;
pub use vonk_session as session;
pub use vonk_storage as storage;
pub use vonk_tilemap as tilemap;

pub use vonk_app as app;
pub use vonk_asset as asset;
pub use vonk_audio as audio;
#[cfg(feature = "render3d")]
pub use vonk_collision as collision;
pub use vonk_config as config;
pub use vonk_event as event;
#[cfg(feature = "render3d")]
pub use vonk_geometry as geometry;
pub use vonk_id as id;
pub use vonk_input as input;
#[cfg(feature = "render3d")]
pub use vonk_math as math;
pub use vonk_random as random;
pub use vonk_render as render;
pub use vonk_serialization as serialization;
#[cfg(feature = "render3d")]
pub use vonk_spatial as spatial;
pub use vonk_state as state;
pub use vonk_text as text;
pub use vonk_time as time;
pub use vonk_ui as ui;
pub use vonk_window as window;
