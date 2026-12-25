# vonk-geometry benchmarks

Compile the [geometry target](benches/vonk-geometry/main.rs) from the workspace
root with `cargo check --locked -p vonk-geometry --benches`.

| Source | Cases |
|---|---|
| [shapes.rs](benches/vonk-geometry/shapes.rs) | Paths, faces, boxes, solids, polygons, meshes, terrain and [query traits](README.md#geometry-capabilities). Includes `Aabb3/intersects_ray`, `Aabb2/try_expanded`, `Plane/signed_distance_f64` and `Plane/signed_distance_range`. |
| [algorithms.rs](benches/vonk-geometry/algorithms.rs) | Raster and grid traversal, triangulation, Voronoi cells, simplification and contour extraction under `Algorithms/`. |

Trait cases use `Type/method/Trait` with an operand suffix when needed.
Vector distance retains `Vector2/distance_to`, `Vector3/distance_to` and
`Vector4/distance_to`. These cases exercise `vonk_geometry::Distance` on math
vectors. Inherent vector operations and `Barycentric/try_from_signed_areas`
belong to the [math target](../vonk-math/BENCHMARKS.md).

For a requested comparison, save a baseline before changing the code and
use the same filter afterward:

```sh
cargo bench --locked -p vonk-geometry --bench vonk-geometry -- '^Aabb3/' --save-baseline reference
cargo bench --locked -p vonk-geometry --bench vonk-geometry -- '^Aabb3/' --baseline reference
```

Fixtures and owned input copies are prepared outside timing. The target uses
a 20 ms warmup, a 100 ms measurement window, 30 samples and 10,000 resamples.
Keep the toolchain, hardware and profile fixed across runs.
