# vonk-spatial benchmarks

Compile the [spatial target](benches/vonk-spatial/main.rs) from the workspace root
with `cargo check --locked -p vonk-spatial --benches`.

[spatial.rs](benches/vonk-spatial/spatial.rs) groups [storage operations](README.md#choosing-spatial-storage)
by workload. Cell cases cover grids, voxel storage and spatial hashing.
Static cases cover KD trees, BVHs and BSP trees. Dynamic cases cover region
trees, R-trees and dynamic AABB trees. IDs use `Type/operation` with a
case suffix for dimensions or input distributions.

For example, `Bvh/ray_candidates` measures candidate selection over prepared
boxes. Triangle intersection belongs to [vonk-geometry](../vonk-geometry/BENCHMARKS.md).
For a requested comparison, save a baseline before editing and use the same
filter afterward:

```sh
cargo bench --locked -p vonk-spatial --bench vonk-spatial -- '^Bvh/ray_candidates/' --save-baseline reference
cargo bench --locked -p vonk-spatial --bench vonk-spatial -- '^Bvh/ray_candidates/' --baseline reference
```

Keep setup and mutable resets outside timing. The target uses a 20 ms
warmup, a 100 ms measurement window, 30 samples and 10,000 resamples.
Keep the toolchain, hardware and profile fixed across runs.
