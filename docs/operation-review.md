# Operation review for Vonk 0.2

The [workspace checks](workspace.md#verification) cover package registration,
examples, tests and documentation. To compare the public operations of each
library with its benchmark callbacks, use an isolated documentation build:

```sh
cargo doc --locked --workspace --lib --all-features --no-deps --target-dir target/plans-audit
CARGO_TARGET_DIR=target/plans-audit python3 .github/check-benchmark-coverage.py --details > target/current-ops.tsv
git show 22fda55:PLANS/operation-review.md > target/original-operations.md
python3 scripts/check-operation-review.py target/original-operations.md target/current-ops.tsv
cargo check --locked --workspace --all-features --benches
```

The checker found 1,710 of 1,710 operations. It matches source text inside
timed callbacks. It skips batched setup and distinguishes `script::Graph`
from `procedural::Graph`. In `Client/receive`, the server tick precedes the
timer. A match establishes neither runtime performance nor the correctness
of a test assertion. These checks do not execute benchmarks.

The [original compiler inventory](https://github.com/jeroengerits/vonk/blob/22fda55/PLANS/operation-review.md)
records 1,530 distinct package/operation pairs. All survive in the 0.2.0
inventory. Of 1,512 rows with a findings column, three said `Pending`
(`Prefab`); another 18 lacked the column. This leaves 1,509 completed
findings and **21** to review. The first table completes all 21. The
archive links each operation to its source, test and timed call.

The 1,722 callback rows collapse to 1,710 distinct operations. Of the 180
additions, **43** were flagged by the [standardization review](https://github.com/jeroengerits/vonk/blob/22fda55/PLANS/standardize-crates.md#verification):
7 asset, 11 audio, 5 physics, 13 render and 7 UI. The exact render list
appears under `vonk-render` in the archived operation inventory. The tables
below also cover 27 further render additions, three file reload operations
and one prefab snapshot operation. `Window/poll_ui` already has an
individual finding in the archive, outside its tables.

The remaining 105 additions are outside that backlog: core 58, debug 5,
input 2, particle 3, pathfinding 8, session 25 and text 4. The script lists
those names separately. Their callback matches do not establish individual
assertion reviews. It checks inventory membership and counts; the fixture
comparisons below are manual source reviews.

## Archived operations

| Operation | Fixture and distinguishing assertion |
|---|---|
| [frame](../crates/vonk-animation/src/lib.test.rs) | Tick 123 at three ticks per frame wraps to index 1 of 8. At exactly 12 ticks the four-frame test wraps to zero; once mode holds frame 3. |
| [tween](../crates/vonk-animation/src/lib.rs) | Smooth interpolation at a quarter yields 15.625 out of 100. The doctest expects 10 out of 64, where linear interpolation would give 16. |
| [crc32c](../crates/vonk-checksum/src/lib.test.rs) | The timed 4 KiB block starts at zero. Known vectors check every split; an empty suffix must preserve even a nonzero prefix. |
| [max_flow](../crates/vonk-flow/src/lib.test.rs) | Three unit edges require reversing the first assignment. Flows `[0, 1, 1]` deliver two units; the helper also balances every node. |
| [Noise2::sample](../crates/vonk-noise/src/lib.test.rs) | Sampling `(-3.125, 2.375)` exercises signed cells. Fixed values detect a different lattice hash and opposite traversal orders must agree. |
| [Noise2::fractal](../crates/vonk-noise/src/lib.test.rs) | Combine five octaves at `(-3.125, 2.375)`. Tests check base equivalence at one octave and relative weighting at multiple octaves. Invalid later coordinates reject the whole sample. |
| [Particle::position](../crates/vonk-particle/src/lib.test.rs) | Sample age 17 of 60 with velocity `[1, -2]`. The shorter test yields `[5, 3]` at age 2 and no point at age 3, detecting inclusive expiry. |
| [Particle::repeating](../crates/vonk-particle/src/lib.test.rs) | Sample tick 121 with offset 3 after two lifetimes. The short fixture wraps tick 2 to `[1, 5]`; zero lifetime yields no particle. |
| [next_step](../crates/vonk-pathfinding/src/lib.test.rs) | A wall with one gap forces a detour from `(0, 0)` to `(15, 0)`. The small grid returns `(0, 1)` and rejects a blocked goal. |
| [next_step_by](../crates/vonk-pathfinding/src/lib.test.rs) | Search from 0 to 63 over wrapping byte neighbors. The cyclic test selects `c` en route to `d` and returns no move for an unreachable or identical destination. |
| [preview](../crates/vonk-placement/src/lib.test.rs) | Turning `(2, -1)` once about `(4, 3)` reaches `(5, 5)`. The occupied case blocks that last cell; ordered rotations distinguish swapped axes. |
| [Prefab::with](../crates/vonk-prefab/src/lib.test.rs#L19) | The callback adds `1` to an empty template. In the test, adding `9u8` to the second copy of a `4u8` leaf must yield `[4, 9]`; keeping the first value would yield `[4, 4]`. |
| [Prefab::child](../crates/vonk-prefab/src/lib.test.rs#L6) | The callback joins two empty templates. The nested test follows two child links to value 17 and counts one direct child. Flattening the tree fails; the sibling test also checks insertion order `[4, 9]`. |
| [Prefab::spawn](../crates/vonk-prefab/src/lib.test.rs#L23) | A root with component `1` and one child spawns into a fresh world. After spawning twice in one world, appending `!` to the first root leaves the second at `"a"` and both have their own `[4, 9]` children. This checks isolation, not numeric allocation order. |
| [route](../crates/vonk-routing/src/lib.test.rs) | The 255-step chain beats a cost-300 shortcut. Tests distinguish a cheaper replacement through a cycle from first discovery. |
| [RouteCache::route](../crates/vonk-routing/src/lib.test.rs) | Cold and warm calls use the same graph. Changing only restrictions changes the parallel trip, and a revision refreshes both directions. |
| [SceneStack::active](../crates/vonk-scene/src/lib.test.rs) | Copy the top after pushing 1. Editing the test’s active scene from 5 to 6 changes the first unload to 6 and leaves scene 4 below it. |
| [SceneStack::apply](../crates/vonk-scene/src/lib.test.rs) | Pop operates on a prepared stack. The event sequence checks resume without a second load; clearing unloads both without resume. |
| [load](../crates/vonk-score/src/lib.test.rs) | A prewritten TURN score is read repeatedly. The TIME fixture reloads 50 and rejects a foreign identifier on update. |
| [rank](../crates/vonk-score/src/lib.test.rs) | Rank 480 among 0 through 1023 with highest first. Under lowest-first ordering the test ranks both 50s second behind 30. Counting equals would advance the rank. |
| [record](../crates/vonk-score/src/lib.test.rs) | A candidate of 12 leaves the existing 10 intact. The persistent test checks the winning score after competing writes. |

## Standardization backlog

Each operation links to the assertion or its enclosing test. The number
after the operation locates the case in the linked benchmark source.
Tests often vary the timed input to expose failures hidden by a default,
symmetric or unchanged value.

### vonk-asset

[Cases](../crates/vonk-asset/benches/vonk-asset/main.rs#L9) use a scene referencing a 1,024-byte map.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [compress_package](../crates/vonk-asset/src/package.test.rs#L21) 25 | Compress the prepared archive. Repeated data must shrink below half the original size, ruling out a pass-through encoder; garbage fails. |
| [expand_package](../crates/vonk-asset/src/package.test.rs#L24) 28 | Expand at exactly the plain byte limit. Compare every restored byte and reject a short budget and damaged stream. |
| [pack](../crates/vonk-asset/src/package.test.rs#L79) 31 | Build from the scene root. Dropping the unrelated input in the diamond test leaves identical bytes, catching inclusion of unreachable assets. |
| [Package/open](../crates/vonk-asset/src/package.test.rs#L123) 34 | Open at exact length. A valid checksum on an orphan or forward edge must still fail graph validation. |
| [Package/version](../crates/vonk-asset/src/package.test.rs#L81) 37 | Read the parsed header. The diamond archive must report 1; this alone cannot distinguish a constant from decoding. |
| [Package/entries](../crates/vonk-asset/src/package.test.rs#L82) 40 | Borrow the manifest. The test expects map, left, right, scene in order, catching a repeated shared dependency or root-first traversal. |
| [Package/get](../crates/vonk-asset/src/package.test.rs#L86) 43 | Look up `map`. The test distinguishes its bytes from the scene’s two dependencies and requires no entry for `unused`. |

### vonk-audio

[Cases](../crates/vonk-audio/benches/vonk-audio/stereo.rs#L6) use 480 stereo frames of 0.25 and a four-voice, two-bus mixer.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [Sample/new](../crates/vonk-audio/src/stereo.test.rs#L155) 21 | Consume cloned frames. One NaN channel rejects the entire sample instead of leaking a nonfinite value into the mix. |
| [Sample/wav](../crates/vonk-audio/src/stereo.test.rs#L48) 24 | Decode at the 480-frame limit. Four mono frames succeed at four and fail at three, detecting off-by-one limits. |
| [write_wav](../crates/vonk-audio/src/stereo.test.rs#L115) 27 | Write to a preallocated vector. Asymmetric frames survive decoding and mixing as `[1, -1]` then `[0.75, 0]`; channel reversal fails. This is a joint encoder/decoder check. |
| [StereoMixer/new](../crates/vonk-audio/src/stereo.test.rs#L50) 34 | Allocate empty slots. A one-slot mixer accepts exactly one live voice, indirectly checking capacity. |
| [StereoMixer/set_listener](../crates/vonk-audio/src/stereo.test.rs#L81) 35 | Set the default listener. Moving the listener shifts live output from `[0, 0.25]` to `[0.125, 0]`; reversing its axis moves it right again. |
| [StereoMixer/set_bus](../crates/vonk-audio/src/stereo.test.rs#L76) 38 | Set bus 1 to 0.75. The test sets half gain, rejects NaN and still observes 0.25 on the right. |
| [StereoMixer/play](../crates/vonk-audio/src/stereo.test.rs#L51) 41 | Start a positioned sample on bus 1. An exhausted slot rejects a second play without replacing the first voice’s waveform. |
| [StereoMixer/stream](../crates/vonk-audio/src/stereo.test.rs#L28) 44 | Attach a cursor to bus 0. The counted reader consumes only 44 header bytes before render and releases its reference at the end. |
| [StereoMixer/place](../crates/vonk-audio/src/stereo.test.rs#L97) 54 | Remove placement from a live voice. The test instead centers it, checking equal channels and amplitude `0.25 / √2`; equality alone could accept silence. |
| [StereoMixer/stop](../crates/vonk-audio/src/stereo.test.rs#L107) 57 | Stop the prepared live ID. A later stop of the stale ID fails, catching accidental reuse. |
| [StereoMixer/render](../crates/vonk-audio/src/stereo.test.rs#L55) 60 | Fill 480 frames. The test compares a ten-frame waveform including its silent tail against streaming in chunks of three, exposing phase resets. |

### vonk-ui

[Cases](../crates/vonk-ui/benches/vonk-ui/main.rs#L6) use a Name field and Save button in a 320×120 column.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [Ui/new](../crates/vonk-ui/src/widgets.test.rs#L123) 19 | Construct from the prepared tree. A button and text field sharing ID 1 must fail, as must a zero-height scroll row. |
| [Ui/layout](../crates/vonk-ui/src/widgets.test.rs#L61) 22 | Resize to 480×160. Wider layout increases the left width and moves the right control, catching cached rectangles. |
| [Ui/input](../crates/vonk-ui/src/widgets.test.rs#L33) 29 | Advance focus with Next. After navigating and editing, Activate submits ID 1; releasing a press on a different target emits nothing. |
| [Ui/widget](../crates/vonk-ui/src/widgets.test.rs#L32) 36 | Fetch ID 1. After reflow the text fixture returns the edited `Pilot` value and limit 24, catching reconstruction from initial state. |
| [Ui/bounds](../crates/vonk-ui/src/widgets.test.rs#L28) 37 | Query ID 1. Narrowing moves the entry from positive x to zero while the footer stays at y=108. |
| [Ui/focus](../crates/vonk-ui/src/widgets.test.rs#L31) 38 | Read focus without dispatch. Reflow retains ID 1; blur clears it in the capture test. |
| [Ui/paint](../crates/vonk-ui/src/widgets.test.rs#L110) 40 | Paint with the default theme. The custom theme must emit a `[255, 0, 17]` fill and all fills fit 180×90; an empty list cannot pass. |

### vonk-physics

[Cases](../crates/vonk-physics/benches/vonk-physics/main.rs#L8) prepare fresh state for each motion.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [Character3/step](../crates/vonk-physics/src/character.test.rs#L21) 19 | Walk along X for 1/60 s on fixed ground. A fast diagonal step against a thin wall must stop at x≈1.69, retain z≈1 and stay grounded. |
| [step3_with_joints](../crates/vonk-physics/src/rigid.test.rs#L64) 32 | Step spheres linked at distance two under gravity. The moving rod maintains length two and relative speed above 1.8, excluding a rigid lock. |
| [Body3/new](../crates/vonk-physics/src/rigid.test.rs#L161) 45 | Construct a unit-mass cube at the origin. A mass-two box under force 8 moves one unit in X after half a second, indirectly checking stored mass and initial motion. |
| [Body3/impulse_at](../crates/vonk-physics/src/rigid.test.rs#L164) 46 | Apply X above the center. A rotated asymmetric box receiving 4Z at +Y must spin at 3 about X, exposing use of unrotated inertia. |
| [step3](../crates/vonk-physics/src/rigid.test.rs#L169) 53 | Step a touching floor and cube for 0.01 s. The loaded box reaches `(1, -2.5, 1)` and clears both force and torque; overflow must preserve earlier bodies. |

### vonk-render

[Cases](../crates/vonk-render/benches/vonk-render/gpu.rs) use a 320×240 target.
The mesh is a triangle at depth 0.5. The scene reuses eight identity
instances; the shadow view uses bias 0.001.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [import_pbr](../crates/vonk-render/src/model.test.rs#L9) 60 | Decode `metal.gltf`. Metallic 0.9, roughness 0.95 and normal scale 0.8 distinguish swapped factors from correct import. |
| [IndexedMesh/lit](../crates/vonk-render/src/gpu.test.rs#L787) 73 | Supply +Z normals and zero UVs. Replacing the normal with zero or a UV with NaN must reject otherwise valid indices before upload. |
| [import_gltf](../crates/vonk-render/src/model.test.rs#L173) 94 | Decode `canopy.gltf`. JSON and GLB each produce one 2×1 texture, red then green, with a separate 0.5 green multiplier. |
| [import_skin](../crates/vonk-render/src/skin.test.rs#L288) 203 | Parse `robot.gltf`. Invalid hierarchies and joint accessors fail before upload; the valid rig yields the hand positions below. |
| [Skin/durations](../crates/vonk-render/src/skin.test.rs#L260) 206 | Borrow the robot clip lengths. `[2, 2]` detects a missing clip or wrong time unit but cannot expose reordered equal lengths. |
| [Skin/pose](../crates/vonk-render/src/skin.test.rs#L266) 207 | Blend clips at 0.2 and 0.7 with weight 0.5. The independent midpoint test expects hand position `(0.2154163, 0.6504163, 0.5)` within tolerance, distinct from both endpoints. |
| [Gpu3/upload_skin](../crates/vonk-render/src/skin.test.rs#L380) 222 | Upload the robot rig. Indirect check: the rest hand is bright at `(160,100)` and dark at `(90,30)`; waving reverses these, exposing unusable weights or buffers. |
| [Gpu3/skin_mesh](../crates/vonk-render/src/skin.test.rs#L390) 227 | Apply a prepared blended pose to a reused upload. After motion, seeking to time 2 reproduces the entire rest frame, catching accumulated deformation. |
| [Gpu3/render_lit](../crates/vonk-render/src/model.test.rs#L223) 246 | Draw with 0.2 ambient and 0.8 directional light. Samples at x=16 and 48 isolate red and green; changing light direction checks normal response. |
| [Gpu3/render_pbr](../crates/vonk-render/src/model.test.rs#L83) 262 | Render a default material with shadow projection. A shadowed pixel darkens relative to clear and equals the indirect-only draw, catching lost emission or ambient light. |
| [Gpu3/upload_mesh](../crates/vonk-render/src/gpu.test.rs#L610) 265 | Upload the indexed triangle once per call. Indirect check: reuse uploaded geometry under shear and require the transformed normal to produce center intensity 26±1. |
| [Gpu3/upload_material](../crates/vonk-render/src/gpu.test.rs#L602) 268 | Upload the default PBR material. The multi-material scene checks red exceeds green at x=32 while the receiver carries a separate shadow, detecting a missing material binding. |
| [Gpu3/render_scene](../crates/vonk-render/src/gpu.test.rs#L603) 298 | Draw the resident batch. Moving casters restores x=64 to background and darkens x=80 at both sampled heights; replaying the old transforms restores the first frame. |

## Other additions reviewed

### vonk-asset

[Cases](../crates/vonk-asset/benches/vonk-asset/catalog.rs#L38) read the manifest with an 8,192-byte limit.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [FileWatch/new](../crates/vonk-asset/src/catalog.test.rs#L36) 40 | Create a zero-delay watch. A 100 ms watch seeds its first observation without announcing a change; subsequent polls test that the configured delay takes effect. |
| [FileWatch/poll](../crates/vonk-asset/src/catalog.test.rs#L44) 42 | Poll the same path at zero elapsed time. After a second edit at 90 ms the test stays quiet at 189 and fires at 190, detecting a timer started on the first edit. |
| [Catalog/reload_files](../crates/vonk-asset/src/catalog.test.rs#L57) 45 | Reload one prepared size entry. A repaired dependency graph changes three entries once, then zero; an oversized edit preserves the last good byte `3`. |

### vonk-prefab

[Case](../crates/vonk-prefab/benches/vonk-prefab/document.rs#L26) uses a prepared registry and world.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [Registry/capture_entity](../crates/vonk-prefab/src/document.test.rs#L29) 26 | Capture only the root. One node with one component, `label = ship`, rules out recursively exporting children or including private state. |

### vonk-render

[Cases](../crates/vonk-render/benches/vonk-render/gpu.rs) share the render setup above.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [FilmRenderer/with_triangle_access](../crates/vonk-render/src/film.test.rs#L23) 16 | Compile the triangle-access shader. The populated frame differs from empty and survives buffer growth and rebinding. |
| [FilmRenderer/new](../crates/vonk-render/src/film.test.rs#L37) 28 | Create a target with the film shader. Zero width fails; a 17×9 target subsequently yields exactly 612 bytes. |
| [FilmRenderer/adapter_name](../crates/vonk-render/src/film.test.rs#L45) 35 | Borrow the initialized adapter name. The test only logs it; manual inspection produced `Apple M4 Max`. No assertion protects this string. |
| [FilmRenderer/reload](../crates/vonk-render/src/film.test.rs#L68) 38 | Reload the same shader. Invalid source, missing post entry and incompatible layout all fail while retaining the previous pixels. |
| [FilmRenderer/set_environment](../crates/vonk-render/src/film.test.rs#L51) 41 | Upload 128×64 texels. The test rejects 8,191 texels and NaN after accepting the full array. |
| [FilmRenderer/render_packed](../crates/vonk-render/src/film.test.rs#L66) 47 | Draw indices 0,1,2 with twelve uniform vectors. Center RGBA `[128,0,87,128]` differs from opaque black at the corner; index 3 fails. |
| [FilmRenderer/gpu_us](../crates/vonk-render/src/film.test.rs#L46) 53 | Read after rendering. Before the first frame the result must be `None`; the post-frame optional duration is logged only. |
| [Surface/cook](../crates/vonk-render/src/gpu.test.rs#L675) 104 | Serialize the triangle surface. Re-encoding the decoded multi-map fixture must reproduce every byte; the test separately checks metallic 0.25. |
| [Surface/from_cooked](../crates/vonk-render/src/gpu.test.rs#L682) 105 | Decode prepared bytes. Truncation and malformed geometry must fail even when the ordinary round trip succeeds. |
| [Hlod/new](../crates/vonk-render/src/hlod.test.rs#L148) 120 | Build eight detail/proxy pairs at distance 10. Empty input and zero distance fail independently. |
| [Hlod/generate](../crates/vonk-render/src/hlod.test.rs#L40) 128 | Build from just the eight detailed meshes. At distance 100 a planar fan drops from four triangles to two; a nonplanar fan retains four. |
| [Hlod/replace](../crates/vonk-render/src/hlod.test.rs#L90) 135 | Replace object zero in a fresh tree. Compare edited frames against a fresh hierarchy across the fade; invalid indices preserve prior costs. |
| [Hlod/cost](../crates/vonk-render/src/hlod.test.rs#L143) 151 | Query from z=12. The mixed scene changes from `(3,12)` to `(2,8)` to `(1,8)` across viewpoints, distinguishing draw count from triangle count. |
| [Gpu3/render_particles](../crates/vonk-render/src/gpu.test.rs#L265) 173 | Draw a centered emitter at tick 60 without geometry. Compare pixels against the reference after edits and rewind; 257 emitters must fail. |
| [Gpu3/render_world_particles](../crates/vonk-render/src/gpu.test.rs#L193) 180 | Draw an emitter at z=0.5 at tick 60. Projected coverage changes from 64 to 16 to zero with depth, and replay at tick 12 restores identical pixels. |
| [Skin/surfaces](../crates/vonk-render/src/skin.test.rs#L14) 188 | Iterate the duet materials. The loaded factors must be red followed by green, detecting reordered or repeated primitives. |
| [Gpu3/upload_skin_primitive](../crates/vonk-render/src/skin.test.rs#L51) 195 | Upload duet primitive 1. Index 2 fails and the two valid primitives produce distinct colored masks with independent motion. |
| [Skin/cook](../crates/vonk-render/src/skin.test.rs#L121) 199 | Serialize the single-primitive robot. The VSKN v1 prefix and byte-identical recook distinguish this from the duet’s v2 header. |
| [Skin/from_cooked](../crates/vonk-render/src/skin.test.rs#L124) 200 | Decode the prepared robot. Clip lengths and sampled poses match the source, while partial records fail. |
| [Skin/pose_ik](../crates/vonk-render/src/skin.test.rs#L188) 219 | Apply two-bone controls to the blended pose. Flipping the pole changes elbow side while keeping the hand on target and segment lengths 0.34 and 0.36. |
| [Hlod/render](../crates/vonk-render/src/hlod.test.rs#L180) 279 | Reuse a warmed hierarchy at z=40. A stationary eye causes zero uploads; moving away evicts two buffers. |
| [Hlod/clear](../crates/vonk-render/src/hlod.test.rs#L227) 282 | Clear a pre-rendered hierarchy. Successive returns of 1 and 0 prove idempotence; rendering again recovers the original near pixels. |
| [Gpu3/render_faded](../crates/vonk-render/src/gpu.test.rs#L597) 301 | Apply `[0,32]` to eight instances with and without shadows. The split sweep requires exactly `64 − split` shaded samples and restores the original draw. |
| [Gpu3/render_profiled](../crates/vonk-render/src/gpu.test.rs#L629) 310 | Profile the resident batch. Output must match the unprofiled, nonblank reference. Timing availability is logged separately. |
| [Gpu3/render_fog](../crates/vonk-render/src/gpu.test.rs#L395) 313 | Draw gray fog at density 0.1. Blue fog in the test raises blue and lowers red, with a stronger shift at greater distance. |
| [Gpu3/render_lens](../crates/vonk-render/src/gpu.test.rs#L380) 333 | Enable edge smoothing and focus at 0.5. Disabling both reproduces HDR exactly; smoothing redistributes edge intensity and changing focus depth changes sharpness. |
| [Gpu3/render_hdr](../crates/vonk-render/src/gpu.test.rs#L424) 336 | Use default HDR. Highlight channels stay distinct below saturation, bloom brightens the neighboring pixel and occlusion darkens the ambient edge. |

## Execution evidence

On Apple M4 Max the five backlog packages passed 142 tests with zero ignored.
The eleven packages owning the 21 archived gaps passed 75 tests including
doctests, with zero ignored. The film command repeats two tests to print
the adapter. Reproduce with:

```sh
cargo test --locked -p vonk-asset -p vonk-audio -p vonk-ui -p vonk-physics -p vonk-render --all-features --tests -- --include-ignored --test-threads=1
cargo test --locked -p vonk-animation -p vonk-checksum -p vonk-flow -p vonk-noise -p vonk-particle -p vonk-pathfinding -p vonk-placement -p vonk-prefab -p vonk-routing -p vonk-scene -p vonk-score --all-features
cargo test --locked -p vonk-render --all-features --test film -- --ignored --nocapture
```

GPU pixel assertions require a compatible adapter. The coverage count also
includes later operations outside the compiler inventory; it does not
represent a new compiler trace of every call or exhaustive branch coverage.
