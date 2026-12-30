# vonk-core

Use the [engine feature guide](../../docs/features.md) to choose runtime
features, find [editor workflows](../../docs/editor.md) and locate
[regression tests](../../docs/engine-evidence.md).

Enable `debug-tools` for `debug::Profile`. Add `gltf` to run the
[CPU, GPU and memory trace example](../vonk-debug/README.md#capture-a-profile).

With `gpu3d`, use `vonk_core::render::FilmRenderer` for custom WGSL over
packed indexed meshes. Use `FilmRenderer::with_triangle_access` when the
vertex shader needs all three corners. See [Col d’Or’s pipeline](../../games/col-dor/README.md#race-rendering).

## Cooked scene

The first command imports two static glTF models, cooks their meshes,
PBR factors and textures, and renders the original surfaces. The second
builds a runtime without `gltf`. It renders only the compressed archive.
Both commands overwrite their outputs, including `.rgba.ppm` previews.

```sh
cargo run --locked -p vonk-core --no-default-features --features data,gltf --example cooked_scene -- cook target/gallery.vpkz target/source.rgba
cargo run --locked -p vonk-core --no-default-features --features data,gpu3d --example cooked_scene -- load target/gallery.vpkz target/cooked.rgba
cmp target/source.rgba target/cooked.rgba
```

Use the same native GPU for both runs. The 320×480 image shows the
canopy above the metallic surface. The loader caps both file size and
expanded size at 16 MiB. See [VSUR](../vonk-render/README.md#cooked-surfaces)
and [VPKZ](../vonk-asset/README.md#compressed-packages).

## Packaged scene

```sh
cargo run --locked -p vonk-core --no-default-features --features data,gltf --example packaged_scene -- build target/stage.vpak target/source-robot.ppm
cargo run --locked -p vonk-core --no-default-features --features data,gpu3d --example packaged_scene -- render target/stage.vpak target/stage.ppm
cmp target/source-robot.ppm target/stage.ppm
```

The builder imports the robot and packages its [cooked skin](../vonk-render/README.md#cooked-skins)
with a pose time and stage lighting. Omit the final path on `build` to skip
rendering the original model and build without a graphics adapter. The
runtime reads only the archive (8 MiB maximum), blends two clips and writes
a 480×480 image. Compare on the same GPU. Both commands replace their outputs.
Rebuild legacy packages containing `robot.gltf` or enable `gltf` to render
them. Use `data` alone for the [package API](../vonk-asset/README.md#package-a-scene).

For two independently animated primitives with distinct materials, compare
the [duet fixture](../vonk-render/examples/duet.gltf) across feature sets.
Both runs print the joint palette checksum and lit pixel count.

```sh
cargo run --locked -p vonk-core --no-default-features --features data,gltf --example packaged_scene -- build-duet target/duet.vpak target/duet-source.ppm
cargo run --locked -p vonk-core --no-default-features --features data,gpu3d --example packaged_scene -- render target/duet.vpak target/duet-cooked.ppm
cmp target/duet-source.ppm target/duet-cooked.ppm
```

## Examples

Enable `physics` for `physics::Character3` and add `gpu3d` to run the
[character controller course](../../docs/3d.md#character-controller).

With `simulation`, `environment::Environment` advances the sun and weather
on fixed ticks. Add `gpu3d` for the [landscape example](../../docs/3d.md#daylight-and-weather).

Enable `gpu3d` for `render::Gpu3::render_hdr`. The [HDR example](examples/hdr.rs)
compares the same scene with [each effect enabled in turn](../../docs/3d.md#hdr-lighting).

With `gpu3d`, use `render::WorldEmitter` and `render::Gpu3::render_world_particles`
for [camera-facing particles with scene occlusion](../vonk-render/README.md#world-space-particles).

## Gameplay abilities

Enable `ability` for the ECS component and operations. Add `session` to run
the [recorded duel](examples/ability.rs):

```sh
cargo run --locked -p vonk-core --no-default-features --features ability,session --example ability
```

Attach `ability::AbilityState` to caster and recipient. Use `define` for
integer attributes with a starting balance and cap. Give the caster
persistent `tags` and keep the allowed `Ability` definitions in game
resources. A tag such as `class.mage.fire` satisfies `class.mage`.
Names are case sensitive. Ability names also identify shared cooldowns.

1. Call `advance(&mut world)` once at the beginning of each fixed tick,
   including ticks with no input. Expiration notifications follow ECS
   slot order, then application order within each entity.
2. Resolve recorded commands to authorized abilities and call
   `activate(&mut world, caster, target, &ability)` in order. The operation
   checks both entities, required and blocked tags, immunity, cooldown,
   all balances, affected attributes and effect capacity before payment.
3. Use `base` for spendable balances and `value` for effective attributes.
   Costs debit the base before instant target changes, including self-casts.
   Timed modifiers stack additively before clamping. A temporary grant
   never pays a resource cost. Each instance expires independently.

A duration of three ticks applied on tick 0 expires before tick 3 commands.
The cap is 256 simultaneous effects per recipient. The example compares
both component states, activation results and expired ability names on
every replayed tick. Keep the definition set and command mapping stable
for a replay rules version; the recording stores commands.

## Cinematic playback

Enable `timeline` to validate, serialize and play scalar tracks independently
of the renderer. `Timeline::decode` reads standalone JSON; embedded scenes
register `Timeline` on the root. Advance `Player` by elapsed milliseconds,
handle the returned marker names in order and sample each `Track` at
`player.time()`. Set `playing` and `looping` to control the clock.
`seek` skips events, while `stop` rewinds and rearms the opening cues.
See the [timeline editor and frame export](../../docs/editor.md#cinematic-timeline).

The `platform` feature exports `ui::widgets` for responsive forms. With
`desktop`, `window::Window::poll_ui` adds text and scrolling input. See
the [editor properties panel](../../docs/editor.md#entity-properties).
Use the [UI designer](../../docs/editor.md#visual-ui-authoring) to place
and edit scene overlays and preview them in Play.

Use `physics::{Joint3, JointKind, step3_with_joints}` with `physics` for
connected 3D bodies. Add `gpu3d` to run the [joint demonstration](../../docs/3d.md#joints).

## Visual scripting

The [script example](examples/script.rs) registers `script::Graph` on a
prefab, sends events to the lift, captures its state and checks an independent
second instance. It runs without a window or graphics adapter:

```sh
cargo run --locked -p vonk-core --no-default-features --features scripting --example script
```

See [visual scripting](../../docs/editor.md#visual-scripting) for event dispatch,
variable types, editing and execution limits.
Use `script::dispatch_with_payload` for [slider and text events](../../docs/editor.md#typed-widget-payloads).
The `Slider` and `TextEquals` graph operations read the current invocation's value.

## Spatial audio

Use `vonk_core::audio::StereoMixer` for [spatial sample playback](../vonk-audio/README.md#spatial-stereo).
The desktop queue still accepts mono samples. Render a four-second stereo
pass and check that two runs produce identical WAV bytes:

```sh
cargo run --locked -p vonk-core --no-default-features --features audio --example spatial_audio -- target/spatial_audio.wav
```

## Hierarchical object LOD

The [GPU town](../../docs/3d.md#hierarchical-object-lod) demonstrates
`render::Hlod` with the `gpu3d` feature. Compare submitted draws, proxy
triangle counts and GPU mesh reuse at four eye distances. The example
also generates courtyard proxies, moves one courtyard with `Hlod::replace`
and verifies that restoring it reproduces the original pixels.

## Procedural world authoring

Enable `procedural` to generate terrain without a window or GPU. Start with
`procedural::Graph::default()`, edit the seed and nodes, then call `generate()`
to obtain a `terrain::HeightMap`. `encode()` and `Graph::decode()` round-trip
the recipe as JSON. Standalone input is limited to 64 KiB. Validation checks
every node, including unused branches. Noise depends on seed and node index.

Version 1 keeps its eight-node, 65×65 output contract. Set `version` to 2
for up to 64 nodes and rectangular regions of up to 4×4 connected fields.
`Node::Join` appends B to A along X (`along_z: false`) or Z (`true`).
The adjoining edges must have equal lengths. The shared edge takes the
mean of the two source edges. A smoothstep weight restores each source's
original heights over `blend` grid intervals on its side (1–16). `Mix`
requires identical dimensions and `Terrace` preserves the input dimensions.

```rust
use vonk_core::procedural::{Graph, Node};
let mut graph = Graph { version: 2, ..Graph::default() };
graph.nodes.push(Node::Join { a: 3, b: 1, along_z: false, blend: 8 });
graph.output = 4;
assert_eq!(graph.generate().unwrap().dimensions(), (129, 65));
let east = graph.generate_field(1, 0).unwrap();
assert_eq!(east.dimensions(), (65, 65));
```

`generate_field(column, row)` evaluates one field and the input ranges
needed for its joins. For bulk access, generate once and read 65×65 windows starting
at `(64 * column, 64 * row)`. Shared samples match exactly. The editor
uses one mesh so the adjoining fields also share boundary vertices.
See the [four-island scene](examples/editor/archipelago.json).

With `procedural,streaming`, pass the recipe to
`TerrainStream::from_graph(graph, 1, 2)?` and follow the
[terrain streaming](#terrain-streaming) workflow. Graph coordinates start
at `(0, 0)` with one world unit per sample interval. Each field covers
four 32-unit chunks. Workers sample one extra row and column on each side
for normals, repeating heights at the outer boundary. The stream clips
the camera square to the graph and keeps uploads while key and detail
level match. Add `gpu3d` for `Tile::upload`.

Enable `editor` for the [World panel and GPU export](../../docs/editor.md#procedural-world-graph).
The scene stores the recipe with the root entity. Generated meshes are
cached until the recipe changes.

## Water simulation

```sh
cargo run --locked -p vonk-core --no-default-features --features terrain,gpu3d --example water -- target/water.ppm
cargo test --locked -p vonk-core --no-default-features --features terrain,gpu3d --test water -- --include-ignored
```

The [lake](examples/water.rs) shows still water, an expanding wave, the
wave passing a buoy and a second disturbance across an island. It checks
all simulation ticks against a fresh run and restores a checkpoint at tick
37. The four GPU captures use ticks 0, 17, 43 and 86.

1. With `terrain` alone, pass a `terrain::HeightMap` and resting elevation
   to `water::Water::new`. Columns follow X, rows follow Z, and Y points up.
   Samples are one metre apart. The outer boundary is closed.
2. Apply `disturb(x, z, delta)` at a wet sample before advancing. One tick
   lasts `Water::DT` (1/30 second). Clone the water, floating objects and
   input cursor together for replay. The original `step()` solver reflects
   waves at dry samples and limits vertical speed to 30 m/s.
3. For moving shores, call `step_coupled(&mut bodies, 1000.)` every tick.
   Use an empty slice for a body-free basin. The first call converts the
   existing waterline to liquid columns. From then on, `step()` advances
   this solver with all bodies removed. `surface(x, z)` samples the moving
   waterline. The separate `buoyancy` query returns upward newtons for
   caller-managed prisms; applying it again to coupled bodies doubles lift.
4. With `gpu3d`, upload `Water::mesh()` after advancing the simulation.
   The mesh uses depth tint, crest highlights and wave normals. Draw the
   opaque terrain in the same depth pass to cover partially dry cells.
   A fully dry basin produces `None`.

The lake uses a 3,000 kg buoy and 1,000 kg/m³ fluid:

```rust
use vonk_core::{terrain::HeightMap, water::{Buoy, Water}};
let bed = HeightMap::new(9, 7, vec![-3.; 63]).unwrap();
let mut lake = Water::new(bed, 0.).unwrap();
let mut bodies = [Buoy {
    center: [4, 3], bottom: -1., velocity: 0.,
    area: 3., height: 2.7, mass: 3000.,
}];
let initial = lake.volume();
lake.step_coupled(&mut bodies, 1000.).unwrap();
assert!(lake.surface(4., 3.).unwrap() > 0.);
assert!((lake.volume() - initial).abs() < 1e-9);
```

Each upright prism occupies a fixed 3×3 footprint. Keep footprints disjoint
and inside the grid. Area is limited to 4.5 m² so at least half each column
remains available to liquid. Immersion raises the waterline and drives flow
over adjacent bed elevations. Gravity, lift and drag move the buoy vertically.
The highest bed sample supports it on contact. The solver tracks liquid
volume separately from solid displacement. Depths up to 10⁻⁸ m count as
dry for sampling and rendering while remaining in the volume budget.

## Streamed vegetation

```sh
cargo run --locked -p vonk-core --no-default-features --features streaming,gpu3d --example vegetation -- target/vegetation.ppm
cargo test --locked -p vonk-core --no-default-features --features streaming,gpu3d --test vegetation -- --include-ignored
```

The [forest example](examples/vegetation.rs) renders bare terrain, mixed
pine detail, distant proxies and a different region at negative X. It then
returns to the first forest, compares every RGBA byte and clears the stream.

1. With `streaming`, call `tile.vegetation(seed, Planting::default())` in
   the upload callback before consuming the tile. Store the plants with the
   terrain payload so eviction releases both. Each four-unit cell gets one
   interior candidate keyed by seed and signed world coordinates. Horizontal
   position, scale and yaw stay fixed across levels and generation order.
2. Set `Planting::density` and `min_up` in `[0, 1]` and `height` to an
   inclusive elevation range. The first covering triangle supplies the
   interpolated root height and face slope. Coarser geometry can change
   height and filter eligibility. Use different seeds for different species.
3. Use `Instances::smooth(plants, eye, 32., 68., 8.)` on all resident
   plants. The forest crossfades detail into proxies at distances 28–36
   and fades proxies away at 60–68. The width must be positive and the
   bands must fit without overlapping. `visible` counts each plant once,
   including those drawn at both levels. `Instances::select` retains the
   original discrete thresholds.
4. With `gpu3d`, upload an upright detail mesh and proxy once, with roots
   at local zero. `Instances::batches` borrows both and a shared material
   for up to two instanced draws per pass. The renderer uploads current
   transforms each frame. Keep meshes and material alive while traversing
   tiles and drop them when the species leaves the scene.

```rust,ignore
let fades = Instances::smooth(plants, eye, 32., 68., 8.)?;
let trees = fades.instances.batches(&meshes, &material);
let pixels = gpu.render_faded(&trees, view, &[&fades.detail, &fades.proxy])?;
```

In a combined scene, supply an empty mask slice for each terrain batch
before the two vegetation slices. The [forest example](examples/vegetation.rs)
shows the ordering. Set `PbrView::shadow` for directional shadows. The
camera and light each apply 64 coverage ranks in their own pixel grid.
Matching silhouettes maintain full coverage during the crossfade.
Differing outlines and distant shadows can show stippling.

## Terrain streaming

```sh
cargo run --locked -p vonk-core --no-default-features --features streaming,gpu3d --example streaming -- target/streaming.ppm
```

The [example](examples/streaming.rs) exports four views, checks that the
return trip restores the original RGBA bytes, then releases the terrain.
For headless simulation, enable `streaming` alone and pass `Ok` as the
upload callback to retain CPU tiles.

1. Construct `streaming::TerrainStream::new(seed, radius, capacity)`.
   Call `track(camera_position)` each frame. The camera's X/Z coordinates
   select a square of 32-unit chunks. Height does not affect detail.
2. Call `pump` with a callback that converts each ready `Tile` into your
   resident payload, such as `tile.upload(&gpu).map_err(std::io::Error::other)`.
   The callback runs synchronously on the calling thread. Render `residents()`
   with identity models; vertices already use world coordinates.
3. Use `settle` for deterministic captures. It waits for the entire square.
   `clear` drops payloads and drains work; dropping the stream joins workers.

The radius limit of four allows up to 81 payloads. Queue capacity (1–16)
includes completed jobs awaiting collection. Each tile has at most 1,089
vertices and 6,144 indices. Up to four workers also build 35×35 height grids.
Budget separately for caller payloads, upload staging and GPU driver allocations.
Tracking immediately evicts obsolete tiles, including changed detail levels.
Temporary gaps can appear while replacements load. Obsolete jobs finish
within the queue budget and their outputs are discarded before upload.

The center uses unit spacing, the adjacent ring uses two units and farther
rings use four. All borders retain unit spacing and sample neighboring heights
for matching normals. A fixed seed regenerates the same terrain; applications
must persist any edits separately.

## World rollback

Run the [arena](examples/rollback.rs) with:

```sh
cargo run --locked -p vonk-core --no-default-features --features ecs,session --example rollback
```

The arena replaces a missed spawn and attack, checks every boundary against
an uninterrupted run, then corrects a second prediction from an authoritative
snapshot. It compares entity generations, energy, positions, queued damage
and random state. See [history limits and effect delivery](../vonk-session/README.md#world-rollback).

## ECS replication

```sh
cargo run --locked -p vonk-core --no-default-features --features replication --example replication
bash scripts/verify.sh --package vonk-core --features replication --test replication
```

The [dedicated server example](examples/replication.rs) runs a headless
server thread and two TCP clients on loopback. One client disconnects while
the server updates a drone, removes its inventory and replaces a chest with
a beacon in the same ECS slot. Both clients compare all public components
with the final authoritative image.

1. Enable `replication` for `multiplayer` and `scene-file`. Use matching
   `prefab::Registry` instances with stable names for public, losslessly
   serializable components. Choose a schema number and change it when
   component meanings change. Keep private state out of this registry.
2. Keep one `replication::Authority` per server world. Call `track` on
   each replicated entity. Store its returned `u64` in links between
   entities. IDs start at one, never recycle and are independent of player
   IDs. Track children explicitly; hierarchy links are application data.
3. After simulation, call `encode_update(next_tick, &world, &registry, schema)`
   and pass the bytes to `Server::tick_with_world`. Start at tick 1 and
   use the returned roster tick plus one for the next update. For peers
   that only understand full images, keep using `encode`. All peers see
   the same payload. Player motion callbacks run
   after capture; apply their gameplay requests before the next capture.
4. In `Client::receive_with_world`, pass the supplied tick and bytes to
   `ReplicaWorld::apply`. A successful commit replaces the entire mirror.
   Resolve `entity(id)` again before reading `world()`; local handles expire
   on every commit. Absent entities and components disappear. Keep local
   effects and predictions in a separate world.
5. Keep the mirror and client on reconnect. If a delta needs a missed
   tick, `apply` returns `WouldBlock` without changing the mirror.
   Handle this inside the receive callback by returning `Ok(())` so TCP
   keeps draining. The roster can advance during recovery. Wait until
   `mirror.tick() == client.snapshot().tick` before using them together.
   Propagate other errors and reconnect. A different authority requires a fresh mirror.
   Use loopback or a secure tunnel; [TCP session traffic](../vonk-session/README.md#multiplayer)
   is plaintext.

The first update, ticks 1, 17, 33 and so on, schema changes and gaps in
server capture produce full `ECS1` images. Between them, `ECD1` carries
the target tick, CRC-32C checksums of the previous and resulting images,
and changes in network ID order. A zero-length record despawns an entity.
Other records carry new or changed components plus removed component
indices in the previous record's sorted name order. This keeps JSON
`null` distinct from removal. If the delta is as large as the full image,
the server sends the full image. Upgrade all readers before using deltas.

The limit remains 4,096 live entities and 1 MiB per reconstructed image.
Delta encoding reduces traffic. The server still captures all registered
components and the client rebuilds the mirror transactionally. Each side
retains one baseline. Checksums detect divergence and provide no authentication.

## Multiplayer

Enable `multiplayer` to import `vonk_core::multiplayer::{Client, Server}`.
Run the [two-client demonstration](examples/multiplayer.rs) on loopback:

```sh
cargo run --locked -p vonk-core --no-default-features --features multiplayer --example multiplayer
```

For separate processes, append `-- server` in one terminal and `-- clients`
in another. This mode binds `127.0.0.1:37651`; stop the server with Ctrl+C.
See [transport limits and recovery](../vonk-session/README.md#multiplayer).

Enable `ai` for `pathfinding::{NavMesh, Agent, Behavior, Status, visible}`,
`geometry` and `ecs`. The [navigation example](examples/navigation.rs)
renders a 30 Hz simulation at four ticks:

```sh
cargo run --locked -p vonk-core --no-default-features --features ai,gpu3d --example navigation -- target/navigation.ppm
```

The agents slow down while a wall hides their beacons. They take opposite
passages and climb a ramp. See [route limits](../vonk-pathfinding/README.md#3d-navigation).

Start here to combine Vonk systems in one game. The default `standard`
feature includes simulation, persistence, rendering, audio, input and game
rules. You can run a simulation without opening a window.

Use `physics::{Body3, Collider3, step3}` with the `physics` feature for
rotating spheres and boxes. The [GPU example](../../docs/3d.md#rigid-bodies)
also enables `gpu3d` to display the simulation.

## Choose world building modules

Each feature exposes a module with the same name. For example, a headless
transport simulator under `games/<name>` can enable just the modules it uses:

```toml
[dependencies]
vonk-core = { path = "../../crates/vonk-core", default-features = false, features = ["network", "graph", "routing", "flow"] }
```

Use `vonk_core::network` for editable junctions. Map live junctions to dense
indices when building a `vonk_core::graph` snapshot. Give `vonk_core::routing`
travel costs and `vonk_core::flow` separate capacities. Preserve the order of
parallel edges so a closure can target one road. Rebuild the snapshot and
invalidate cached trips after edits.

For terrain generation combine `noise`, `terrain` and `chunk`. Use `field`
for local influence, `camera` for navigation and `region`, `placement`, `snap`
and `spline` for editing. Use `resource` for physical quantities and `ledger`
for payments. The six modules `camera`, `field`, `network`, `region`, `snap`
and `spline` also enable `math`. All fifteen are included in `full`.

### Reroute around a closure

The [detour example](examples/detour.rs) uses travel time to find the
quickest path and capacity to compute how much supply can reach the same
destination. Routing identifies the closed link by source and outgoing
edge index. Flow uses the endpoints here because each pair has one pipe.

```sh
cargo run --locked -p vonk-core --no-default-features --features graph,routing,flow --example detour
```

## Drive a simulation clock

For a clock without live events, enable `foundation`. Choose `simulation` when
the same loop also needs `event`. Both paths expose `vonk_core::time`.

```rust
use vonk_core::time::FixedStep;

let mut clock = FixedStep::new(10_000_000, 4).unwrap();
assert_eq!(clock.advance(25_000_000).unwrap(), 2);
assert_eq!(clock.advance(5_000_000).unwrap(), 1);
```

The clock carries five milliseconds into the next frame. Consume one batch
of [input](../vonk-input/README.md) per tick. For deterministic replay,
record each batch with [vonk-session](../vonk-session/README.md).

## Pick a build

Launch the [visual scene editor](../../docs/editor.md) and try
[Play in editor](../../docs/editor.md#play-in-editor) with
`cargo run --locked -p vonk-core --no-default-features --features editor --example editor`.
It opens `scene.json` or starts from the village sample when the file is absent.
Pass `-- examples/editor/gallery.json` from this package directory to explore
the bundled meshes. Place additional self-contained glTF/GLB files in an
`assets` directory next to the scene.

Use `gpu3d` for [offscreen indexed rendering](../../docs/3d.md#offscreen-gpu-rendering).
The [scene example](examples/gpu_scene.rs) reuses uploaded meshes and materials
and verifies that two instances shadow a separate floor.
Pass `--coat` before the optional capture path to enable direct-light clear coat
on the blue tiles. Omitting it preserves the original surface.
It includes `render3d` and can run without the desktop window feature.
Enable `gltf` for the [lit model example](../../docs/3d.md#import-a-lit-model).
The same feature runs the [skeletal example](../../docs/3d.md#skeletal-animation)
with a two-clip robot and GPU skinning.
Pass `--ik target` to compare [six constrained reaches](../../docs/3d.md#two-bone-inverse-kinematics).
The [PBR example](examples/pbr.rs) uses the same feature and compares the
receiver's color before and after the directional shadow pass.

Enable `ecs` for named schedule plugins or `tasks` for bounded background
workers as well. See the [phase-boundary example](tests/plugins.rs).

Use `scene-file` for [editable prefab documents](../vonk-prefab/README.md).
Add `data` to cache compiled templates in `asset::Catalog`. An invalid
[scene reload](tests/scene_reload.rs) preserves the previous template.
Successful reloads affect future spawns; existing entities retain their state.

- Add `desktop` for a window and follow the [SDL2 setup](../vonk-window/README.md).
- Add `prefab` for entity trees, `render3d` for depth-tested rendering or
  `debug-tools` for [overlays and stepping](../vonk-debug/README.md).
- To trim dependencies, disable default features and select groups from the
  [feature table](../../README.md#reuse-the-game-systems). For example,
  `session` includes simulation and recording. Add `audio` explicitly for
  sound when building a minimal desktop game.

Run the [replay](examples/replay/main.rs), [platform](examples/platform.rs)
and [cube](examples/cube.rs) examples from the workspace root:

```sh
cargo run --locked -p vonk-core --example replay
cargo run --locked -p vonk-core --features prefab --example platform
cargo run --locked -p vonk-core --no-default-features --features scene-file --example scene_file -- crates/vonk-core/examples/village.json
cargo run --locked -p vonk-core --features render3d --example cube
```

## Check feature selection

```sh
cargo test --locked -p vonk-core --no-default-features --features foundation --test features
cargo test --locked -p vonk-core --features full
```
