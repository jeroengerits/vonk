# vonk-geometry benchmarks

Compile the [geometry target](benches/vonk-geometry/main.rs) from the workspace
root with `cargo check --locked -p vonk-geometry --benches`.

| Source | Cases |
|---|---|
| [shapes.rs](benches/vonk-geometry/shapes.rs) | Paths, faces, boxes, solids, polygons and [query traits](README.md#geometry-capabilities). Includes `Aabb2/intersects_ray` and `Aabb2/try_expanded`. |
| [algorithms.rs](benches/vonk-geometry/algorithms.rs) | Raster and grid traversal, triangulation, Voronoi cells, simplification and contour extraction under `Algorithms/`. |

Trait cases use `Type/method/Trait` with an operand suffix when needed.
`Vector2/distance_to` exercises `vonk_geometry::Distance` on math vectors.
Inherent vector operations belong to the [math target](../vonk-math/BENCHMARKS.md).

For a requested comparison, save a baseline before changing the code and
use the same filter afterward:

```sh
cargo bench --locked -p vonk-geometry --bench vonk-geometry -- '^Aabb2/' --save-baseline reference
cargo bench --locked -p vonk-geometry --bench vonk-geometry -- '^Aabb2/' --baseline reference
```

Fixtures and owned input copies are prepared outside timing. The target uses
a 20 ms warmup, a 100 ms measurement window, 30 samples and 10,000 resamples.
Keep the toolchain, hardware and profile fixed across runs.
