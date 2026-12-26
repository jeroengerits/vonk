# vonk

[![CI](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml/badge.svg)](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml)

Vonk is a Rust game engine for 2D and 3D games. Use `vonk-core` for the game
loop, input, rendering and audio, or depend on individual crates for collision
detection, pathfinding or replay.

[Quick start](#quick-start) · [Games](#games) · [Packages](#packages) ·
[Build a game](#reuse-the-game-systems) · [Examples](#try-the-examples)

[2D rendering](#sprites-developer-tools-and-entities) · [3D rendering](#render-a-3d-scene) ·
[Imports](#imports) · [API guides](#find-an-operation) · [Verify changes](#verify-changes)

## Quick start

To play without building anything, choose a [game download](#downloads).
To work from source, use **Rust 1.101 or newer** and run the commands below
from the workspace root.

Try Emberfall's simulation, drawing and replay checks without a window or SDL2:

```sh
cargo run --locked -p emberfall --no-default-features -- --headless
```

The check drops two clusters, renders an RGB frame and reports `replay matched`.

- **Play in a terminal:** `cargo run --locked -p lantern`
- **Run a windowed game:** [Install the desktop prerequisites](#build-from-source).
- **Write a game:** [Choose engine features](#reuse-the-game-systems) and follow a working example.
- **Generate a prototype:** [`vonk create`](crates/vonk-console/README.md) uses
  the Codex CLI and saves each project under `generated/`. Review the console's
  provider and execution permissions before starting.

## Render a 3D scene

```sh
cargo run --locked -p vonk-core --features render3d --example cube -- cube.ppm
```

This renders a textured cube in software without opening a window.
Choose an unused filename for the PPM file
or omit the path to render in memory. The [3D guide](docs/3d.md) covers the
camera, depth testing, texture coordinates, collision queries and 2D overlays.

For a playable example, install the [desktop prerequisites](#build-from-source)
and launch [Neon Descent](games/neon-descent/README.md):

```sh
cargo run --locked --release -p neon-descent
```

Press **Enter** to launch, steer with **← / →** and collect three gold crystals
to activate a shielded boost with **Space**. The [renderer](games/neon-descent/src/screen.rs)
shows how to draw the tunnel, gates and ship with `Canvas3`, then overlay the
score and hull indicators.

## Packages

The [workspace](Cargo.toml) contains 56 engine and tool packages and
[seven games](#games). Select a package name for its setup, examples and API.
Use hyphens in
[Cargo.toml](Cargo.toml) (`vonk-collection`) and underscores
in [Rust imports](#imports) (`vonk_collection::prelude::*`).

Each package has a `CHANGELOG.md` beside its `Cargo.toml`, including
[the engine](crates/vonk-core/CHANGELOG.md) and [games](games/relay/CHANGELOG.md).
`Unreleased` tracks changes for the next release. Dated development entries
refer to Git commits; their dates do not imply publication.

[Foundations](#foundations) · [Geometry and collision](#geometry-and-collision) ·
[Simulation](#simulation) · [World building and infrastructure](#world-building-and-infrastructure) ·
[Game rules](#game-rules) ·
[Data and persistence](#data-and-persistence) · [Presentation](#presentation) ·
[Application and platform](#application-and-platform) ·
[Engine and tools](#engine-and-tools) · [Games](#games)

### Foundations

| Package | Purpose |
|---|---|
| [vonk-collection](crates/vonk-collection/README.md) | Iterator extensions for grouping, indexing, selection, sets and ranking. No runtime dependencies. |
| [vonk-id](crates/vonk-id/README.md) | Typed persistent IDs and reusable generational handles. |
| [vonk-math](crates/vonk-math/README.md) | Coordinates, transformations, interpolation and fixed-size linear algebra. No runtime dependencies. |
| [vonk-random](crates/vonk-random/README.md) | Seeded random draws, state restoration, shuffling and `ShuffleBag` previews. |
| [vonk-string](crates/vonk-string/README.md) | UTF-8 text, label templates, wildcard matching and natural sorting. No runtime dependencies. |
| [vonk-time](crates/vonk-time/README.md) | Scaled clocks, pause, timers and fixed simulation steps. |

### Geometry and collision

| Package | Purpose |
|---|---|
| [vonk-geometry](crates/vonk-geometry/README.md) | Planar and solid shapes, meshes, frusta, rays and grid traversal. |
| [vonk-spatial](crates/vonk-spatial/README.md) | Grids, bounding volume hierarchies, spatial hashes and other indexes for finding candidates. |
| [vonk-collision](crates/vonk-collision/README.md) | 2D and 3D convex collision queries and linear casts. |
| [vonk-physics](crates/vonk-physics/README.md) | 2D rigid bodies, gravity, forces, impulses and contact response for circles and axis-aligned boxes. |

### Simulation

| Package | Purpose |
|---|---|
| [vonk-ecs](crates/vonk-ecs/README.md) | Entity handles, typed components, queries, scheduled systems and deferred commands. |
| [vonk-event](crates/vonk-event/README.md) | Typed events, independent readers, step-based delivery and trace comparisons. |
| [vonk-hierarchy](crates/vonk-hierarchy/README.md) | ECS parent links, cycle checks and inherited affine transforms. |
| [vonk-prefab](crates/vonk-prefab/README.md) | Reusable trees of typed ECS components. |
| [vonk-scene](crates/vonk-scene/README.md) | Scene stack with load, pause, resume and unload hooks. |
| [vonk-recording](crates/vonk-recording/README.md) | Confirmed streams, snapshots, replay, [file formats](crates/vonk-recording/FORMAT.md), in-memory storage and optional SQLite. |
| [vonk-session](crates/vonk-session/README.md) | Seeded simulations, ordered command recording, portable saves and independent playback. |
| [vonk-state](crates/vonk-state/README.md) | Guarded state transitions. |

### World building and infrastructure

These modules are individually selectable through `vonk-core`. For example,
enable `network`, `graph` and `routing` to edit road junctions and calculate
trips. Add `flow` to allocate capacity on the same roads.

| Package | Purpose |
|---|---|
| [vonk-camera](crates/vonk-camera/README.md) | Orbit, pan, zoom and project a map in perspective or orthographic view. |
| [vonk-chunk](crates/vonk-chunk/README.md) | Partition signed cell coordinates, load sparse chunks and track changed keys. |
| [vonk-field](crates/vonk-field/README.md) | Sample scalar and vector fields, diffuse scalar influence and normalize heatmaps. |
| [vonk-flow](crates/vonk-flow/README.md) | Distribute supply over directed capacity limits and report shortages and bottlenecks. |
| [vonk-graph](crates/vonk-graph/README.md) | Store weighted edges, test reachability and find connected components. |
| [vonk-ledger](crates/vonk-ledger/README.md) | Record income, expenses and transfers in integer units. |
| [vonk-network](crates/vonk-network/README.md) | Edit planar junctions and segments while preserving unaffected handles. |
| [vonk-noise](crates/vonk-noise/README.md) | Sample seeded Perlin, simplex and fractal noise in two dimensions. |
| [vonk-placement](crates/vonk-placement/README.md) | Preview rotated cell footprints with bounds, occupancy and custom checks. |
| [vonk-region](crates/vonk-region/README.md) | Test containment and adjacency and split convex districts. |
| [vonk-resource](crates/vonk-resource/README.md) | Produce, consume and convert bounded resource quantities atomically. |
| [vonk-routing](crates/vonk-routing/README.md) | Find and cache complete least-cost trips with edge restrictions. |
| [vonk-snap](crates/vonk-snap/README.md) | Snap edits to grid lines, angles, vertices and sampled curves. |
| [vonk-spline](crates/vonk-spline/README.md) | Sample planar Bézier and Catmull–Rom segments by parameter or distance. |
| [vonk-terrain](crates/vonk-terrain/README.md) | Query heights and slopes, deform terrain and simulate erosion. |

### Game rules

| Package | Purpose |
|---|---|
| [vonk-board](crates/vonk-board/README.md) | Cell placement, four-way neighbors and stable row compaction. |
| [vonk-pathfinding](crates/vonk-pathfinding/README.md) | Find the next step on a shortest path using board neighbors or a custom neighbor function. |
| [vonk-score](crates/vonk-score/README.md) | Rank scores or times and save personal bests with the `persistence` feature. |
| [vonk-tilemap](crates/vonk-tilemap/README.md) | Sparse layers, atlas frames, tick-based animation and four-way autotiling. |

### Data and persistence

| Package | Purpose |
|---|---|
| [vonk-asset](crates/vonk-asset/README.md) | Named resources with bounded loading. |
| [vonk-checksum](crates/vonk-checksum/README.md) | Incremental CRC-32C shared by records and event streams. No runtime dependencies. |
| [vonk-config](crates/vonk-config/README.md) | Typed settings, defaults, validation and environment overrides. |
| [vonk-serialization](crates/vonk-serialization/README.md) | Bounded binary records, version checks and schema migrations. |
| [vonk-storage](crates/vonk-storage/README.md) | Game directories, bounded reads, locked updates and validated file replacement. |

### Presentation

| Package | Purpose |
|---|---|
| [vonk-animation](crates/vonk-animation/README.md) | Frame selection, looping and scalar easing. |
| [vonk-audio](crates/vonk-audio/README.md) | Bounded mono mixer, configurable sweeps, noise and tones. |
| [vonk-particle](crates/vonk-particle/README.md) | Tick-based motion, expiry and recycling for pixel effects. |
| [vonk-render](crates/vonk-render/README.md) | RGB24 canvas, RGBA textures, sprites, layered scenes and optional depth-tested 3D triangles. |
| [vonk-text](crates/vonk-text/README.md) | Bitmap font decoding, measurement and drawing. |
| [vonk-ui](crates/vonk-ui/README.md) | Menu selection, navigation, vertical layouts and hit testing. |

### Application and platform

| Package | Purpose |
|---|---|
| [vonk-app](crates/vonk-app/README.md) | Fixed updates, catch-up limits and clock-independent pause, mute, restart and shutdown controls. |
| [vonk-input](crates/vonk-input/README.md) | Button bindings, ordered presses and tick-based repeats. |
| [vonk-runtime](crates/vonk-runtime/README.md) | Event dispatch, headless updates and optional desktop presentation and audio. |
| [vonk-window](crates/vonk-window/README.md) | Platform events, SDL2 windows, RGB frames, optional native scene presentation and audio output. |

### Engine and tools

| Package | Purpose |
|---|---|
| [vonk-core](crates/vonk-core/README.md) | Engine entry point for simulation, persistence, input and presentation. |
| [vonk-console](crates/vonk-console/README.md) | Generate a standalone desktop game with Codex, test edits and restart after successful checks. |
| [vonk-debug](crates/vonk-debug/README.md) | Timing overlays, debug shapes, single-step controls and replay inspection. |
| [vonk-sandbox](crates/vonk-sandbox/README.md) | Minimal executable that depends only on `vonk-core`. |

### Games

All seven games can be [built from source](#build-from-source).
The [games-6dd1301 release](https://github.com/jeroengerits/vonk/releases/tag/games-6dd1301)
includes six of them. To play [Neon Descent](#render-a-3d-scene), build it from source.

#### Downloads

Download a game for **macOS 11+ (Apple Silicon)**, **Linux (x86-64, glibc 2.34+)**
or **Windows (x86-64)**. Extract the whole archive and run the executable inside.
Lantern runs in the terminal. The other games include [SDL2](crates/vonk-window/NOTICES.md).
Select a game's name for controls. The release notes include launch instructions
and checksums.

| Game | macOS | Linux | Windows |
|---|---|---|---|
| [Abyss](games/abyss/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-windows-x64.zip) |
| [Emberfall](games/emberfall/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-windows-x64.zip) |
| [Lantern](games/lantern/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-windows-x64.zip) |
| [Night Relay](games/relay/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-windows-x64.zip) |
| [Ricochet](games/ricochet/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-windows-x64.zip) |
| [Starbounder](games/starbounder/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-windows-x64.zip) |

#### Build from source

- **Lantern** runs in a terminal with Rust alone.
- **Windowed games on macOS:** run `brew install sdl2 pkgconf`.
- **Windowed games on Linux and Windows:** install CMake and a C compiler
  to build the bundled SDL2. See [desktop setup](crates/vonk-window/README.md#open-a-desktop-window)
  for linking and distribution notes.

| Game | Goal | Run from the workspace root |
|---|---|---|
| [Abyss](games/abyss/README.md) | Retrieve the gold ring at 1,592 m and return to the surface. | `cargo run --locked -p abyss` |
| [Emberfall](games/emberfall/README.md) | Clear adjacent rows in a 9 × 16 kiln for a heat bonus. | `cargo run --locked -p emberfall` |
| [Lantern](games/lantern/README.md) | Grab the key and escape the guardian in as few turns as possible. | `cargo run --locked -p lantern` |
| [Neon Descent](games/neon-descent/README.md) | Race through rotating gates in a 3D tunnel. | `cargo run --locked --release -p neon-descent` |
| [Night Relay](games/relay/README.md) | Play the CPU or a local opponent, then replay the match. | `cargo run --locked -p relay` |
| [Ricochet](games/ricochet/README.md) | Break 125 bricks across three stages. | `cargo run --locked -p ricochet` |
| [Starbounder](games/starbounder/README.md) | Navigate three asteroid fields before running out of fuel. | `cargo run --locked -p starbounder` |

## Sprites, developer tools and entities

Run the 2D renderer on its own:

```sh
cargo run --locked -p vonk-render --example sprites
```

The [sprite example](crates/vonk-render/examples/sprites.rs) compares complete RGB frames
without opening a window. Supply decoded straight-alpha RGBA8 to `Texture::new`.
`Atlas` validates regions and borrows the texture. Select frames by simulation tick,
then push images and solid rectangles into `Scene`. Lower layers draw first and ties
preserve submission order. `clear()` reuses queue capacity. The RGB result per channel
is `(src * alpha + dst * (255 - alpha) + 127) / 255` using integer division.

`Camera` maps its world center to the viewport center. Coordinates increase right
and down. Positive angles rotate the world clockwise in radians; zoom is pixels per
world unit. Drawing inverse-projects pixel centers `(x + 0.5, y + 0.5)` and floors
source coordinates for nearest sampling. Use `world` for picking, `screen` for
projection, and draw the HUD directly on `Canvas` after the world pass.

### Optional native presentation

Enable `vonk-core/gpu` on SDL2 desktop targets to try `runtime::present_scene`
for 2D scenes. The [3D renderer](#render-a-3d-scene) uses `render3d` independently.
It requests acceleration and retries with SDL's software renderer if initialization
fails. The prototype submits an identity-camera scene at logical resolution with
opaque rectangles and unscaled images from one RGBA atlas. It uploads at most
1024 × 1024 × 4 bytes per frame and reuses the native texture. The normal call
avoids readback. The desktop parity test permits one level of error per RGB channel
for blending and checks layer order and clipping.

Pass a scratch canvas matching the logical window size. A `true` result means SDL
accepted the scene, including on an SDL software driver. Scaling, multiple atlases,
drawable size changes, reset renderers and native submission failures use the RGB
fallback and return `false` on success. Reopen the window to retry after a device reset.
If SDL cannot present either path, the error reaches the caller. The existing
`View::pixels` loop and headless rendering remain available.

### Debugging and replay

`vonk-core/debug-tools` exports `debug`. To try it in [Ricochet](games/ricochet/README.md):

```sh
cargo run --locked -p ricochet --features sprites,debug-tools,ecs
```

Press Space to launch the ball, Up for timings, L for collision shapes and S for brick
candidates. Press R to pause, Down to advance one tick and R to resume.
To inspect a saved run, see [Lantern](games/lantern/README.md).
To compare a live run with playback without a window, try the
[recording examples](#try-the-examples).

### Optional ECS

Enable `ecs` for entity storage, `hierarchy` for parenting or `prefab` for
reusable entity trees. Each feature includes the preceding ones. The
[platform example](crates/vonk-core/examples/platform.rs) loads a scene,
spawns a prefab, turns solid tiles into fixed bodies and follows a child
marker as its parent lands. Run it headlessly:

```sh
cargo run --locked -p vonk-core --features prefab --example platform
```

`scene`, `physics` and `tilemap` are available through `vonk-core` by default.
Use `vonk_math::Affine2` as the local transform component. Apply scene changes
between updates, and call `physics::step` once per fixed update. The solver
uses a single discrete pass over body pairs; choose a step small enough to
keep moving bodies from crossing obstacles between samples.

The [arena example](crates/vonk-ecs/examples/arena.rs) applies damage in slot
order and queues defeated entities for removal during Cleanup. It checks
replay and restoration tick by tick. See [vonk-ecs](crates/vonk-ecs/README.md)
for command visibility and the state to save alongside `World::snapshot()`.

## Reuse the game systems

Start with [vonk-core](crates/vonk-core/README.md) for a game that combines
several systems. For a single algorithm, see the [direct imports](#imports).

`vonk-core` enables `standard` by default. For example, a game can import
`use vonk_core::{board, runtime, session, storage};` without extra features.
For a smaller build, set `default-features = false` and select features from
the [manifest](crates/vonk-core/Cargo.toml).

Try these builds independently to see which features your project needs:

```sh
cargo check --locked -p vonk-core --no-default-features --features session,data
cargo check --locked -p vonk-core --no-default-features --features world
cargo check --locked -p vonk-core --features desktop,render3d
```

The first supports recording and saves, the second supports entity trees and
physics, and the third adds a window and 3D rendering to the defaults.
Only the third requires [desktop setup](#build-from-source).

### Engine features

| `vonk-core` feature | Enables |
|---|---|
| `standard` | `foundation`, `simulation`, `data`, `presentation`, `audio`, `platform`, `rules`, `session`, `physics` and `tilemap`. |
| `foundation` | Collection, ID, math, random, string and time utilities without the event bus. |
| `math` | Points, vectors, matrices, transforms and projections. |
| `collection`, `string` | Independent features for iterator extensions (`vonk_core::collection::prelude::*`) and text helpers (`vonk_core::string`). |
| `simulation` | Live events, time, IDs, randomness, state and scenes. |
| `session` | `simulation` plus `vonk_core::recording` and `vonk_core::session`. |
| `platform` | Runtime, application loop, input, menus and window types. |
| `rules` | Board operations, pathfinding and in-memory rankings. Add `data` to persist scores. |
| `data` | Settings, serialization, storage, assets and `vonk_core::checksum`. |
| `geometry` | `math` plus shapes, geometric algorithms and query traits. |
| `collision`, `spatial` | Independent features that each include `geometry` and `math`. |
| `physics` | `math` and 2D body simulation. |
| `tilemap` | Tile layers, animation frames and autotiling. |
| `render3d` | `presentation`, `math` and [software 3D rendering](docs/3d.md). |
| `world` | ECS, hierarchy, prefabs, scenes, state, physics and tilemaps without a runtime or renderer. |
| `presentation` | Animation, particles, rendering and bitmap text. |
| `audio` | Standalone mono mixing. With `platform` it adds mixer controls; with `desktop` it also enables device playback. |
| `camera`, `field`, `network`, `region`, `snap`, `spline` | Each enables its namesake module and `math`. |
| `chunk`, `flow`, `graph`, `ledger`, `noise`, `placement`, `resource`, `routing`, `terrain` | Each enables just its namesake module. |
| `full` | `standard`, `world`, `collision`, `spatial`, `render3d`, `gpu`, `debug-tools` and all [world building and infrastructure](#world-building-and-infrastructure) features. Requires the [desktop prerequisites](#build-from-source). |
| `desktop` | Windowed gameplay with SDL2 and input events. `standard` includes `audio`; when disabling defaults, add `audio` explicitly for sound. |
| `gpu` | `desktop` plus [native scene presentation](#optional-native-presentation) with an RGB fallback. |
| `debug-tools` | [Debug overlays and replay inspection](#debugging-and-replay) through `vonk_core::debug`. |
| `ecs`, `hierarchy`, `prefab` | [Entity storage, parenting and construction](#optional-ecs), each including the preceding features. |

### Connect input, simulation and replay

1. Implement `runtime::Application` and pass ordered events to `runtime::advance`.
   Enable `desktop` to use `runtime::run` with a window and a `View`.
   [Neon Descent](games/neon-descent/src/game.rs) uses a fixed clock, handles
   focus loss and passes steering input to its [simulation](games/neon-descent/src/flight.rs).
2. For replay, implement `session::Simulation` with a seed, stable IDs and a reversible
   byte code per action. [Emberfall's adapter](games/emberfall/src/session.rs)
   separates those decisions from gameplay. Each successful `Session::tick`
   records one batch, including ticks with no input.
3. Use `Session::save` for runs and `score::record` for personal bests.
   Give each game its own directory, command schema and four-byte score tag.
   [Lantern](games/lantern/src/main.rs) shows how to minimize turns and
   reconstruct a saved game without disturbing the live run.

## Imports

When using `vonk-core`, import enabled modules through `vonk_core`, for
example `use vonk_core::render::Canvas;`. To use the individual crate paths
below, add those crates as direct dependencies. `vonk_math::prelude` brings
common scene types and `ApproxEq` into scope. Pair it with `vonk_geometry::prelude::*`
for common query traits. Import concrete shapes and indexes explicitly.

| Operation | Import path | Examples |
|---|---|---|
| Application lifecycle | `vonk_app` | `App`, `Lifecycle` |
| Map editing | `vonk_camera`, `vonk_snap`, `vonk_spline`, `vonk_placement`, `vonk_region` | Orbit a site, snap a road, check a building footprint. |
| World data | `vonk_chunk`, `vonk_field`, `vonk_noise`, `vonk_terrain` | Generate an elevation map and update local influence. |
| Infrastructure | `vonk_network`, `vonk_graph`, `vonk_routing`, `vonk_flow` | Edit junctions, route trips and distribute supplies. |
| Accounting | `vonk_resource`, `vonk_ledger` | Convert stock and post payments. |
| Loop and presentation | `vonk_runtime` | `Application`, `advance`, `View`, `run` (`desktop`) |
| Platform events and windows | `vonk_window` | `Event`, `Window` (`desktop`) |
| Input and menus | `vonk_input`, `vonk_ui` | `Button`, `Key`, `Input`; `Menu`, `vertical` |
| Live game notifications | `vonk_event::prelude::*` | `EventBus`, `Step`, `Start`, `ChannelConfig`, `Subscription` |
| Simulation time | `vonk_time` | `Clock`, `FixedStep`, `Timer` |
| Seeded choices | `vonk_random` | `Random`, `ShuffleBag` |
| Identity and lifetime | `vonk_id` | `Id<T>`, `IdGenerator<T>`, `Handle<T>`, `HandlePool<T>` |
| Game settings | `vonk_config` | `Settings`, `resolve`, `from_env`, `from_process` |
| Assets and file updates | `vonk_asset`, `vonk_storage` | `Assets`; `directory`, `read`, `update`, `replace_checked` |
| Byte integrity | `vonk_checksum` | `crc32c` |
| Confirmed records | `vonk_recording` | `stream`, `snapshot`, `replay`, `store` |
| Record and replay a simulation | `vonk_session` | `Simulation`, `Session`, `Playback`, `CommandTape` |
| Scores and personal bests | `vonk_score` | `Order`, `rank`, `load` and `record` (`persistence`) |
| Save data | `vonk_serialization` | `Encoder`, `Decoder`, `encode`, `decode`, `Migration` |
| Engine imports | `vonk_core` | `time`, `id`, `config`, `event`, `serialization` |
| Sprites and scenes | `vonk_render` | `Canvas`, `Texture`, `Atlas`, `Camera`, `Scene` |
| Tile layers | `vonk_tilemap` | `Tile`, `TileMap` |
| Motion and effects | `vonk_animation`, `vonk_particle` | `Mode`, `Easing`, `tween`; `Particle` |
| Bitmap text | `vonk_text` | `Font`, `FONT` |
| Sound effects | `vonk_audio` | `Mixer`, `Cue`, `Tone` |
| 3D frames (`render3d`) | `vonk_render` | `Canvas3`, `Vertex3`, `Texture` |
| 3D transforms | `vonk_math` | `Point3`, `Vector3`, `UnitQuaternion`, `Transform3`, `Matrix4`, `Projection3` |
| 3D shapes and picking | `vonk_geometry` | `Sphere`, `Aabb3`, `Ray3`, `TriangleMesh`, `Frustum` |
| 3D candidates and contacts | `vonk_spatial`, `vonk_collision` | `Bvh<3>`, `Octree`, `SpatialQuery` |
| Debugging and replay | `vonk_debug` | `Controls`, `DrawList`, `Metrics`, `Inspector` |
| Entities and systems | `vonk_ecs` | `World`, `Entity`, `Commands`, `Phase`, `Schedule` |
| Entity trees | `vonk_hierarchy`, `vonk_prefab` | `reparent`, `world_transform`; `Prefab` |
| Scenes and guarded transitions | `vonk_scene`, `vonk_state` | `SceneStack`, `Transition`; `State` |
| Board rules and routing | `vonk_board`, `vonk_pathfinding` | `fits`, `compact_rows`, `neighbors`; `next_step`, `next_step_by` |
| 2D body simulation | `vonk_physics` | `Body`, `Collider`, `step` |
| Core types, functions and prelude | `vonk_math` | `Scalar`, `Point2`, `Vector2`, `Matrix2`, `Transform2`, `Isometry2`, `Interval`, `ApproxEq` |
| Shapes and intersection results | `vonk_geometry` | `Aabb2`, `Ray2`, `Circle`, `Triangle2`, `Polygon`, `SegmentIntersection` |
| Common query and measurement traits, including implementations on math types | `vonk_geometry::prelude::*` | `Distance`, `Contains`, `BoundingVolume`, `Transformable`, `RayCast`, `ShapeCast` |
| Geometry algorithms and failures | `vonk_geometry` | `dda2`, `bresenham`, `simplify_polyline2`, `delaunay2`, `marching_squares`, `GeometryError` |
| Storage, indexes and failures | `vonk_spatial` | `Grid2`, `Bvh`, `KdTree`, `SpatialHash`, `SweepAndPrune`, `SpatialError` |
| Shared box queries and mutations | `vonk_spatial` | `AabbQuery`, `MutableSpatialIndex` |
| Convex collision detection | `vonk_collision` | `Query::shape_cast_vector`, `Penetration::try_translation_vector`, `RayHit::try_point`, `ClosestPoints::try_points`, `CollisionError` |
| Text and labels | `vonk_string` | `slice_chars`, `truncate_chars`, `reverse_chars`, `collapse_whitespace`, `to_snake_case`, `to_kebab_case`, `ellipsize`, `format_named` |
| Asset names | `vonk_string` | `matches_wildcard`, `natural_cmp`, `split_numeric_suffix` |
| Iterator queries | `vonk_collection::prelude::*` | `group_by_key`, `try_key_by`, `duplicates_by`, `sole`, `difference`, `top_by` |

### Example: narrow a ray query to exact hits

For a ray query, build a bounding volume hierarchy (BVH) from pairs of
object IDs and boxes. A candidate ID means the ray intersects the box.
Test the corresponding shape before reporting a hit. Here the ray crosses
a corner of the circle's bounding box. The ray follows the line `x + y = 1.5`,
which stays more than one unit from the origin, so it misses the circle.

```rust
use vonk_geometry::{Aabb2, Circle, Ray2};
use vonk_math::{Point2, Vector2};
use vonk_spatial::Bvh;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circle = Circle::try_new(Point2::ORIGIN, 1.).ok_or("circle")?;
    let bounds = Aabb2::try_new(Point2::new(-1., -1.), Point2::new(1., 1.))
        .ok_or("bounds")?;
    let tree = Bvh::<2>::try_new(&[(17, bounds)])?;
    let ray = Ray2::try_new(Point2::new(0., 1.5), Vector2::new(1., -1.)).ok_or("ray")?;
    assert_eq!(tree.ray_candidates(ray), [17]);
    assert_eq!(circle.ray_intersection(ray), None);
    Ok(())
}
```

Import `vonk_geometry::Distance` for `point.distance_to(&other)`. The inherent
`point.distance(other)` method needs only `vonk_math`.

## Try the examples

Use the package and example names in the table below. Keep default features
enabled unless a command says otherwise. Examples that check results with
assertions may finish silently.

```sh
cargo run --locked -p vonk-collision --example contacts
cargo run --locked -p vonk-core --features collision,spatial --example replay
```

The `save_load` example requires a backend argument after `--`. Both commands
save a run, restore it and check a corrected branch:

```sh
cargo run --locked -p vonk-recording --no-default-features --example save_load -- memory
cargo run --locked -p vonk-recording --features sqlite --example save_load -- sqlite
```

| Package | Example | What it demonstrates |
|---|---|---|
| `vonk-render` | [sprites](crates/vonk-render/examples/sprites.rs) | Compare rendered RGB frames without opening a window. |
| `vonk-core` | [platform](crates/vonk-core/examples/platform.rs) | Follow a child marker as a body lands on a tile platform. Add `--features prefab`. |
| `vonk-ecs` | [arena](crates/vonk-ecs/examples/arena.rs) | Apply damage, defer removals and verify restored state. |
| `vonk-event` | [headless](crates/vonk-event/examples/headless.rs) | Check what audio and frame readers receive across ticks. |
| `vonk-recording` | [record_replay](crates/vonk-recording/examples/record_replay.rs) | Compare a full replay with restoration from a snapshot. |
| `vonk-recording` | [save_load](crates/vonk-recording/examples/save_load.rs) | Save and reopen a session using one of the backend commands above. |
| `vonk-collision` | [contacts](crates/vonk-collision/examples/contacts.rs) | Separate overlapping boxes and find the earliest hit during a sweep. |
| `vonk-math` | [coordinates](crates/vonk-math/examples/coordinates.rs) | Interpolate over a triangle and convert the sample position to polar coordinates. |
| `vonk-core` | [cube](crates/vonk-core/examples/cube.rs) | Render a textured cube with `--features render3d`. |
| `vonk-math` | [least_squares](crates/vonk-math/examples/least_squares.rs) | Fit a line and check the rank of the design matrix. |
| `vonk-geometry` | [geometry](crates/vonk-geometry/examples/geometry.rs) | Query shapes in the plane. |
| `vonk-geometry` | [algorithms](crates/vonk-geometry/examples/algorithms.rs) | Build a convex hull and partition a rectangle. |
| `vonk-spatial` | [spatial](crates/vonk-spatial/examples/spatial.rs) | Find ray candidates with a 2D BVH. |
| `vonk-collection` | [inventory](crates/vonk-collection/examples/inventory.rs) | Count loot by item. |
| `vonk-collection` | [entities](crates/vonk-collection/examples/entities.rs) | Rank team members by health. |
| `vonk-collection` | [assets](crates/vonk-collection/examples/assets.rs) | Detect duplicate or missing asset keys. |
| `vonk-time` | [deadline](crates/vonk-time/examples/deadline.rs) | Reproduce an alarm under different frame schedules. |
| `vonk-id` | [identity](crates/vonk-id/examples/identity.rs) | Restore an allocator and reject stale handles. |
| `vonk-config` | [session](crates/vonk-config/examples/session.rs) | Validate settings from the process environment. |
| `vonk-serialization` | [upgrade](crates/vonk-serialization/examples/upgrade.rs) | Migrate an older record and write the current schema. |
| `vonk-core` | [replay](crates/vonk-core/examples/replay/main.rs) | Restore a [checkpoint](docs/foundations.md) and compare state and trace. Add `--features collision,spatial` for collision and index queries. |

## Find an operation

- [Rendering](crates/vonk-render/README.md) and [3D](docs/3d.md): draw sprites, project triangles and add a HUD.
- [Runtime](crates/vonk-runtime/README.md): dispatch input, advance time and present a frame.
- [Replay](docs/foundations.md) and [recording](crates/vonk-recording/README.md#saving-and-reopening-a-session): check compatibility and reopen saved runs.
- [Entities](crates/vonk-ecs/README.md) and [hierarchies](crates/vonk-hierarchy/README.md): schedule changes and resolve world transforms.
- [Math](crates/vonk-math/README.md): check coordinate conventions, transformation order and numerical limits.
- [Geometry](crates/vonk-geometry/README.md#geometry-capabilities): look up supported shape queries, operand pairs and sample inputs.
- [Spatial storage](crates/vonk-spatial/README.md#choosing-spatial-storage): compare indexes by update strategy, storage and query cost.
- [Collision](crates/vonk-collision/README.md): choose a query for convex shapes and interpret contact results.
- [Strings](crates/vonk-string/README.md): format labels and sort numbered animation frames.
- [Collections](crates/vonk-collection/README.md#choosing-an-operation): choose an iterator operation for grouping, selection or ranking.

Generate the API reference locally with `cargo xdocs --open`. For optional
APIs, install the [desktop prerequisites](#build-from-source) and use
`cargo xdocs --all-features --open`. Select a crate
in the sidebar or open `target/doc/<crate>/index.html`, for example
`target/doc/vonk_collision/index.html` or `target/doc/vonk_geometry/index.html`.

## Verify changes

See the [CI guide](.github/CI.md) for tool requirements, coverage reports,
dependency policy, API compatibility and how to rerun a failed job locally.

Start with the affected package. For example, these commands test the 3D
rasterizer, the game that uses it and both recording configurations:

```sh
cargo test --locked -p vonk-render --features render3d --test raster
cargo test --locked -p neon-descent
cargo test --locked -p vonk-recording --no-default-features
cargo test --locked -p vonk-recording --features sqlite
```

For workspace checks, install the [desktop prerequisites](#build-from-source).
The [Cargo aliases](.cargo/config.toml) use the checked-in lockfile.

| Command | Checks |
|---|---|
| `cargo fmt --all -- --check` | Formatting |
| `bash .github/check-test-targets.sh` | Test registration (requires Bash and `jq`) |
| `cargo xtest` | Library, binary and integration tests |
| `cargo xdoctest` | Rustdoc examples |
| `cargo xcheck` | Compilation of all targets, including examples |
| `cargo xlint` | Clippy with warnings denied |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo xdocs` | Documentation, missing public docs and broken Rustdoc links |
| `bash .github/ci/architecture.sh` | Package dependency rules and isolated feature combinations |
| `bash .github/ci/dependencies.sh` | Advisories, dependency bans, sources, unused dependencies and licenses |
| `bash .github/ci/quality.sh` | Formatting, test registration, architecture checks, all-feature Clippy and documentation |

CI runs the test matrix on Linux, macOS and Windows. For the operating system
and feature combinations used by each job, see [what runs](.github/CI.md#what-runs).
