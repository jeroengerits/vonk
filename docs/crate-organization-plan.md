# Vonk crate organization plan

**Implemented:** The [package index](../README.md#packages) and [workspace members](../Cargo.toml) use the same nine groups. Each package has one home. Existing paths, public imports and dependency boundaries remain intact.

## Finding the right test

Start with the symptom and follow the [maintenance workflow](../AGENTS.md#maintenance-skills) across groups as needed.

- **Missed menu tap:** Check [input across frames without ticks](../crates/vonk-input/src/lib.test.rs), then [menu hit regions and disabled items](../crates/vonk-ui/src/lib.test.rs).
- **Replay mismatch:** Compare [session command order and empty ticks](../crates/vonk-session/src/lib.test.rs) with [live and restored execution](../crates/vonk-core/src/lib.test.rs).
- **Missing collision pair:** Check [spatial candidates](../crates/vonk-spatial/src/spatial.test.rs) and independently test [the exact pair](../crates/vonk-collision/src/query.test.rs).

## Boundaries to preserve

- Keep dependencies explicit at the package level. For example, `score` uses `serialization` and `storage`; `pathfinding` uses `board`. Group membership alone grants no new dependencies.
- Keep `math` free of runtime dependencies. Geometry uses math; spatial and collision use both. Collision uses spatial only in development.
- Preserve `checksum` as a shared dependency of `event` and `serialization`. Keep the `sqlite`, `desktop` and `debug-tools` features opt-in where currently optional.
- Preserve `core`'s public exports and distinguish its development dependencies from its normal dependencies. Ricochet and Starbounder import geometry, collision and math directly. Keep the sandbox's empty entry point and sole `vonk-core` dependency.
- Keep skill routing based on symptoms. For example, a lost menu activation starts in `vonk-frame-loop` even though `ui` belongs to Presentation.

## Consolidation decisions

**Keep board and pathfinding separate.** Their shared history covers extraction (`0ae1ed9`) and workspace benchmark removal (`8177a50`). Neither demonstrates recurring coordinated maintenance. A compatibility wrapper would keep both packages while moving search into board-only builds. Revisit if changes repeatedly touch both implementations. Before any merge, test equal-length routes against `vonk_board::neighbors` order, unreachable goals, Lantern replay and the existing `vonk_pathfinding::next_step` import.

**Keep flat directories.** The index covers the three navigation cases above. Nesting would require changing the [test discovery globs and event path](../.github/check-test-targets.sh), console workspace detection, generator prompts and fixtures, manifests, CI, docs and skills. If directory browsing remains a problem, pilot one group separately and compare discovered test targets before and after.

## Verification and rollback

For the index change, compare the package list against `Cargo.toml` and check local links. For a merge or move, run the following from the workspace root:

```sh
bash .github/check-test-targets.sh
cargo xtest
cargo xdoctest
cargo check --locked --workspace --benches
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps
```

Exercise affected optional features separately, including default builds without them. Check all four games and the sandbox. Compile benchmarks only. Reject the pilot if imports break, test coverage disappears, default dependencies expand unexpectedly or replay behavior changes. Keep each pilot in a separate commit so it can be reverted while retaining the package index.
