# Engine recommendation review

The [interactive showcase](../games/vonk-showcase/README.md) connects material and camera labs to a seeded waterfront driving demo. The route uses constrained steering, emissive headlight strips, a local reflection probe and linear billboard spray. Dynamic headlight shadows, scene-wide reflections and combined HDR particle rendering remain open.

For Cargo features, examples and workflow guides, see the [engine feature guide](features.md).

The original *Vonk vs Unreal Engine 5 — Gap analysis*, section 6, groups
52 recommendations into six phases. The table follows that order. Evidence
identifies an implementation or a reproducible check. A narrower check
leaves the broader recommendation open.

The [capability evidence inventory](engine-evidence.md) lists local checks
and regression names. The original numbered list is needed to verify exact
coverage of section 6.

| Phase | Evidence in the workspace | Limits and open verification |
| --- | --- | --- |
| 1. Engine foundations | [Scene documents](../crates/vonk-prefab/README.md) and the [editor](editor.md) use component inspection, serialization and persistent prefabs. [Catalog tests](../crates/vonk-asset/src/catalog.test.rs) cover typed handles and dependency reloads. [Plugin tests](../crates/vonk-core/tests/plugins.rs) cover registration and tasks. [Editor tests](../crates/vonk-core/tests/editor.rs) verify [button and axis capture](editor.md#runtime-rebinding), swaps, persistence, defaults and live play. | Two bindings per action. Stick directions and triggers activate digital actions. Controller IDs can change on reconnect. |
| 2. Modern 3D rendering | [GPU tests](../crates/vonk-render/src/gpu.test.rs) exercise meshes, shaders, materials, lights, shadows, instancing, fog and post-processing. [Model tests](../crates/vonk-render/src/model.test.rs) cover glTF. The [environment demo](3d.md#daylight-and-weather) renders a changing sky. | These are offscreen checks. They do not establish parity with all desktop rendering paths. |
| 3. Development tools | [Editor](editor.md) covers hierarchy, property inspection, asset browsing, transform gizmos, undo and redo. [UI authoring](editor.md#visual-ui-authoring), [Play in editor](editor.md#play-in-editor) and [automatic reload](editor.md#automatic-reload) have [GPU restoration tests](../crates/vonk-core/tests/editor.rs). [Catalog tests](../crates/vonk-asset/src/catalog.test.rs) cover debouncing and transactional dependency updates. [Typed widget payloads](editor.md#typed-widget-payloads) have [script tests](../crates/vonk-core/src/script.test.rs). | Play supports eight widgets and named root events. Scripts can compare submitted text with literals. Watching uses synchronous polling in the scene view. |
| 4. Gameplay | [3D guide](3d.md) and [character tests](../crates/vonk-physics/src/character.test.rs) cover physics, movement and skeletal animation. [Navigation](../crates/vonk-pathfinding/README.md), [audio](../crates/vonk-audio/README.md) and [abilities](../crates/vonk-core/src/ability.test.rs) cover navigation meshes, agent behavior, spatial mixing and gameplay abilities. [GPU tests](../crates/vonk-render/src/gpu.test.rs) compare screen particles with CPU samples and verify [world-space emitters](../crates/vonk-render/README.md#world-space-particles) against scene depth, camera changes and replay. | World particles are camera-facing squares with linear motion and read-only scene depth. Transparency follows emitter order. |
| 5. Large-scale worlds | [Streaming tests](../crates/vonk-core/src/streaming.test.rs) cover independent graph chunks, GPU reuse, eviction, regeneration and mixed detail boundaries. [Environment tests](../crates/vonk-core/src/environment.test.rs) cover weather and day/night. [Object LOD tests](../crates/vonk-render/src/hlod.test.rs) and the [town](3d.md#hierarchical-object-lod) verify proxy regeneration, transitions and GPU draw reduction. [Vegetation tests](../crates/vonk-core/src/vegetation.test.rs) and the [forest](../crates/vonk-core/README.md#streamed-vegetation) verify terrain placement, shadowed instanced crossfades and regeneration. [Water tests](../crates/vonk-core/src/water.test.rs) and the [lake](../crates/vonk-core/README.md#water-simulation) cover flooding, drainage, two-way buoyancy and GPU replay. The [World panel](editor.md#procedural-world-graph) and [graph tests](../crates/vonk-core/src/procedural.test.rs) cover seeded terrain authoring, connected fields, shared edges and serialization. | Automatic object LOD simplifies planar fans and uses one unshadowed material. Vegetation fades use 64 coverage ranks and can show stippled outlines. Buoys move vertically over disjoint 3×3 footprints. World graphs support 64 nodes and 4×4 fields. The editor previews the whole region. |
| 6. Multiplayer and production | [Multiplayer tests](../crates/vonk-session/src/multiplayer.test.rs) cover transport, dedicated server operation, player replication, prediction and correction. [ECS replication](../crates/vonk-core/src/replication.test.rs) verifies component deltas, two-client convergence and recovery after missed updates. [World rollback](../crates/vonk-session/src/rollback.test.rs) and the [ECS arena](../crates/vonk-core/examples/rollback.rs) verify convergence after input and snapshot corrections. [Scripts](../crates/vonk-core/src/script.test.rs) and [timelines](../crates/vonk-core/src/timeline.test.rs) cover visual scripting and cinematics. [Profiling](../crates/vonk-debug/README.md#capture-a-profile), [cooking](../crates/vonk-core/README.md#cooked-scene) and [compressed packaging](../crates/vonk-asset/src/package.test.rs) have executable checks. | Rollback requires game-defined images and retained in-memory history. ECS replication rebuilds mirrors from deltas and periodic full images, capped at 1 MiB. VSKN supports one rig and one mesh with up to 1,024 opaque primitives. |

## Production tooling

[Scalable text tests](../crates/vonk-text/src/scalable.test.rs) cover
loading, proportional multiline layout, antialiasing and clipping at 12,
24, 48 and 96 pixels. The [editor test](../crates/vonk-core/tests/editor.rs)
compares the two cached header labels against the exported frame. Complex
script shaping and automatic wrapping remain outside this implementation.

The first production tooling item in phase 6 is advanced profiling. Section
3 specifies CPU, GPU and memory. Run the linked example and inspect
`traceEvents` for `cpu` spans, `gpu` duration counters and `memory` byte
counters. Check `dropped` before interpreting a partial capture. The
example measures the main color pass and explicitly named resources.
Whole-process memory and other GPU passes are outside that measurement.

The [cooked gallery](../crates/vonk-core/README.md#cooked-scene) compares
source and runtime RGBA output with separate feature sets. The animated
[packaged scene](../crates/vonk-core/README.md#packaged-scene) compares the
source robot and two-material duet with a `data,gpu3d` runtime loading
VSKN v1 and v2 respectively.
[Skin tests](../crates/vonk-render/src/skin.test.rs) compare joint matrices,
IK and RGBA frames. An [independent fixture](../crates/vonk-render/src/cooked_skin.test.rs)
checks framing and playback without the glTF importer.
