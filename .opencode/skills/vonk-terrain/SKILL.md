---
name: vonk-terrain
description: Diagnose Vonk signed chunk boundaries, seeded terrain, erosion, field sampling or convex region splits.
---
Resolve paths from the [package index](../../../README.md#world-building-and-infrastructure). Read the owner's README, public contracts and registered tests. Isolate the first differing stage with a small fixed input:

- `vonk-chunk`: round-trip signed cells at -1, zero and both sides of a chunk boundary. Compare changed keys before and after a no-op.
- [World graphs](../../../docs/editor.md#procedural-world-graph): run `bash scripts/verify.sh --package vonk-core --features procedural --test procedural`. Check the seed, node index and input links before comparing heights. Compare joined fields at 64-sample offsets including the shared corner. On a GPU host run `cargo test --locked -p vonk-core --no-default-features --features editor --test editor world_ -- --include-ignored` to check reloaded pixels.
- [Water](../../../crates/vonk-core/README.md#water-simulation): run `bash scripts/verify.sh --package vonk-core --features terrain --test water`. Compare the first two wave ticks across depths, verify dry ridges block transmission and check displaced volume against the bed and waterline. Add `gpu3d` and include the ignored test for restored pixels.
- [Vegetation](../../../crates/vonk-core/README.md#streamed-vegetation): run `bash scripts/verify.sh --package vonk-core --features streaming --test vegetation`. Compare signed cells, scale, yaw and fade masks after eviction. On a GPU host include `gpu3d` and the ignored tests for instancing and coverage across both distance bands.
- `vonk-core` with `streaming`: run `bash scripts/verify.sh --package vonk-core --features streaming --test streaming`. Compare adjacent LOD borders, including normals. Jump beyond the resident square before collecting jobs and verify stale payloads never upload. On a GPU host use the [traversal example](../../../crates/vonk-core/README.md#terrain-streaming) and compare the first and last RGBA frames.
- For graph streaming, run `cargo test --locked -p vonk-core --no-default-features --features streaming,procedural,gpu3d --test streaming -- --include-ignored`. Check shared normals, stale jobs, upload counts and restored pixels.
- `vonk-noise` and `vonk-terrain`: sample shared world coordinates with the same seed in opposite generation orders. Compare heights before deformation, then slopes after one update.
- `vonk-field`: use a constant grid and one impulse; check edge sampling and normalization of a flat field.
- `vonk-region`: test a point on the proposed cut and compare both outputs against the original area with the suite tolerance.

Distinguish documented edge behavior from a suspected defect. Pin the smallest failing case in the owner. Check the same-name core feature separately when exposure changes.
