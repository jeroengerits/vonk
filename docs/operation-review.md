# Operation review for Vonk 0.2

The [workspace checks](workspace.md#verification) cover package registration,
examples, tests and documentation. To compare the public operations of each
library with its benchmark callbacks, use an isolated documentation build:

```sh
cargo doc --locked --workspace --lib --all-features --no-deps --target-dir target/plans-audit
CARGO_TARGET_DIR=target/plans-audit python3 .github/check-benchmark-coverage.py --details
cargo check --locked --workspace --all-features --benches
```

The checker found 1,710 of 1,710 operations. It matches source text inside
timed callbacks. It skips batched setup and distinguishes `script::Graph`
from `procedural::Graph`. In `Client/receive`, the server tick precedes the
timer. A match establishes neither runtime performance nor the correctness
of a test assertion. These checks do not execute benchmarks.

The [original compiler inventory](https://github.com/jeroengerits/vonk/blob/22fda55/PLANS/operation-review.md)
records 1,530 operations. Its tables contain 1,512 individual findings and
18 rows with only a family summary. The following comparisons complete those
rows. Each package link opens the owning tests.

| Operation | Fixture and distinguishing assertion |
|---|---|
| [frame](../crates/vonk-animation/src/lib.test.rs) | Tick 123 at three ticks per frame wraps to index 1 of 8. At exactly 12 ticks the four-frame test wraps to zero; once mode holds frame 3. |
| [tween](../crates/vonk-animation/src/lib.rs) | Smooth interpolation at a quarter yields 15.625 out of 100. The doctest expects 10 out of 64, where linear interpolation would give 16. |
| [crc32c](../crates/vonk-checksum/src/lib.test.rs) | The timed 4 KiB block starts at zero. Known vectors check every split; an empty suffix must preserve even a nonzero prefix. |
| [max_flow](../crates/vonk-flow/src/lib.test.rs) | Three unit edges require reversing the first assignment. Flows `[0, 1, 1]` deliver two units; the helper also balances every node. |
| [Noise2::sample](../crates/vonk-noise/src/lib.test.rs) | Negative fractional coordinates exercise signed cells. Fixed values detect a different lattice hash and opposite traversal orders must agree. |
| [Noise2::fractal](../crates/vonk-noise/src/lib.test.rs) | The octave fixture checks base equivalence at one octave and relative weighting at multiple octaves. Invalid later coordinates reject the whole sample. |
| [Particle::position](../crates/vonk-particle/src/lib.test.rs) | A live tick yields `[5, 3]` at age 2 and no point at age 3, detecting inclusive expiry. |
| [Particle::repeating](../crates/vonk-particle/src/lib.test.rs) | The phase offset wraps tick 2 to `[1, 5]`; zero lifetime yields no particle. |
| [next_step](../crates/vonk-pathfinding/src/lib.test.rs) | A wall with one gap forces a detour. The small grid returns `(0, 1)` and rejects a blocked goal. |
| [next_step_by](../crates/vonk-pathfinding/src/lib.test.rs) | Cyclic traversal selects `c` en route to `d` and returns no move for an unreachable or identical destination. |
| [preview](../crates/vonk-placement/src/lib.test.rs) | Turning `(2, -1)` once about `(4, 3)` reaches `(5, 5)`. The occupied case blocks that last cell; ordered rotations distinguish swapped axes. |
| [route](../crates/vonk-routing/src/lib.test.rs) | The 255-step chain beats a cost-300 shortcut. Tests distinguish a cheaper replacement through a cycle from first discovery. |
| [RouteCache::route](../crates/vonk-routing/src/lib.test.rs) | Cold and warm calls use the same graph. Changing only restrictions changes the parallel trip, and a revision refreshes both directions. |
| [SceneStack::active](../crates/vonk-scene/src/lib.test.rs) | Editing the active scene from 5 to 6 changes the first unload to 6 and leaves scene 4 below it. |
| [SceneStack::apply](../crates/vonk-scene/src/lib.test.rs) | Pop operates on a prepared stack. The event sequence checks resume without a second load; clearing unloads both without resume. |
| [load](../crates/vonk-score/src/lib.test.rs) | A prewritten TURN score is read repeatedly. The TIME fixture reloads 50 and rejects a foreign identifier on update. |
| [rank](../crates/vonk-score/src/lib.test.rs) | Both scores of 50 rank second behind 30 under lowest-wins ordering. Counting equals would advance the rank. |
| [record](../crates/vonk-score/src/lib.test.rs) | A candidate of 12 leaves the existing 10 intact. The persistent test checks the winning score after competing writes. |

## Additional fixture checks

| Operations | Fixture and test evidence |
|---|---|
| [Package construction and lookup](../crates/vonk-asset/src/package.test.rs) | `pack` omits an unrelated source without changing bytes. `open` rejects truncation and orphan entries. `version` returns 1, `entries` follows canonical order and `get` preserves the scene's left and right dependencies. |
| [Package compression](../crates/vonk-asset/src/package.test.rs) | `compress_package` reduces the repeated fixture below half size and rejects garbage. `expand_package` restores the exact archive and rejects a short budget or corrupt stream. |
| [Samples and streams](../crates/vonk-audio/src/stereo.test.rs) | `Sample::new` rejects NaN. `write_wav` supplies the round trip, `Sample::wav` checks the frame limit, and `stream` consumes only the 44-byte header before playback. |
| [Stereo voices](../crates/vonk-audio/src/stereo.test.rs) | `new` bounds voice count and `play` rejects exhaustion. `set_bus` halves gain, `set_listener` moves output from right to left, `place` centers it and `stop` succeeds only once. `render` matches split buffers and clips after summing. |
| [Widgets](../crates/vonk-ui/src/widgets.test.rs) | `new` rejects duplicate IDs. After `layout`, `bounds` moves the narrow entry to x=0 and the footer to y=108. `focus` stays on 1, `widget` retains Pilot, `input` submits 1 and `paint` returns no commands for an empty viewport. |
| [Bodies and constraints](../crates/vonk-physics/src) | `Body3::new` prepares moving and fixed bodies. `impulse_at` changes spin off center. `step3` preserves momentum and rejects overflow atomically; `step3_with_joints` checks rod motion, hinge limits and rollback after an invalid joint. |
| [Character3::step](../crates/vonk-physics/src/character.test.rs) | A fast diagonal move stops at x≈1.69 against a thin wall, keeps z≈1 and retains ground support. |
| [Mesh and material imports](../crates/vonk-render/src/model.test.rs) | `import_gltf` checks red and green texels and a green multiplier of 0.5 in both JSON and binary. PBR import preserves metallic 0.9, roughness 0.95 and normal scale 0.8. Lit sampling checks separate screen positions. |
| [Lighting and uploads](../crates/vonk-render/src/gpu.test.rs) | Indexed geometry and uploaded meshes and materials are reused across scene draws. Moving the instances changes the shadow footprint. PBR compares shadowed pixels with indirect light alone; HDR checks highlights, bloom and occlusion. |
| [GPU effects](../crates/vonk-render/src/gpu.test.rs) | Particle draws compare replay pixels and scene depth. `render_lens` with both controls disabled matches HDR; smoothing redistributes edge intensity and focus preserves the sharp side at depth 0.5. The benchmark enables both controls. |
| [Skinning](../crates/vonk-render/src/skin.test.rs) | Compare uploaded skin poses at clip endpoints and after seeking back. The two-bone target and pole distinguish elbow orientation from tip position. |

GPU pixel assertions require a compatible adapter. The coverage count also
includes later operations outside the compiler inventory; it does not
represent a new compiler trace of every call or exhaustive branch coverage.
