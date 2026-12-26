# vonk

[![CI](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml)

**Small spark. Infinite worlds.**

Vonk is a modular Rust engine for 2D and 3D games. Start with `vonk-core` for a game
loop, input and rendering, or use individual crates for tasks such as collision
detection, pathfinding and replay.

[Quick start](#quick-start) · [Games](#games) · [Packages](#packages) ·
[Build a game](#reuse-the-game-systems) · [Imports](#imports) ·
[Examples](#try-the-examples) · [Verify changes](#verify-changes)

## Quick start

Use Rust 1.101 or newer. From the workspace root, run Emberfall's simulation,
drawing and replay checks without opening a window or installing SDL2:

```sh
cargo run --locked -p emberfall --no-default-features -- --headless
```

To play, choose a [desktop game](#games). To build your own, follow
[Reuse the game systems](#reuse-the-game-systems) or use
[Vonk Console](crates/vonk-console/README.md) to generate a project with `vonk create`.

## Render a 3D scene

```sh
cargo run --locked -p vonk-core --features render3d --example cube -- cube.ppm
```

This writes a textured cube to a new RGB image without opening a window. Omit
the output path for a headless check. The [3D guide](docs/3d.md) covers the
camera, depth testing, texture coordinates, collision queries and 2D overlays.

## Packages

Cargo package names use hyphens (`vonk-collection`). Rust imports use underscores
(`vonk_collection::prelude::*`). The groups below follow the workspace
[manifest](Cargo.toml). See [Imports](#imports) for public entry points.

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
| [vonk-random](crates/vonk-random/src/lib.rs) | Seeded random draws, state restoration, shuffling and `ShuffleBag` previews. |
| [vonk-string](crates/vonk-string/README.md) | UTF-8 text, label templates, wildcard matching and natural sorting. No runtime dependencies. |
| [vonk-time](crates/vonk-time/README.md) | Scaled clocks, pause, timers and fixed simulation steps. |

### Geometry and collision

| Package | Purpose |
|---|---|
| [vonk-geometry](crates/vonk-geometry/README.md) | Planar and solid shapes, meshes, frusta, rays and grid traversal. |
| [vonk-spatial](crates/vonk-spatial/README.md) | Grids and indexes using `vonk_math` and `vonk_geometry`. |
| [vonk-collision](crates/vonk-collision/README.md) | 2D and 3D convex collision queries and linear casts. |
| [vonk-physics](crates/vonk-physics/src/lib.rs) | Fixed-step gravity, forces, impulses and contact response for circles and axis-aligned boxes. |

### Simulation

| Package | Purpose |
|---|---|
| [vonk-ecs](crates/vonk-ecs/README.md) | Entity handles, typed components, queries, scheduled systems and deferred commands. |
| [vonk-event](crates/vonk-event/README.md) | Typed facts, independent readers and step-based delivery. |
| [vonk-hierarchy](crates/vonk-hierarchy/src/lib.rs) | ECS parent links, cycle checks and inherited affine transforms. |
| [vonk-prefab](crates/vonk-prefab/src/lib.rs) | Reusable trees of typed ECS components. |
| [vonk-scene](crates/vonk-scene/src/lib.rs) | Scene stack with load, pause, resume and unload hooks. |
| [vonk-recording](crates/vonk-recording/README.md) | Confirmed streams, snapshots, replay, memory and optional SQLite stores. |
| [vonk-session](crates/vonk-session/src/lib.rs) | Seeded simulations, ordered command recording, portable saves and independent playback. |
| [vonk-state](crates/vonk-state/src/lib.rs) | Guarded state transitions. |

### Game rules

| Package | Purpose |
|---|---|
| [vonk-board](crates/vonk-board/src/lib.rs) | Cell placement, four-way neighbors and stable row compaction. |
| [vonk-pathfinding](crates/vonk-pathfinding/src/lib.rs) | Shortest next step using `vonk-board` neighbor order to break ties. |
| [vonk-score](crates/vonk-score/src/lib.rs) | Ranking and personal records backed by `vonk-storage` and `vonk-serialization`. |
| [vonk-tilemap](crates/vonk-tilemap/src/lib.rs) | Sparse layers, atlas frames, tick-based animation and four-way autotiling. |

### Data and persistence

| Package | Purpose |
|---|---|
| [vonk-asset](crates/vonk-asset/src/lib.rs) | Named resources with bounded loading. |
| [vonk-checksum](crates/vonk-checksum/README.md) | Incremental CRC-32C shared by records and event streams. No runtime dependencies. |
| [vonk-config](crates/vonk-config/README.md) | Typed settings, defaults, validation and environment overrides. |
| [vonk-serialization](crates/vonk-serialization/README.md) | Bounded binary records, version checks and schema migrations. |
| [vonk-storage](crates/vonk-storage/src/lib.rs) | Game directories, bounded reads and locked file replacement. |

### Presentation

| Package | Purpose |
|---|---|
| [vonk-animation](crates/vonk-animation/src/lib.rs) | Frame selection, looping and scalar easing. |
| [vonk-audio](crates/vonk-audio/src/lib.rs) | Bounded mono mixer, configurable sweeps, noise and tones. |
| [vonk-particle](crates/vonk-particle/src/lib.rs) | Tick-based motion, expiry and recycling for pixel effects. |
| [vonk-render](crates/vonk-render/src/lib.rs) | RGB24 canvas, RGBA textures, sprites, layered scenes and optional depth-tested 3D triangles. |
| [vonk-text](crates/vonk-text/src/lib.rs) | Bitmap font decoding, measurement and drawing. |
| [vonk-ui](crates/vonk-ui/src/lib.rs) | Menu selection, navigation, vertical layouts and hit testing. |

### Application and platform

| Package | Purpose |
|---|---|
| [vonk-app](crates/vonk-app/src/lib.rs) | Fixed updates, catch-up limits and clock-independent pause, mute, restart and shutdown controls. |
| [vonk-input](crates/vonk-input/src/lib.rs) | Button bindings, ordered presses and tick-based repeats. |
| [vonk-runtime](crates/vonk-runtime/src/lib.rs) | Event dispatch, headless updates and optional desktop presentation and audio. |
| [vonk-window](crates/vonk-window/src/lib.rs) | Optional SDL2 desktop window, platform events, RGB presentation and audio output. |

### Engine and tools

| Package | Purpose |
|---|---|
| [vonk-core](crates/vonk-core/src/lib.rs) | Engine entry point for simulation, persistence, input and presentation. |
| [vonk-console](crates/vonk-console/README.md) | Create a desktop game and restart it after successful edits. |
| [vonk-debug](crates/vonk-debug/src/lib.rs) | Timing overlays, debug shapes, single-step controls and replay inspection. |
| [vonk-sandbox](crates/vonk-sandbox/src/main.rs) | Minimal executable that depends only on `vonk-core`. |

### Games

On macOS, install SDL2 and pkg-config with `brew install sdl2 pkgconf`.
Other desktop builds use bundled SDL2 and require CMake and a C toolchain.
Select a game for controls and setup details.

| Game | Goal | Desktop command |
|---|---|---|
| [Abyss](games/abyss/README.md) | Salvage a deep-sea relic and bring it home. | `cargo run --locked -p abyss` |
| [Emberfall](games/emberfall/README.md) | Guide falling embers into complete rows in a nine-column kiln. | `cargo run --locked -p emberfall` |
| [Lantern](games/lantern/README.md) | Escape the mine in as few turns as possible. | `cargo run --locked -p lantern` |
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

`vonk-core/ecs` exports `ecs`. Enable `hierarchy` for parenting or `prefab` for all three modules. The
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

The [arena example](crates/vonk-ecs/examples/arena.rs)
moves entities with seeded randomness. In each Simulation phase it publishes
damage in slot order, commits the tick's batch, then reads that batch and updates
health. Cleanup queues defeated entities for removal. The example checks replay
and restoration against every subsequent tick.

Each `World` owns its handles. A reused slot has a new generation. Keep `Entity`
values with their originating world; use `resolve` on validated slot/generation
pairs after loading. Typed sparse sets keep dense component arrays. Queries scan
live slots in ascending order, independent of swap removals. `each_mut` rejects
overlapping read/write types. Systems run in registration order within Input,
Simulation and Cleanup. Queue structural changes through `Commands` for visibility
at the next phase; direct world edits take effect immediately. A flush reports
stale targets and continues in submission order.

`World::snapshot` covers the allocator only. Save at a completed tick after draining
events and flushing changes. Store the tick, RNG state and versioned component
records in stable order. The example validates a temporary world before replacement
and compares the next allocated handle after restoration.

## Reuse the game systems

All six games depend on `vonk-core`. Defaults enable `standard`. For smaller builds set
`default-features = false` and select `simulation`, `session`, `data`, `platform`,
`presentation`, `rules`, `tilemap` or `physics` as needed. `simulation` includes
live events. `session` adds `vonk_core::recording` and `vonk_core::session`.
`rules` includes in-memory rankings. Enable `data` alongside `rules` to persist scores.
`geometry` includes `math`. Both `collision` and `spatial` include `geometry`
and can be enabled independently. For both, use `features = ["collision", "spatial"]`.
`collection` and `string` are independent
features included in `standard`. Import `vonk_core::collection::prelude::*`
for iterator extensions and `vonk_core::string` for text helpers.
`data` also exposes `vonk_core::checksum`.

Import the modules you need, for example
`use vonk_core::{board, runtime, session, storage};`. For a standalone tool,
depend on the individual [packages](#packages) you need.

| `vonk-core` feature | Enables |
|---|---|
| `foundation` | Collection, ID, math, random, string and time utilities without the event bus. |
| `world` | ECS, hierarchy, prefabs, scenes, state, physics and tilemaps without a runtime or renderer. |
| `presentation` | Animation, particles, rendering and bitmap text. |
| `audio` | Standalone mono mixing. With `platform` it adds mixer controls; with `desktop` it also enables device playback. |
| `full` | `standard`, `world`, `collision`, `spatial`, `render3d`, `gpu` and `debug-tools`. Requires the [desktop prerequisites](crates/vonk-window/src/lib.rs). |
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

Run `cargo run --locked -p vonk-core --features collision,spatial --example replay` to resolve game settings,
detect a collision, play four ticks and restore the game from a checkpoint.
The [replay guide](docs/foundations.md) describes the two records and the
compatibility checks.

Run an example from the workspace root with `cargo run --locked -p <package> --example <name>`.
Each example checks its results with assertions, so a successful run can be silent.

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
| `vonk-core` | [replay](crates/vonk-core/examples/replay/main.rs) | Compare live and reconstructed state and trace. |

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

```sh
cargo doc --locked --workspace --no-deps
```

## Verify changes

See the [CI guide](.github/CI.md) for tool requirements, coverage reports,
dependency policy, API compatibility and how to rerun a failed job locally.

```sh
bash .github/ci/quality.sh
bash .github/ci/rust.sh default
```

The [Cargo aliases](.cargo/config.toml) run workspace checks with the lockfile:
`cargo xtest` runs library, binary and integration tests, `cargo xdoctest` runs
documentation examples, `cargo xcheck` checks all targets, and `cargo xlint`
runs Clippy with warnings denied. The [registration check](.github/check-test-targets.sh)
compares source modules and sibling tests with Cargo targets using Bash and `jq`.

```sh
cargo fmt --all -- --check
bash .github/check-test-targets.sh
cargo test --locked --workspace --lib --bins --tests
cargo test --locked --workspace --doc
cargo check --locked --workspace --examples
cargo +stable clippy --locked --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps
```

The two test commands run the workspace tests and Rustdoc examples separately.
For a single library, use its package name, for example `cargo test --locked -p vonk-collection`.

### Code coverage

With `cargo-llvm-cov` installed, run `bash .github/ci/coverage.sh` to measure
library, binary and integration tests with all features enabled. The script
excludes `*.test.rs` files and requires 95% line coverage across the workspace
and separately for each [release crate](.github/ci/release-packages.txt).
CI also runs the affected release crates' tests and doctests in release mode
on Linux, macOS and Windows.
Open `target/coverage/summary.txt` for per-file results and uncovered lines,
or use `target/coverage/lcov.info` with an LCOV viewer.
