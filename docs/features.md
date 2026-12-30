# Engine feature guide

Choose a workflow below, then follow the linked guide for example scenes,
API calls and tests. Feature names refer to [vonk-core](../crates/vonk-core/Cargo.toml)
with defaults disabled. A comma joins features to enable together.
See the [import table](../README.md#imports) for Rust paths and the
[package index](../README.md#packages) for direct crate dependencies.

## Scenes, assets and input

| Features | What to use |
|---|---|
| `prefab`, or `scene-file` for persistence | [Instantiate prefabs](../crates/vonk-prefab/README.md#spawn-two-ships-with-attached-lights), [save hierarchies](../crates/vonk-prefab/README.md#persist-a-hierarchy) and inspect registered components in [entity properties](editor.md#entity-properties). |
| `data` | [Typed handles and dependency invalidation](../crates/vonk-asset/README.md#load-and-reload-typed-assets) keep the last valid assets available when a reload fails. The [editor watcher](editor.md#automatic-reload) also checks the scene and referenced files. |
| `ecs`, plus `tasks` for workers | [Register plugins and schedule systems](../crates/vonk-ecs/README.md#register-systems-and-schedule-work). Use bounded background jobs for work such as terrain generation. |
| `platform`, or `editor` for the controls panel | [Rebind actions](../crates/vonk-input/README.md#runtime-rebinding) to primary and alternate buttons or axis directions. The [controls panel](editor.md#runtime-rebinding) handles conflicts and saved profiles. Axis directions use separate press and release thresholds for digital actions. |

## Editor and gameplay events

Start with the [editor launch instructions](editor.md#launch). The `editor`
feature includes `scene-file`, `scripting`, `timeline`, `procedural`, `gltf`,
`desktop`, `data` and `scalable`. A game can select the runtime pieces separately.

1. Use the [asset browser](editor.md#assets) and [mesh gallery](editor.md#mesh-gallery)
   to populate a scene. Pick entities, edit transforms and properties, then
   undo or redo edits. [Play](editor.md#play-in-editor) runs a separate world.
2. With `platform`, build [retained widget trees](../crates/vonk-ui/README.md#widget-trees).
   The [UI designer](editor.md#visual-ui-authoring) supports placement, dragging,
   layout and property edits. Add `scalable` for [outline fonts](../crates/vonk-text/README.md#scalable-fonts),
   proportional layout and antialiased labels.
3. Use `scripting` for [visual event graphs](editor.md#visual-scripting).
   Wire button actions and [typed slider and text events](editor.md#typed-widget-payloads)
   to gameplay. Play captures values when the event occurs and rolls back a failed tick.
4. Author tracks and event markers in the [cinematic timeline](editor.md#cinematic-timeline).
   Use `timeline` for [playback](../crates/vonk-core/README.md#cinematic-playback)
   without launching the editor.

## Rendering and animation

With `gpu3d`, use `vonk_core::render::shader` for the [shared WGSL sources](../crates/vonk-shader/README.md).
Standalone renderers can depend directly on `vonk-shader`.

| Features | What to use |
|---|---|
| `gpu3d` | [Indexed GPU meshes and depth](3d.md#offscreen-gpu-rendering), [PBR texture maps, lighting and directional shadows](3d.md#metallic-roughness-and-shadows), [instanced scenes](3d.md#instanced-scenes) and [HDR post-processing](3d.md#hdr-lighting). |
| `gltf` for source files, `gpu3d` for cooked assets | [Import glTF or GLB](3d.md#import-a-lit-model), play [skeletal clips](3d.md#skeletal-animation) and apply [two-bone IK](3d.md#two-bone-inverse-kinematics). [Cooked skins](../crates/vonk-render/README.md#cooked-skins) support single-primitive VSKN v1 and multi-primitive v2 with shared rigs and per-primitive materials. |
| `presentation` for CPU emitters, `gpu3d` for GPU draws | [Seeded emitters](../crates/vonk-particle/README.md#emitters) and [GPU particles](../crates/vonk-render/README.md#gpu-particle-emitters). Choose screen space for overlays or camera-facing world particles for perspective and scene depth testing. |

## Gameplay

| Features | What to use |
|---|---|
| `physics` | [Rigid bodies](3d.md#rigid-bodies), [joints](3d.md#joints) and the [character controller](3d.md#character-controller). |
| `ai` | [3D navigation meshes and agent behavior](../crates/vonk-pathfinding/README.md#3d-navigation). Add `gpu3d` for the navigation demo. |
| `ability` | [Gameplay abilities](../crates/vonk-core/README.md#gameplay-abilities) on ECS entities. Add `session` for the replay example. |
| `audio` | [Spatial stereo mixing](../crates/vonk-core/README.md#spatial-audio). The desktop playback path uses the mono mixer. |

## Large worlds

1. Use `procedural` to [generate terrain](../crates/vonk-core/README.md#procedural-world-authoring)
   or edit the [archipelago](../crates/vonk-core/examples/editor/archipelago.json)
   in the [World panel](editor.md#procedural-world-graph). Version 1 keeps
   its eight-node format. Version 2 supports 64 nodes and up to 4×4 fields.
   X/Z joins blend both sides of a shared edge.
2. Use `streaming` for [camera-driven chunks](../crates/vonk-core/README.md#terrain-streaming).
   With `procedural,streaming`, `TerrainStream::from_graph` evaluates chunks
   independently and samples neighboring heights for matching normals.
   The editor previews the complete region.
3. Add `gpu3d` for [vegetation](../crates/vonk-core/README.md#streamed-vegetation).
   `Instances::smooth` fades detail into proxies and then out of view.
   [Directional shadows](3d.md#vegetation-shadows) follow the same coverage intervals.
   For other objects, [hierarchical LOD](3d.md#hierarchical-object-lod) supports
   authored proxies, generated planar fans and runtime replacement.
4. Use `simulation` for [daylight, sky lighting, fog and weather](3d.md#daylight-and-weather).
   Use `terrain` for [water](../crates/vonk-core/README.md#water-simulation).
   `Water::step_coupled` adds moving shorelines and two-way buoyancy to the
   available fixed-shore simulation.

Run the forest example from the workspace root on a machine with a GPU:

```sh
cargo run --locked -p vonk-core --no-default-features --features streaming,gpu3d --example vegetation -- target/vegetation.ppm
```

The example compares shadowed and unshadowed pixels, moves the camera,
evicts terrain and checks that the original frame returns byte for byte.

## Multiplayer and production

| Features | What to use |
|---|---|
| `multiplayer` | [Dedicated server and TCP clients](../crates/vonk-core/README.md#multiplayer), prediction, correction, interpolation and reconnect. |
| `replication` | [ECS replication](../crates/vonk-core/README.md#ecs-replication) with stable IDs. `Authority::encode_update` sends component deltas or full recovery snapshots. Clients validate the baseline before applying changes. |
| `ecs,session` | [World rollback](../crates/vonk-core/README.md#world-rollback) restores saved simulation state and replays inputs within retained history. |
| `debug-tools` and `gpu3d` | [CPU and memory profiles](../crates/vonk-debug/README.md#capture-a-profile) and [GPU pass timing](../crates/vonk-render/README.md#gpu-pass-timing). |
| `data,gltf` at import, `data,gpu3d` at runtime | [Cook surfaces](../crates/vonk-core/README.md#cooked-scene) and [package scenes](../crates/vonk-core/README.md#packaged-scene) with [compressed assets](../crates/vonk-asset/README.md#compressed-packages). |

For regression names, see the [capability inventory](engine-evidence.md).
The [roadmap](engine-roadmap.md) records known limits. The inventory uses
local numbering pending comparison with the original gap analysis.
