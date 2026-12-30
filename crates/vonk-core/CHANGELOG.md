# vonk-core changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- `gpu_scene --coat` demonstrates the optional clear coat on the blue tiles.

- `render::FilmRenderer` exposes reusable packed geometry, HDR lighting,
  shadow and post-processing passes with `gpu3d`. Its `with_triangle_access`
  constructor supports per-face lighting without duplicating mesh data.

- `TerrainStream::from_graph` streams connected terrain in camera-selected
  chunks with `procedural,streaming`. `Graph::generate_field` evaluates
  regional inputs independently and preserves shared boundary heights.

- Version 2 terrain recipes support 64 nodes, X/Z joins and up to 16
  connected fields. `Graph::generate_field` includes shared edges. The
  World panel pages through nodes and previews the assembled terrain.

- `Instances::smooth` crossfades streamed vegetation into proxies and
  fades distant plants out. The forest example reuses two shared meshes
  for camera and directional shadow draws.

- `Water::step_coupled` moves shorelines and integrates vertical `Buoy`
  motion with water displacement. `Water::volume` tracks liquid separately.
  The lake example verifies volume and replays the coupled simulation.

- The `hlod` example exercises generated courtyard proxies and verifies
  pixel restoration after moving a mesh across the cluster split.

- `Authority::encode_update` sends component changes between periodic full
  snapshots. `ReplicaWorld::apply` accepts both formats and reports missing
  baselines with `WouldBlock`. Keep `encode` for older clients.

- Editor controls capture stick directions and triggers, support a second
  binding per action and confirm moves and swaps. Saving upgrades v1
  profiles to v2. Older editors require a copy of the v1 file.

- `gpu3d` exposes `render::WorldEmitter` and `Gpu3::render_world_particles`
  for camera-facing particles occluded by scene geometry.

- `packaged_scene build-duet` packages two materials on a shared skeleton.
  The `data,gpu3d` runtime draws every primitive from one sampled pose.

- `packaged_scene build` cooks the robot into `robot.vskn`. Render new
  packages with `data,gpu3d`. Rebuild older `robot.gltf` packages or keep
  `gltf` enabled to read them.

- `script::dispatch_with_payload` accepts serializable `Payload` values.
  Play snapshots slider changes and text submissions in input order.
  Graphs can read percentages and branch on exact text matches.

- Authored buttons, sliders and text fields can dispatch named root script
  events in Play. Bindings persist with scene edits and support undo/redo.

- The scene editor's UI panel places and edits widgets, stores layouts in
  scene history and previews the saved overlay in Play and `--ui` exports.

- `presentation` exposes deterministic emitters through `particle`.
  With `gpu3d`, use `render::Gpu3::render_particles` for GPU overlays.

- The editor's Controls panel captures gameplay buttons, confirms swaps
  and saves per-scene bindings. Change controls during play or restore
  defaults without restarting the runtime world.

- `scalable` exposes outline fonts through `text`. The scene editor uses
  cached labels at two sizes in its header.

- The desktop scene editor watches scenes and referenced models, validates
  replacements on the GPU and preserves the last valid scene after failures.

- `replication` adds stable network IDs and transactional ECS snapshots
  with registered component updates, despawns and reconnect recovery.

- The `procedural` feature generates seeded height maps from versioned
  noise, island, mix and terrace graphs. The editor includes a World panel
  with editable connections, undo, scene persistence and `--world` GPU export.

- `terrain` exposes `water::Water` for fixed-step depth-dependent waves,
  surface sampling and buoyancy. Add `gpu3d` for the water mesh and
  reproducible `water` lake example.

- `streaming` adds seeded vegetation with face-based terrain placement,
  density and slope filters, distance selection and culling. Add `gpu3d`
  for shared instance batches and the `vegetation` forest example.

- The `gpu3d` example `hlod` compares four viewing distances and checks
  draw reduction, stable silhouettes and resource reuse on a 64-house town.

- Play the current scene in an isolated editor world, pause, step or stop
  with keyboard and toolbar controls, and export a `--play` comparison.

- The `rollback` example verifies ECS state and replacement outcomes after
  delayed commands and authoritative world corrections with `ecs,session`.

- `cooked_scene` renders a compressed two-model gallery and exports raw
  pixels for comparison with the glTF-enabled build.

- The `profile` example exports host spans, GPU timings and byte counters
  for a skinned robot and checks its first frame against ordinary rendering.

- `packaged_scene` builds a standalone robot scene archive and renders it
  from disk with `data,gltf`.

- `skeletal --ik` renders a six-pose comparison of animated and constrained reaches.

- `physics3d --character` renders six poses and verifies a fixed-tick
  replay over a step, ramp and gap.

- `simulation` now supplies a fixed-tick day/night cycle and interruptible
  weather transitions. The `environment` example checks six GPU views against replay.

- Run the `hdr` example with `gpu3d` to compare lighting and post-processing
  across four views of an emissive scene.

- Enable `ability` for ECS attributes, resource costs, tag checks, cooldowns
  and independently expiring effects. The `ability` example uses `session`
  to verify each tick of a recorded duel.

- Enable `timeline` for serializable camera and entity tracks, smooth,
  linear and held keys, loop-aware event markers and silent seeking.
  The editor saves timeline edits with the scene and exports GPU frames.

- Press Tab in the scene editor to rename an entity and adjust transforms
  together. Apply records one undo step. Reuse the controls through
  `ui::widgets` and desktop input through `Window::poll_ui`.

- Connect 3D bodies through `physics::step3_with_joints`. Run `physics3d`
  with `--joints` to inspect the four joint types under gravity.

