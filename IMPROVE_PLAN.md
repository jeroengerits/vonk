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
| R · unverified (live resize) | `vonk-render`, `vonk-runtime`, `vonk-window` · S | Quality switching, fallback, viewport tests and [desktop profiling](games/vonk-showcase/README.md#phase-1-labs) passed. Check live resize without losing the scene. |
| W · done ([replay](games/vonk-showcase/src/labs.test.rs)) | `vonk-core` environment, vegetation, water · S | Drive wind, rain, wetness and shoreline state from one seeded timeline. Reset restores the same surface state and buoy motion. |
| A · done ([device and WAV](games/vonk-showcase/README.md#verification)) | `vonk-audio` · S | Route positional impacts and weather through bounded voices. Moving the listener changes stereo balance; check device playback separately and retain mono fallback. |
| V · done ([braking](games/vonk-showcase/src/labs.test.rs)) | `vonk-physics` · S | Build a fixed-step suspension, steering and braking example with surface grip. Replay the same inputs on dry and wet ground; verify repeatability and different stopping distances. |
| K · done ([panel](games/vonk-showcase/README.md#phase-1-labs)) | `vonk-asset`, render model/cooked modules · S | Carry material maps, tangents and scale from source to a cooked showcase prop. Invalid reload retains the last valid asset. Preserve VSKN v1/v2. |
| U · unverified (live resize and keyboard) | Showcase controls and 2D overlay · S | [Controls and HUD](games/vonk-showcase/src/main.test.rs) implemented. Verify input focus and overlay placement after live resize. |

### Phase 2 — Integrate as dependencies land

| ID | Owner · needs | Deliverable and exit condition |
|---|---|---|
| M | Renderer · R, U | **First milestone.** Material and lighting lab with roughness, clear coat, moving light and adjustable shadows. Inspect highlights and contact shadows on desktop. Reset reproduces the chosen view. |
| L | Renderer · M, K | Add indirect probe lighting, rough reflections and glass transmission to the showroom. An offscreen object retains an environment fallback. |
| C | Renderer · L | Add camera paths, exposure control, selectable anti-aliasing and focus. Disable distracting effects independently. Inspect a moving shot for shimmer and reset artifacts. |
| P | `vonk-particle`, renderer · C, W | Connect rain and splashes to wind, water and depth. Bound particle counts and verify foreground geometry hides distant spray. |
| T | Render skin modules, showcase motion scene · K, V | Blend clips and use IK for grounded movement. Animate steering and wheel travel from physics. Pause and resume without snapping. |
| D | Showcase outdoor scene · W, A, U | Combine streamed terrain, foliage, water, changing sky and weather audio. Travel across a chunk boundary and reset without stale scenery or sound. |

### Phase 3 — Playable delivery

| ID | Owner · needs | Deliverable and exit condition |
|---|---|---|
| F | Showcase integrator · P, T, D | Drive from the showroom to a rain-lit waterfront. Connect headlights, wet reflections, spray, handling and sound. Expose the labs through the scene browser. Verify reset and a reduced-effects route. |
| G | Consumer maintainers · M | In parallel with later scenes, adopt a useful improvement in a suitable existing game or example. Check its original controls, style and fallback. Leave unrelated games alone. |
| H | Integrator · F, G | Publish launch commands, controls, supported settings, fallback behavior and remaining gaps. Update existing evidence and roadmap entries. |

## Verification and tracking

- Documentation only: check paths and task dependencies. Skip builds and tests.
- Behavior changes: use the smallest relevant regression first, then required owner and consumer checks per [workspace verification](docs/workspace.md#verification). Reuse passing results for unchanged code. Consolidate broader checks at integration.
- Visual changes: inspect one fixed scene or short movement on the actual adapter. Use a second capture only to investigate a discrepancy. Record hardware gaps as **unverified**. Keep simulation checks deterministic.
- No benchmark runs, stress sweeps or FPS promises. Use existing diagnostics when investigating a concrete problem. Benchmark compilation follows workspace rules.
- Update the ID cell once per batch: `ID · active`, `ID · blocked (reason)`, `ID · unverified (gap)` or `ID · done (evidence link)`. Done requires runtime use, relevant checks, documentation and affected changelogs.

**Later scope:** expand the labs into the full 15-scene collection. Prioritize remaining material, GI, atmosphere, animation, physics, vehicle and audio features by visible consumer need. Revisit a general render graph, temporal reconstruction, ray tracing, vendor upscalers, new crates and dedicated stress tooling only with a concrete requirement and a supported fallback.
