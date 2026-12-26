# vonk

[![CI](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml)

Vonk is a Rust game engine. Use `vonk-core` for the game loop, input and
rendering, or depend on individual crates for collision detection, pathfinding
or replay.

[Quick start](#quick-start) · [Games](#games) · [Packages](#packages) ·
[Build a game](#reuse-the-game-systems) · [Imports](#imports) ·
[Examples](#try-the-examples) · [Verify changes](#verify-changes)

## Quick start

Use Rust 1.101 or newer. From the workspace root, run Emberfall's simulation,
drawing and replay checks without opening a window or installing SDL2:

```sh
cargo run --locked -p emberfall --no-default-features -- --headless
```

To play in a terminal, run `cargo run --locked -p lantern`. For windowed
games, see [Games](#games). To start a new project, use
[`vonk create`](crates/vonk-console/README.md).

## Render a 3D scene

```sh
cargo run --locked -p vonk-core --features render3d --example cube -- cube.ppm
```

This writes a textured cube to a new PPM file. Choose an unused filename
or omit the path to render in memory. The [3D guide](docs/3d.md) covers the
camera, depth testing, texture coordinates, collision queries and 2D overlays.

## Packages

Select a package name to open its README. Use hyphens in
[Cargo.toml](Cargo.toml) (`vonk-collection`) and underscores
in [Rust imports](#imports) (`vonk_collection::prelude::*`).

Each package has a `CHANGELOG.md` beside its `Cargo.toml`, including
[the engine](crates/vonk-core/CHANGELOG.md) and [games](games/relay/CHANGELOG.md).
`Unreleased` tracks changes for the next release. Dated development entries
refer to Git commits; their dates do not imply publication.

[Foundations](#foundations) · [Geometry and collision](#geometry-and-collision) ·
[Simulation](#simulation) · [Game rules](#game-rules) ·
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
| [vonk-spatial](crates/vonk-spatial/README.md) | Grids and indexes using `vonk_math` and `vonk_geometry`. |
| [vonk-collision](crates/vonk-collision/README.md) | 2D and 3D convex collision queries and linear casts. |
| [vonk-physics](crates/vonk-physics/README.md) | Fixed-step gravity, forces, impulses and contact response for circles and axis-aligned boxes. |

### Simulation

| Package | Purpose |
|---|---|
| [vonk-ecs](crates/vonk-ecs/README.md) | Entity handles, typed components, queries, scheduled systems and deferred commands. |
| [vonk-event](crates/vonk-event/README.md) | Typed facts, independent readers and step-based delivery. |
| [vonk-hierarchy](crates/vonk-hierarchy/README.md) | ECS parent links, cycle checks and inherited affine transforms. |
| [vonk-prefab](crates/vonk-prefab/README.md) | Reusable trees of typed ECS components. |
| [vonk-scene](crates/vonk-scene/README.md) | Scene stack with load, pause, resume and unload hooks. |
| [vonk-recording](crates/vonk-recording/README.md) | Confirmed streams, snapshots, replay, [file formats](crates/vonk-recording/FORMAT.md), in-memory storage and optional SQLite. |
| [vonk-session](crates/vonk-session/README.md) | Seeded simulations, ordered command recording, portable saves and independent playback. |
| [vonk-state](crates/vonk-state/README.md) | Guarded state transitions. |

### Game rules

| Package | Purpose |
|---|---|
| [vonk-board](crates/vonk-board/README.md) | Cell placement, four-way neighbors and stable row compaction. |
| [vonk-pathfinding](crates/vonk-pathfinding/README.md) | Shortest next step using `vonk-board` neighbor order to break ties. |
| [vonk-score](crates/vonk-score/README.md) | Ranking and personal records backed by `vonk-storage` and `vonk-serialization`. |
| [vonk-tilemap](crates/vonk-tilemap/README.md) | Sparse layers, atlas frames, tick-based animation and four-way autotiling. |

### Data and persistence

| Package | Purpose |
|---|---|
| [vonk-asset](crates/vonk-asset/README.md) | Named resources with bounded loading. |
| [vonk-checksum](crates/vonk-checksum/README.md) | Incremental CRC-32C shared by records and event streams. No runtime dependencies. |
| [vonk-config](crates/vonk-config/README.md) | Typed settings, defaults, validation and environment overrides. |
| [vonk-serialization](crates/vonk-serialization/README.md) | Bounded binary records, version checks and schema migrations. |
| [vonk-storage](crates/vonk-storage/README.md) | Game directories, bounded reads and locked file replacement. |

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
| [vonk-window](crates/vonk-window/README.md) | Optional SDL2 desktop window, platform events, RGB presentation and audio output. |

### Engine and tools

| Package | Purpose |
|---|---|
| [vonk-core](crates/vonk-core/README.md) | Engine entry point for simulation, persistence, input and presentation. |
| [vonk-console](crates/vonk-console/README.md) | Create a desktop game and restart it after successful edits. |
| [vonk-debug](crates/vonk-debug/README.md) | Timing overlays, debug shapes, single-step controls and replay inspection. |
| [vonk-sandbox](crates/vonk-sandbox/README.md) | Minimal executable that depends only on `vonk-core`. |

### Games

Download a game for **macOS 11+ (Apple Silicon)**, **Linux (x86-64, glibc 2.34+)**
or **Windows (x86-64)**. Extract the whole archive and run the executable inside.
Lantern runs in the terminal. The other games include [SDL2](crates/vonk-window/NOTICES.md).
Select a game's name for controls. The [release notes](https://github.com/jeroengerits/vonk/releases/tag/games-6dd1301)
include launch instructions and checksums.

| Game | macOS | Linux | Windows |
|---|---|---|---|
| [Abyss](games/abyss/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/abyss-windows-x64.zip) |
| [Emberfall](games/emberfall/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/emberfall-windows-x64.zip) |
| [Lantern](games/lantern/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/lantern-windows-x64.zip) |
| [Night Relay](games/relay/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/relay-windows-x64.zip) |
| [Ricochet](games/ricochet/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/ricochet-windows-x64.zip) |
| [Starbounder](games/starbounder/README.md) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-macos-arm64.tar.gz) | [tar.gz](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-linux-x64.tar.gz) | [zip](https://github.com/jeroengerits/vonk/releases/download/games-6dd1301/starbounder-windows-x64.zip) |

#### Build from source

For windowed games on macOS, run `brew install sdl2 pkgconf`. On other
platforms, install CMake and a C compiler to build the bundled SDL2.

| Game | Goal | Run from the workspace root |
|---|---|---|
| [Abyss](games/abyss/README.md) | Salvage a deep-sea relic and bring it home. | `cargo run --locked -p abyss` |
| [Emberfall](games/emberfall/README.md) | Guide falling embers into complete rows in a nine-column kiln. | `cargo run --locked -p emberfall` |
| [Lantern](games/lantern/README.md) | Escape the mine in as few turns as possible. | `cargo run --locked -p lantern` |
| [Neon Descent](games/neon-descent/README.md) | Race through rotating gates in a 3D tunnel. | `cargo run --locked --release -p neon-descent` |
| [Night Relay](games/relay/README.md) | Play a paddle match against the CPU or a local opponent. | `cargo run --locked -p relay` |
| [Ricochet](games/ricochet/README.md) | Break 125 bricks across three stages. | `cargo run --locked -p ricochet` |
| [Starbounder](games/starbounder/README.md) | Navigate three asteroid fields before running out of fuel. | `cargo run --locked -p starbounder` |

## Sprites, developer tools and entities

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

Enable `vonk-core/gpu` on SDL2 desktop targets to try `runtime::present_scene`.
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

Launch the ball, press Up for timings, L for collision shapes and S for brick
candidates. Press R to pause, Down to advance one tick and R to resume.
For a reproducible saved-game inspection, see [Lantern](games/lantern/README.md).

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

`vonk-core` enables `standard` by default. For example, a game can import
`use vonk_core::{board, runtime, session, storage};` without extra features.
For a smaller build, set `default-features = false` and select features from
the [manifest](crates/vonk-core/Cargo.toml).

| `vonk-core` feature | Enables |
|---|---|
| `standard` | `foundation`, `simulation`, `data`, `presentation`, `audio`, `platform`, `rules`, `session`, `physics` and `tilemap`. |
| `foundation` | Collection, ID, math, random, string and time utilities without the event bus. |
| `collection`, `string` | Independent features for iterator extensions (`vonk_core::collection::prelude::*`) and text helpers (`vonk_core::string`). |
| `simulation` | Live events, time, IDs, randomness, state and scenes. |
| `session` | `simulation` plus `vonk_core::recording` and `vonk_core::session`. |
| `platform` | Runtime, application loop, input, menus and window types. |
| `rules` | Board operations, pathfinding and in-memory rankings. Add `data` to persist scores. |
| `data` | Settings, serialization, storage, assets and `vonk_core::checksum`. |
| `collision`, `spatial` | Independent features that each include `geometry` and `math`. |
| `render3d` | `presentation`, `math` and [software 3D rendering](docs/3d.md). |
| `world` | ECS, hierarchy, prefabs, scenes, state, physics and tilemaps without a runtime or renderer. |
| `presentation` | Animation, particles, rendering and bitmap text. |
| `audio` | Standalone mono mixing. With `platform` it adds mixer controls; with `desktop` it also enables device playback. |
| `full` | `standard`, `world`, `collision`, `spatial`, `render3d`, `gpu` and `debug-tools`. Requires the [desktop prerequisites](#games). |
| `desktop` | Windowed gameplay with SDL2 and input events. `standard` includes `audio`; when disabling defaults, add `audio` explicitly for sound. |
| `gpu` | `desktop` plus [native scene presentation](#optional-native-presentation) with an RGB fallback. |
| `debug-tools` | [Debug overlays and replay inspection](#debugging-and-replay) through `vonk_core::debug`. |
| `ecs`, `hierarchy`, `prefab` | [Entity storage, parenting and construction](#optional-ecs), each including the preceding features. |

1. Implement `session::Simulation` with a seed, stable IDs and a reversible
   byte code per action. [Emberfall's adapter](games/emberfall/src/session.rs)
   separates those decisions from gameplay. Each successful `Session::tick`
   records one batch, including ticks with no input.
2. Implement `runtime::Application` and pass ordered events to `runtime::advance`.
   Enable `vonk-core/desktop` to use `runtime::run` with a window and a `View`.
   The game chooses whether elapsed time or a player action triggers a tick.
3. Use `Session::save` for runs and `score::record` for personal bests.
   Give each game its own directory, command schema and four-byte score tag.
   [Lantern](games/lantern/src/main.rs) shows how to minimize turns and
   reconstruct a saved game without disturbing the live run.

## Imports

Add each library you use as a direct dependency. `vonk_math::prelude` brings
common scene types and `ApproxEq` into scope. Pair it with `vonk_geometry::prelude::*`
for common query traits. Import concrete shapes and indexes explicitly.

| Operation | Crate | Examples |
|---|---|---|
| Live game notifications | `vonk_event::prelude::*` | `EventBus`, `Step`, `Start`, `ChannelConfig`, `Subscription` |
| Simulation time | `vonk_time` | `Clock`, `FixedStep`, `Timer` |
| Identity and lifetime | `vonk_id` | `Id<T>`, `IdGenerator<T>`, `Handle<T>`, `HandlePool<T>` |
| Game settings | `vonk_config` | `Settings`, `resolve`, `from_env`, `from_process` |
| Byte integrity | `vonk_checksum` | `crc32c` |
| Confirmed records | `vonk_recording` | `stream`, `snapshot`, `replay`, `store` |
| Save data | `vonk_serialization` | `Encoder`, `Decoder`, `encode`, `decode`, `Migration` |
| Engine imports | `vonk_core` | `time`, `id`, `config`, `event`, `serialization` |
| Sprites and scenes | `vonk_render` | `Canvas`, `Texture`, `Atlas`, `Camera`, `Scene` |
| 3D frames (`render3d`) | `vonk_render` | `Canvas3`, `Vertex3`, `Texture` |
| 3D transforms | `vonk_math` | `Point3`, `Vector3`, `UnitQuaternion`, `Transform3`, `Matrix4`, `Projection3` |
| 3D shapes and picking | `vonk_geometry` | `Sphere`, `Aabb3`, `Ray3`, `TriangleMesh`, `Frustum` |
| 3D candidates and contacts | `vonk_spatial`, `vonk_collision` | `Bvh<3>`, `Octree`, `SpatialQuery` |
| Debugging and replay | `vonk_debug` | `Controls`, `DrawList`, `Metrics`, `Inspector` |
| Entities and systems | `vonk_ecs` | `World`, `Entity`, `Commands`, `Phase`, `Schedule` |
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

From the workspace root, substitute the package and example names in this
command. Examples that check results with assertions may finish silently.

```sh
cargo run --locked -p vonk-collision --example contacts
```

| Package | Example | What it demonstrates |
|---|---|---|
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

- [Math](crates/vonk-math/README.md): check coordinate conventions, transformation order and numerical limits.
- [Geometry](crates/vonk-geometry/README.md#geometry-capabilities): look up supported shape queries, operand pairs and sample inputs.
- [Spatial storage](crates/vonk-spatial/README.md#choosing-spatial-storage): compare indexes by update strategy, storage and query cost.
- [Collision](crates/vonk-collision/README.md): choose a query for convex shapes and interpret contact results.
- [Strings](crates/vonk-string/README.md): format labels and sort numbered animation frames.
- [Collections](crates/vonk-collection/README.md#choosing-an-operation): choose an iterator operation for grouping, selection or ranking.

Generate the API reference locally with `cargo xdocs --open`. Select a crate
in the sidebar or open `target/doc/<crate>/index.html`, for example
`target/doc/vonk_collision/index.html` or `target/doc/vonk_geometry/index.html`.

## Verify changes

See the [CI guide](.github/CI.md) for tool requirements, coverage reports,
dependency policy, API compatibility and how to rerun a failed job locally.

For one package, run `cargo test --locked -p vonk-collection` with the
appropriate package name. For workspace checks, use the [Cargo aliases](.cargo/config.toml):

| Command | Checks |
|---|---|
| `cargo fmt --all -- --check` | Formatting |
| `bash .github/check-test-targets.sh` | Test registration (requires Bash and `jq`) |
| `cargo xtest` | Library, binary and integration tests |
| `cargo xdoctest` | Rustdoc examples |
| `cargo xcheck` | Compilation of all targets, including examples |
| `cargo xlint` | Clippy with warnings denied |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo xdocs` | Documentation, missing public docs and broken Rustdoc links |
