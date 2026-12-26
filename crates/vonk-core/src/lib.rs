//! Simulation building blocks for the Vonk game engine.
//!
//! A game owns its clock, settings, identity domains, bus and persistence policy.
//! Linking the engine reads no environment variables and starts no clocks.
//! The `replay` example shows how to persist a confirmed game and restore it
//! on a fresh bus. Applications can also depend directly on individual crates.
//!
//! ```
//! # #[cfg(feature="simulation")]
//! # fn example() -> Result<(),Box<dyn std::error::Error>> {
//! use vonk_core::{event::Step, time::FixedStep};
//! let mut simulation = FixedStep::new(10, 4)?;
//! let ticks = simulation.advance(25)?;
//! assert_eq!(Step::new(u64::from(ticks), 0).tick, 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! # }
//! # #[cfg(feature="simulation")] example().unwrap();
//! ```
#![forbid(unsafe_code)]

#[cfg(feature = "presentation")]
pub use vonk_animation as animation;
#[cfg(feature = "platform")]
pub use vonk_app as app;
#[cfg(feature = "data")]
pub use vonk_asset as asset;
#[cfg(feature = "audio")]
pub use vonk_audio as audio;
#[cfg(feature = "rules")]
pub use vonk_board as board;
#[cfg(feature = "data")]
pub use vonk_checksum as checksum;
#[cfg(feature = "collection")]
pub use vonk_collection as collection;
#[cfg(feature = "collision")]
pub use vonk_collision as collision;
#[cfg(feature = "data")]
pub use vonk_config as config;
#[cfg(feature = "debug-tools")]
pub use vonk_debug as debug;
#[cfg(feature = "ecs")]
pub use vonk_ecs as ecs;
#[cfg(feature = "simulation")]
pub use vonk_event as event;
#[cfg(feature = "geometry")]
pub use vonk_geometry as geometry;
#[cfg(feature = "hierarchy")]
pub use vonk_hierarchy as hierarchy;
#[cfg(any(feature = "simulation", feature = "foundation"))]
pub use vonk_id as id;
#[cfg(feature = "platform")]
pub use vonk_input as input;
#[cfg(feature = "math")]
pub use vonk_math as math;
#[cfg(feature = "presentation")]
pub use vonk_particle as particle;
#[cfg(feature = "rules")]
pub use vonk_pathfinding as pathfinding;
#[cfg(feature = "physics")]
pub use vonk_physics as physics;
#[cfg(feature = "prefab")]
pub use vonk_prefab as prefab;
#[cfg(any(feature = "simulation", feature = "foundation"))]
pub use vonk_random as random;
#[cfg(feature = "session")]
pub use vonk_recording as recording;
#[cfg(feature = "presentation")]
pub use vonk_render as render;
#[cfg(feature = "platform")]
pub use vonk_runtime as runtime;
#[cfg(any(feature = "simulation", feature = "world"))]
pub use vonk_scene as scene;
#[cfg(feature = "rules")]
pub use vonk_score as score;
#[cfg(feature = "data")]
pub use vonk_serialization as serialization;
#[cfg(feature = "session")]
pub use vonk_session as session;
#[cfg(feature = "spatial")]
pub use vonk_spatial as spatial;
#[cfg(any(feature = "simulation", feature = "world"))]
pub use vonk_state as state;
#[cfg(feature = "data")]
pub use vonk_storage as storage;
#[cfg(feature = "string")]
pub use vonk_string as string;
#[cfg(feature = "presentation")]
pub use vonk_text as text;
#[cfg(feature = "tilemap")]
pub use vonk_tilemap as tilemap;
#[cfg(any(feature = "simulation", feature = "foundation"))]
pub use vonk_time as time;
#[cfg(feature = "platform")]
pub use vonk_ui as ui;
#[cfg(feature = "platform")]
pub use vonk_window as window;
