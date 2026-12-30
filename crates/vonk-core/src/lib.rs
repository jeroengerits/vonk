//! Game loop, simulation, rendering and persistence for Vonk games.
//!
//! The default `standard` feature includes the following `simulation` APIs.
//! Supply elapsed nanoseconds from your own clock or a recording. With a
//! 10 ns step, 25 ns produces two ticks and leaves 5 ns for the next update.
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

#[cfg(feature = "ability")]
pub mod ability;

#[cfg(feature = "simulation")]
pub mod environment;

#[cfg(feature = "scripting")]
pub mod script;

#[cfg(feature = "procedural")]
pub mod procedural;

#[cfg(feature = "timeline")]
pub mod timeline;

#[cfg(feature = "streaming")]
pub mod streaming;
#[cfg(feature = "streaming")]
pub mod vegetation;
#[cfg(feature = "terrain")]
pub mod water;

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
#[cfg(feature = "camera")]
pub use vonk_camera as camera;
#[cfg(feature = "data")]
pub use vonk_checksum as checksum;
#[cfg(feature = "chunk")]
pub use vonk_chunk as chunk;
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
#[cfg(feature = "field")]
pub use vonk_field as field;
#[cfg(feature = "flow")]
pub use vonk_flow as flow;
#[cfg(feature = "geometry")]
pub use vonk_geometry as geometry;
#[cfg(feature = "graph")]
pub use vonk_graph as graph;
#[cfg(feature = "hierarchy")]
pub use vonk_hierarchy as hierarchy;
#[cfg(any(feature = "simulation", feature = "foundation"))]
pub use vonk_id as id;
#[cfg(feature = "platform")]
pub use vonk_input as input;
#[cfg(feature = "ledger")]
pub use vonk_ledger as ledger;
#[cfg(feature = "math")]
pub use vonk_math as math;
#[cfg(feature = "network")]
pub use vonk_network as network;
#[cfg(feature = "noise")]
pub use vonk_noise as noise;
#[cfg(feature = "presentation")]
pub use vonk_particle as particle;
#[cfg(any(feature = "rules", feature = "ai"))]
pub use vonk_pathfinding as pathfinding;
#[cfg(feature = "physics")]
pub use vonk_physics as physics;
#[cfg(feature = "placement")]
pub use vonk_placement as placement;
#[cfg(feature = "prefab")]
pub use vonk_prefab as prefab;
#[cfg(any(feature = "simulation", feature = "foundation"))]
pub use vonk_random as random;
#[cfg(feature = "session")]
pub use vonk_recording as recording;
#[cfg(feature = "region")]
pub use vonk_region as region;
#[cfg(feature = "presentation")]
pub use vonk_render as render;
#[cfg(feature = "resource")]
pub use vonk_resource as resource;
#[cfg(feature = "routing")]
pub use vonk_routing as routing;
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
#[cfg(feature = "multiplayer")]
pub use vonk_session::multiplayer;
#[cfg(feature = "replication")]
pub mod replication;
#[cfg(feature = "snap")]
pub use vonk_snap as snap;
#[cfg(feature = "spatial")]
pub use vonk_spatial as spatial;
#[cfg(feature = "spline")]
pub use vonk_spline as spline;
#[cfg(any(feature = "simulation", feature = "world"))]
pub use vonk_state as state;
#[cfg(feature = "data")]
pub use vonk_storage as storage;
#[cfg(feature = "string")]
pub use vonk_string as string;
#[cfg(feature = "terrain")]
pub use vonk_terrain as terrain;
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
