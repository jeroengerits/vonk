# Vonk upgrade plan

[Implementation prompt](IMPROVE_PROMPT.md) · [Feature guide](docs/features.md) · [Existing evidence](docs/engine-evidence.md) · [Known limits](docs/engine-roadmap.md)

**First milestone:** run `vonk-showcase` on desktop, change a material under moving light, reset the camera and reproduce the scene at a fixed tick. Then build one playable waterfront scene with weather, motion and sound.

## What to reuse

- `vonk-render` already has GPU meshes, PBR, directional shadows, HDR, bloom and occlusion. The [roadmap](docs/engine-roadmap.md) limits what offscreen tests establish about desktop output. Verify the presentation path first.
- `vonk-core` exposes rendering as `vonk_core::render`. Keep `gpu3d` usable without `gltf`; `gpu` and `desktop` have separate feature gates. [Col d’Or](games/col-dor/Cargo.toml) is a desktop consumer with optional acceleration.
- Start from [particles](crates/vonk-render/examples/particles.rs), the core environment, vegetation and water demos, cooked assets, skeletal playback, 3D physics, stereo mixing and existing profiling. Check current behavior before extending any of them.

## Execution

Unmarked rows are **pending**. Start a row as soon as its prerequisites land. Phase numbers indicate priority. After **S**, **R, W, A, V, K and U** can proceed together. Limit concurrency to available resources.

One integrator owns shared manifests, lockfile, exports, showcase registration, shared docs and changelog merges. One renderer owner sequences edits to `gpu.rs`, shared shaders and bindings. Other contributors work in separate modules and scene files. Hand off changes to shared files with the task ID. Merge each working slice independently.

### Phase 0 — Establish the shared contract

| ID | Owner | Deliverable and exit condition |
|---|---|---|
| S · done ([checks](games/vonk-showcase/README.md#verification)) | Integrator · `games/vonk-showcase` | Spire and Ring support seed, tick, camera, reset, capture and fallback reporting. Three tests passed with and without defaults. Apple M4 Max presented an 800×500 desktop frame. Inspected GPU Spire and software Ring captures. Physical key input remains unchecked. |

### Phase 1 — Parallel work

| ID | Owner · needs | Deliverable and exit condition |
|---|---|---|
| R · done ([resize](games/vonk-showcase/README.md#verification)) | `vonk-render`, `vonk-runtime`, `vonk-window` · S | Live resize preserved tick 37. GPU and CPU presets, fallback and timestamp reporting checked. |
| W · done ([replay](games/vonk-showcase/src/labs.test.rs)) | `vonk-core` environment, vegetation, water · S | Drive wind, rain, wetness and shoreline state from one seeded timeline. Reset restores the same surface state and buoy motion. |
| A · done ([device and WAV](games/vonk-showcase/README.md#verification)) | `vonk-audio` · S | Route positional impacts and weather through bounded voices. Moving the listener changes stereo balance; check device playback separately and retain mono fallback. |
| V · done ([braking](games/vonk-showcase/src/labs.test.rs)) | `vonk-physics` · S | Build a fixed-step suspension, steering and braking example with surface grip. Replay the same inputs on dry and wet ground; verify repeatability and different stopping distances. |
| K · done ([panel](games/vonk-showcase/README.md#phase-1-labs)) | `vonk-asset`, render model/cooked modules · S | Carry material maps, tangents and scale from source to a cooked showcase prop. Invalid reload retains the last valid asset. Preserve VSKN v1/v2. |
| U · done ([SDL input](games/vonk-showcase/README.md#verification)) | Showcase controls and 2D overlay · S | SDL keyboard events exercised the resized window. Focus, header bounds and reset covered by tests. |

### Phase 2 — Integrate as dependencies land

| ID | Owner · needs | Deliverable and exit condition |
|---|---|---|
| M · done ([GPU checks](games/vonk-showcase/src/main.test.rs)) | Renderer · R, U | **First milestone.** Material lab with roughness, clear coat, moving light and directional shadows. Apple M4 Max desktop presentation and fixed-frame reset checked. |
| L · done ([GPU test](crates/vonk-render/src/gpu.test.rs)) | Renderer · M, K | [Showroom](games/vonk-showcase/README.md#showroom-probe) uses hemispherical lighting, rough reflections and thin glass. Tested off-frustum spherical sources on Apple M4 Max. Arbitrary scene meshes are outside the probe. |
| C · done ([shots](games/vonk-showcase/README.md#camera-shots)) | Renderer · L | Arc and dolly, exposure, edge AA and depth focus. Inspected ticks 23–25 on Apple M4 Max and verified exact reset pixels. |
| P · done ([weather and depth](docs/engine-evidence.md)) | `vonk-particle`, renderer · C, W | Connect rain and splashes to wind, water and depth. Bound particle counts and verify foreground geometry hides distant spray. |
| T · done ([motion](games/vonk-showcase/src/stage.test.rs)) | Render skin modules, showcase motion scene · K, V | Two blended clips, ground-contact hand IK, wheel steering, suspension replay and restored pixels. |
| D · done ([crossing](games/vonk-showcase/src/stage.test.rs)) | Showcase outdoor scene · W, A, U | Streamed banks, foliage, water, changing sky and weather audio. Crossing at tick 160 and rewind verified. |

### Phase 3 — Playable delivery

| ID | Owner · needs | Deliverable and exit condition |
|---|---|---|
| F · done ([route](games/vonk-showcase/README.md#drive)) | Showcase integrator · P, T, D | Drive from the showroom to a rain-lit waterfront. Connect headlights, wet reflections, spray, handling and sound. Expose the labs through the scene browser. Verify reset and a reduced-effects route. |
| G · done ([gpu_scene](crates/vonk-core/examples/gpu_scene.rs)) | Consumer maintainers · M | Optional `--coat` on blue tiles. Original and coated runs passed the shadow checks. |
| H · done ([guide](games/vonk-showcase/README.md), [limits](docs/engine-roadmap.md)) | Integrator · F, G | Publish launch commands, controls, supported settings, fallback behavior and remaining gaps. Update existing evidence and roadmap entries. |

## Verification and tracking

- Documentation only: check paths and task dependencies. Skip builds and tests.
- Behavior changes: use the smallest relevant regression first, then required owner and consumer checks per [workspace verification](docs/workspace.md#verification). Reuse passing results for unchanged code. Consolidate broader checks at integration.
- Visual changes: inspect one fixed scene or short movement on the actual adapter. Use a second capture only to investigate a discrepancy. Record hardware gaps as **unverified**. Keep simulation checks deterministic.
- No benchmark runs, stress sweeps or FPS promises. Use existing diagnostics when investigating a concrete problem. Benchmark compilation follows workspace rules.
- Update the ID cell once per batch: `ID · active`, `ID · blocked (reason)`, `ID · unverified (gap)` or `ID · done (evidence link)`. Done requires runtime use, relevant checks, documentation and affected changelogs.

**Later scope:** expand the labs into the full 15-scene collection. Prioritize remaining material, GI, atmosphere, animation, physics, vehicle and audio features by visible consumer need. Revisit a general render graph, temporal reconstruction, ray tracing, vendor upscalers, new crates and dedicated stress tooling only with a concrete requirement and a supported fallback.