- Enable `scripting` to dispatch typed events against an entity's local
  position. The scene editor can author, link, run and save graphs, with
  one undo step for a run and its variable changes.

- `audio` exposes stereo PCM playback, spatial emitters and bus controls.
  The `spatial_audio` example renders a moving source to a WAV file.

- Enable `streaming` for bounded background terrain generation and camera-driven
  eviction. With `gpu3d`, upload tiles at three levels of detail.

- The `multiplayer` feature exposes authoritative TCP sessions. Run the
  `multiplayer` example to watch one of two clients disconnect and resume play.

- Enable `ai` for ECS agents, 3D navigation, sight and behavior trees.
  The `navigation` example adds `gpu3d` to render a two-agent detour.

- Animate a rigged glTF character through `render` with the `gltf` feature.
  The `skeletal` example exports a sequence of 120 frames.

- Simulate rotating 3D spheres and boxes through `physics` and render five
  snapshots of a stack, spinning box and bouncing ball with `physics3d`.

- Browse and assign glTF/GLB assets in the editor, pick visible geometry,
  orbit, pan and zoom the viewport, and drag transform handles. The optional
  `editor` feature now enables `gltf`.

- Enable `editor` for the desktop scene editor example. Inspect an ECS hierarchy,
  adjust local transforms in a GPU preview, undo and redo changes, and save
  version-one scene documents with conflict detection.

- `gpu3d` exposes resident GPU resources and instanced scene draws. The
  `gpu_scene` example checks shadows between separate meshes.

- Use `gpu3d` for metallic-roughness materials and directional shadows, or
  `gltf` to import mapped materials and run the `pbr` example.

- `gpu3d` exposes diffuse materials and lighting. Enable `gltf` or `full`
  to load self-contained glTF/GLB meshes and run `lit_model`.

- Enable `gpu3d` or `full` for offscreen indexed rendering. The `gpu_mesh`
  example checks a depth-tested pixel and optionally writes a PPM image.

- `platform` exposes input contexts, opposing buttons and analog dead zones.

- Register plugins via `ecs::Schedule` with `ecs`. Enable `tasks` or `full`
  for ordered background jobs through `ecs::Tasks`.

- The `data` feature exposes typed asset handles, background reads and
  dependency-aware reloads through `vonk_core::asset`.

- Enable `scene-file` to load and inspect versioned prefab trees through `vonk_core::prefab`.

- Guidance on choosing a clock feature and rerouting around a closed
  link. See the [detour example](examples/detour.rs).

- Select `camera`, `chunk`, `field`, `flow`, `graph`, `ledger`, `network`,
  `noise`, `placement`, `region`, `resource`, `routing`, `snap`, `spline`
  and `terrain` individually for world building and infrastructure simulations.
  `full` includes all fifteen modules. The default feature set is unchanged.

- [Getting started guide](README.md) for fixed updates, feature selection and examples.

- Select `foundation` for basic utilities, `world` for scene and entity systems with physics and tilemaps, or `full` for every engine group including desktop, GPU and debug tools.
- `audio` works on its own for mixing and enables playback when combined with `desktop`.

- Enable `geometry`, `collision` or `spatial` independently.
- `standard` exposes `collection` and `string`, also available separately. `data` exports `checksum`.

- Added a default `standard` feature and smaller feature groups for applications that disable defaults. Enable `session` for recording and playback.
- `rules` alone keeps rankings in memory. Add `data` to load and save scores.

### Changed

- Use `script::Graph` in benchmark filters for decode, encode and validate to distinguish these cases from `procedural::Graph`.

- Desktop `runtime::run` compensates for sleep overshoot. `VONK_FRAME_STATS`
  enables per-presentation diagnostics including polling, update, audio and draw time.

- **Breaking for exhaustive `procedural::Node` matches:** handle `Join`.
  Version 1 recipes remain readable and keep their original format. Adding
  a ninth node or joining fields in the editor upgrades the recipe to
  version 2. Update readers before distributing upgraded scenes.

- **Breaking for exhaustive `script::Op` matches:** handle `Slider(usize)`
  and `TextEquals(String, usize)`. Existing graphs and `dispatch` calls
  retain their behavior. Graphs using these nodes require an updated reader.

- **Breaking for minimal builds:** Add `audio` explicitly to `presentation`, `platform` or `desktop` if you use the mixer or playback device. Default builds still include audio.

- With defaults disabled, run `replay` with `--features session,data,collection,string`. Add `collision,spatial` for the collision demonstration.

- **Breaking:** Enable `hierarchy` or `prefab` explicitly if you previously relied on `ecs` for those exports. Select `collision` and `spatial` explicitly for both query engines. Each includes `geometry`.
- **Breaking:** Import stores, streams, snapshots and replay through `vonk_core::recording` with `session`. Import `crc32c` through `vonk_core::checksum` with `data`.

## Development history

- 2026-12-26 (`9734bad`): Added `render3d` to expose 3D rendering alongside math, geometry, collision and spatial queries.
- 2026-12-26 (`a08dbac`): Integrated physics, scenes and tilemaps, and included hierarchy and prefab support with `ecs`.
- 2026-12-25 (`65c4014`): Added access to the entity system and debugging tools.
- 2026-12-25 (`0ae1ed9`): Exposed shared game systems including boards, pathfinding, sessions, storage and scoring.
- 2026-12-25 (`9deeb92`): Integrated desktop input, presentation and audio.
- 2026-12-25 (`529332d`): Added simulation timing, settings, IDs, serialization and event replay.
- 2026-12-25 (`1b87e4d`): Established the engine entry point alongside the sandbox.
