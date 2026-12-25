# vonk

[![CI](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml)

**Small spark. Infinite worlds.**

[vonk](https://github.com/jeroengerits/vonk) is a modular game engine written in Rust.
Its libraries work independently of the engine. Start with the [mesh ray query](#quick-start),
[play Emberfall](#play-emberfall), [escape the mine in Lantern](games/lantern/README.md),
[break bricks in Ricochet](games/ricochet/README.md),
[pilot Starbounder](games/starbounder/README.md),
[find an operation](#find-an-operation), or choose a package below.

Cargo package names use hyphens (`vonk-collection`). Rust imports use underscores
(`vonk_collection::prelude::*`).

| Package | Purpose |
|---|---|
| [vonk-math](crates/vonk-math/README.md) | Coordinates, transformations, interpolation and fixed-size linear algebra. No runtime dependencies. |
| [vonk-geometry](crates/vonk-geometry/README.md) | Shapes, queries, mesh operations and algorithms on `vonk_math` types. |
| [vonk-spatial](crates/vonk-spatial/README.md) | Grids and indexes using `vonk_math` and `vonk_geometry`. |
| [vonk-collision](crates/vonk-collision/README.md) | 2D and 3D convex collision queries and linear casts. |
| [vonk-string](crates/vonk-string/README.md) | UTF-8 text, label templates, wildcard matching and natural sorting. No runtime dependencies. |
| [vonk-collection](crates/vonk-collection/README.md) | Iterator extensions for grouping, indexing, selection, sets and ranking. No runtime dependencies. |
| [vonk-event](crates/vonk-event/README.md) | Typed facts, independent readers and step-based delivery. |
| [vonk-time](crates/vonk-time/README.md) | Scaled clocks, pause, timers and fixed simulation steps. |
| [vonk-id](crates/vonk-id/README.md) | Typed persistent IDs and reusable generational handles. |
| [vonk-config](crates/vonk-config/README.md) | Typed settings, defaults, validation and environment overrides. |
| [vonk-checksum](crates/vonk-checksum/README.md) | Incremental CRC-32C shared by records and event streams. No runtime dependencies. |
| [vonk-serialization](crates/vonk-serialization/README.md) | Bounded binary records, version checks and schema migrations. |
| [vonk-app](crates/vonk-app/src/lib.rs) | Fixed updates, catch-up limits, pause and shutdown. |
| [vonk-input](crates/vonk-input/src/lib.rs) | Button bindings, ordered presses and tick-based repeats. |
| [vonk-window](crates/vonk-window/src/lib.rs) | Optional SDL2 desktop window, platform events, RGB presentation and audio output. |
| [vonk-render](crates/vonk-render/src/lib.rs) | RGB24 canvas, clipped fills, translation, diamonds and cut corners. |
| [vonk-random](crates/vonk-random/src/lib.rs) | Seeded random draws, state restoration, shuffling and `ShuffleBag` previews. |
| [vonk-asset](crates/vonk-asset/src/lib.rs) | Named resources with bounded loading. |
| [vonk-text](crates/vonk-text/src/lib.rs) | Bitmap font decoding, measurement and drawing. |
| [vonk-audio](crates/vonk-audio/src/lib.rs) | Bounded mono mixer, configurable sweeps, noise and tones. |
| [vonk-state](crates/vonk-state/src/lib.rs) | Guarded state transitions. |
| [vonk-ui](crates/vonk-ui/src/lib.rs) | Menu selection, navigation, vertical layouts and hit testing. |
| [vonk-storage](crates/vonk-storage/src/lib.rs) | Game directories, bounded reads and locked file replacement. |
| [vonk-session](crates/vonk-session/src/lib.rs) | Seeded simulations, ordered command recording, portable saves and independent playback. |
| [vonk-runtime](crates/vonk-runtime/src/lib.rs) | Event dispatch, headless updates and optional desktop presentation and audio. |
| [vonk-animation](crates/vonk-animation/src/lib.rs) | Frame selection, looping and scalar easing. |
| [vonk-board](crates/vonk-board/src/lib.rs) | Cell placement, four-way neighbors and stable row compaction. |
| [vonk-particle](crates/vonk-particle/src/lib.rs) | Tick-based motion, expiry and recycling for pixel effects. |
| [vonk-score](crates/vonk-score/src/lib.rs) | Ranking and persistent highest or lowest records. |
| [vonk-pathfinding](crates/vonk-pathfinding/src/lib.rs) | Shortest next step across a four-connected board with obstacles. |
| [vonk-core](crates/vonk-core/src/lib.rs) | Engine entry point for simulation, persistence, input and presentation. |
| [vonk-sandbox](crates/vonk-sandbox/src/main.rs) | Minimal executable that depends only on `vonk-core`. |

## Sprites, developer tools and entities

```sh
cargo run --locked -p vonk-render --example sprites
cargo run --locked -p ricochet --features sprites,debug-tools,ecs
cargo run --locked -p vonk-ecs --example arena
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

`vonk-core/debug-tools` exports `debug`. In [Ricochet](games/ricochet/README.md),
launch the ball, press Up for timings, L for collision shapes and S for brick
candidates. Press R to pause, Down to advance one tick and R to resume.
For a reproducible saved-game inspection, see [Lantern](games/lantern/README.md).

### Optional ECS

`vonk-core/ecs` exports `ecs`. The [arena example](crates/vonk-ecs/examples/arena.rs)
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

Both games depend on `vonk-core`. Import the modules you need, for example
`use vonk_core::{board, runtime, session, storage};`. For a standalone tool,
depend on the individual packages in the table.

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

## Play Emberfall

Guide falling embers into complete rows in a nine-column kiln. See the
[game guide](games/emberfall/README.md) for controls, saves and desktop setup.
On macOS, install SDL2 and pkg-config with `brew install sdl2 pkgconf`.
Other desktop builds use bundled SDL2 and require CMake and a C toolchain.

```sh
cargo run --locked -p emberfall
```

For a finite simulation, drawing and replay check without SDL2:

```sh
cargo run --locked -p emberfall --no-default-features -- --headless
```

The [ten milestone plans](PLANS/) describe how the engine packages fit together.

## Quick start

Use Rust 1.101 or newer. From the workspace root, run
the [mesh example](crates/vonk-spatial/examples/spatial.rs) to exercise `vonk_math`,
`vonk_geometry` and `vonk_spatial`. It checks the nearest ray hit against a full triangle scan.

```sh
cargo run --locked -p vonk-spatial --example spatial
```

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
| Byte integrity | `vonk_checksum` | `crc32c` (also available from `vonk_serialization`) |
| Save data | `vonk_serialization` | `Encoder`, `Decoder`, `encode`, `decode`, `Migration` |
| Engine imports | `vonk_core` | `time`, `id`, `config`, `event`, `serialization` |
| Core types, functions and prelude | `vonk_math` | `Scalar`, `Point3`, `Vector3`, `Barycentric`, `Isometry3`, `Projection3`, `Interval`, `ApproxEq`, `DecompositionError` |
| Shapes and intersection results | `vonk_geometry` | `Aabb2`, `Ray3`, `Plane`, `Sphere`, `TriangleMesh`, `RayPlaneIntersection` |
| Common query and measurement traits, including implementations on math types | `vonk_geometry::prelude::*` | `Distance`, `Contains`, `BoundingVolume`, `Transformable`, `RayCast`, `ShapeCast` |
| Geometry algorithms and failures | `vonk_geometry` | `dda2`, `bresenham`, `simplify_polyline3`, `delaunay2`, `marching_cubes`, `GeometryError` |
| Storage, indexes and failures | `vonk_spatial` | `Grid2`, `Bvh`, `KdTree`, `BspNode`, `SpatialHash`, `SweepAndPrune`, `VoxelGrid`, `SpatialError` |
| Shared box queries and mutations | `vonk_spatial` | `AabbQuery`, `MutableSpatialIndex` |
| Convex collision detection | `vonk_collision` | `Query::shape_cast_vector`, `Penetration::try_translation_vector`, `RayHit::try_point`, `ClosestPoints::try_points`, `CollisionError` |
| Text and labels | `vonk_string` | `slice_chars`, `truncate_chars`, `reverse_chars`, `collapse_whitespace`, `to_snake_case`, `to_kebab_case`, `ellipsize`, `format_named` |
| Asset names | `vonk_string` | `matches_wildcard`, `natural_cmp`, `split_numeric_suffix` |
| Iterator queries | `vonk_collection::prelude::*` | `group_by_key`, `try_key_by`, `duplicates_by`, `sole`, `difference`, `top_by` |

For a ray query, build a bounding volume hierarchy (BVH) from pairs of
object IDs and boxes. A candidate ID means the ray intersects the box.
Test the corresponding shape before reporting a hit. Here the ray crosses
a corner of the sphere's bounding box and misses the sphere itself.

```rust
use vonk_geometry::{Aabb3, Ray3, Sphere};
use vonk_math::{Point3, Vector3};
use vonk_spatial::Bvh;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).ok_or("sphere")?;
    let bounds = Aabb3::try_new(Point3::new(-1., -1., -1.), Point3::new(1., 1., 1.))
        .ok_or("bounds")?;
    let tree = Bvh::<3>::try_new(&[(17, bounds)])?;
    let ray = Ray3::try_new(Point3::new(-2., 0.9, 0.9), Vector3::X).ok_or("ray")?;
    assert_eq!(tree.ray_candidates(ray), [17]);
    assert_eq!(sphere.ray_intersection(ray), None);
    Ok(())
}
```

Import `vonk_geometry::Distance` for `point.distance_to(&other)`. The inherent
`point.distance(other)` method needs only `vonk_math`.

## Try the examples

Run `cargo run --locked -p vonk-core --example replay` to resolve game settings,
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
| `vonk-math` | [least_squares](crates/vonk-math/examples/least_squares.rs) | Fit a line and check the rank of the design matrix. |
| `vonk-geometry` | [geometry](crates/vonk-geometry/examples/geometry.rs) | Find the nearest point on a sphere, transform a normal and project a point into camera space. |
| `vonk-geometry` | [algorithms](crates/vonk-geometry/examples/algorithms.rs) | Build a convex hull, partition a box and cast a ray against an extracted surface. |
| `vonk-spatial` | [spatial](crates/vonk-spatial/examples/spatial.rs) | Compare a BVH ray query with a full mesh scan. |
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
cargo check --locked --workspace --benches
cargo +stable clippy --locked --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps
```

The two test commands run the workspace tests and Rustdoc examples separately.
For a single library, use its package name, for example `cargo test --locked -p vonk-collection`.
Benchmark checks compile the definitions
without running measurements. See the [vonk-math](crates/vonk-math/BENCHMARKS.md),
[vonk-geometry](crates/vonk-geometry/BENCHMARKS.md), [vonk-spatial](crates/vonk-spatial/BENCHMARKS.md),
[vonk-collision](crates/vonk-collision/BENCHMARKS.md), [vonk-string](crates/vonk-string/BENCHMARKS.md)
and [vonk-collection](crates/vonk-collection/BENCHMARKS.md) guides for case names and baselines.
Simulation benchmarks cover [time](crates/vonk-time/BENCHMARKS.md),
[identity](crates/vonk-id/BENCHMARKS.md), [configuration](crates/vonk-config/BENCHMARKS.md),
[checksums](crates/vonk-checksum/BENCHMARKS.md),
[records](crates/vonk-serialization/BENCHMARKS.md) and [event delivery](crates/vonk-event/BENCHMARKS.md).

## Benchmark engine functions

Run `python3 scripts/benchmark.py` to measure every registered workspace benchmark
target serially with all features, including Emberfall and SQLite event history.
The desktop and GPU cases open windows and require a working display. Allow time
for optimized builds and sampling across the full workspace.

```sh
python3 scripts/benchmark.py --plan            # Preview targets without measuring
python3 scripts/benchmark.py --headless        # Omit desktop and GPU cases
python3 scripts/benchmark.py --quick           # Shorter Criterion sampling
python3 scripts/benchmark.py --status          # Read the last summary without measuring
```

The script prints progress and saves `report.md`, `report.json` and individual logs
under `target/vonk-perf/<UTC run ID>/` in Cargo's target directory. Open `report.md`
for function medians, confidence intervals, event timing and allocation tables,
and package exclusions. Failed targets produce a partial report and a nonzero exit.
`--quick` also works with `--headless`; it leaves the custom event suite unchanged.
These measurements cover registered function benchmarks. They do not measure
complete game sessions or frame pacing.
