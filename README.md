# vonk

[![CI](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/jeroengerits/vonk/actions/workflows/ci.yml)

**Small spark. Infinite worlds.**

[vonk](https://github.com/jeroengerits/vonk) is a modular game engine written in Rust.
Its libraries work independently of the engine. Start with the [mesh ray query](#quick-start),
[find an operation](#find-an-operation), or choose a package below.

Cargo package names use hyphens (`vonk-collection`). Rust imports use underscores
(`vonk_collection::prelude::*`).

| Package | Purpose |
|---|---|
| [vonk-math](crates/vonk-math/README.md) | Coordinates, transformations, interpolation and fixed-size linear algebra. No runtime dependencies. |
| [vonk-geometry](crates/vonk-geometry/README.md) | Shapes, queries, mesh operations and algorithms on `vonk_math` types. |
| [vonk-spatial](crates/vonk-spatial/README.md) | Grids and indexes using `vonk_math` and `vonk_geometry`. |
| [vonk-collision](crates/vonk-collision/README.md) | 2D and 3D convex collision queries and linear casts. |
| [vonk-string](crates/vonk-string/README.md) | UTF-8 text, label templates, wildcard matching and natural sorting. No runtime dependencies. |
| [vonk-collection](crates/vonk-collection/README.md) | Iterator extensions for grouping, indexing, selection, sets and ranking. No runtime dependencies. |
| [vonk-core](crates/vonk-core/src/lib.rs) | Library entry point for the engine. It has no public runtime API yet. |
| [vonk-sandbox](crates/vonk-sandbox/src/main.rs) | Minimal executable that depends only on `vonk-core`. |

## Quick start

Use Rust 1.101 or newer. From the workspace root, run
the [mesh example](crates/vonk-spatial/examples/spatial.rs) to exercise `vonk_math`,
`vonk_geometry` and `vonk_spatial`. It checks the nearest ray hit against a full triangle scan.

```sh
cargo run --locked -p vonk-spatial --example spatial
```

## Imports

Add each library you use as a direct dependency. `vonk_math::prelude` brings
common scene types and `ApproxEq` into scope. Pair it with `vonk_geometry::prelude::*`
for common query traits. Import concrete shapes and indexes explicitly.

| Operation | Crate | Examples |
|---|---|---|
| Core types, functions and prelude | `vonk_math` | `Scalar`, `Point3`, `Vector3`, `Barycentric`, `Isometry3`, `Projection3`, `Interval`, `ApproxEq`, `DecompositionError` |
| Shapes and intersection results | `vonk_geometry` | `Aabb2`, `Ray3`, `Plane`, `Sphere`, `TriangleMesh`, `RayPlaneIntersection` |
| Common query and measurement traits, including implementations on math types | `vonk_geometry::prelude::*` | `Distance`, `Contains`, `BoundingVolume`, `Transformable`, `RayCast`, `ShapeCast` |
| Geometry algorithms and failures | `vonk_geometry` | `dda2`, `bresenham`, `simplify_polyline3`, `delaunay2`, `marching_cubes`, `GeometryError` |
| Storage, indexes and failures | `vonk_spatial` | `Grid2`, `Bvh`, `KdTree`, `BspNode`, `SpatialHash`, `SweepAndPrune`, `VoxelGrid`, `SpatialError` |
| Shared box queries and mutations | `vonk_spatial` | `AabbQuery`, `MutableSpatialIndex` |
| Convex collision detection | `vonk_collision` | `Query::shape_cast_vector`, `Penetration::try_translation_vector`, `RayHit::try_point`, `ClosestPoints::try_points`, `CollisionError` |
| Text and labels | `vonk_string` | `slice_chars`, `truncate_chars`, `reverse_chars`, `collapse_whitespace`, `to_snake_case`, `to_kebab_case`, `ellipsize`, `format_named` |
| Asset names | `vonk_string` | `matches_wildcard`, `natural_cmp`, `split_numeric_suffix` |
| Iterator queries | `vonk_collection::prelude::*` | `group_by_key`, `try_key_by`, `duplicates_by`, `sole`, `difference`, `top_by` |

For a ray query, build a bounding volume hierarchy (BVH) from pairs of
object IDs and boxes. A candidate ID means the ray intersects the box.
Test the corresponding shape before reporting a hit. Here the ray crosses
a corner of the sphere's bounding box and misses the sphere itself.

```rust
use vonk_geometry::{Aabb3, Ray3, Sphere};
use vonk_math::{Point3, Vector3};
use vonk_spatial::Bvh;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).ok_or("sphere")?;
    let bounds = Aabb3::try_new(Point3::new(-1., -1., -1.), Point3::new(1., 1., 1.))
        .ok_or("bounds")?;
    let tree = Bvh::<3>::try_new(&[(17, bounds)])?;
    let ray = Ray3::try_new(Point3::new(-2., 0.9, 0.9), Vector3::X).ok_or("ray")?;
    assert_eq!(tree.ray_candidates(ray), [17]);
    assert_eq!(sphere.ray_intersection(ray), None);
    Ok(())
}
```

Import `vonk_geometry::Distance` for `point.distance_to(&other)`. The inherent
`point.distance(other)` method needs only `vonk_math`.

## Try the examples

Run an example from the workspace root with `cargo run --locked -p <package> --example <name>`.
Each example checks its results with assertions, so a successful run can be silent.

```sh
cargo run --locked -p vonk-collision --example contacts
```

| Package | Example | What it demonstrates |
|---|---|---|
| `vonk-collision` | [contacts](crates/vonk-collision/examples/contacts.rs) | Separate overlapping boxes and find the earliest hit during a sweep. |
| `vonk-math` | [coordinates](crates/vonk-math/examples/coordinates.rs) | Interpolate over a triangle and convert the sample position to polar coordinates. |
| `vonk-math` | [least_squares](crates/vonk-math/examples/least_squares.rs) | Fit a line and check the rank of the design matrix. |
| `vonk-geometry` | [geometry](crates/vonk-geometry/examples/geometry.rs) | Find the nearest point on a sphere, transform a normal and project a point into camera space. |
| `vonk-geometry` | [algorithms](crates/vonk-geometry/examples/algorithms.rs) | Build a convex hull, partition a box and cast a ray against an extracted surface. |
| `vonk-spatial` | [spatial](crates/vonk-spatial/examples/spatial.rs) | Compare a BVH ray query with a full mesh scan. |
| `vonk-collection` | [inventory](crates/vonk-collection/examples/inventory.rs) | Count loot by item. |
| `vonk-collection` | [entities](crates/vonk-collection/examples/entities.rs) | Rank team members by health. |
| `vonk-collection` | [assets](crates/vonk-collection/examples/assets.rs) | Detect duplicate or missing asset keys. |

## Find an operation

- [Math](crates/vonk-math/README.md): check coordinate conventions, transformation order and numerical limits.
- [Geometry](crates/vonk-geometry/README.md#geometry-capabilities): look up supported shape queries, operand pairs and sample inputs.
- [Spatial storage](crates/vonk-spatial/README.md#choosing-spatial-storage): compare indexes by update strategy, storage and query cost.
- [Collision](crates/vonk-collision/README.md): choose a query for convex shapes and interpret contact results.
- [Strings](crates/vonk-string/README.md): format labels and sort numbered animation frames.
- [Collections](crates/vonk-collection/README.md#choosing-an-operation): choose an iterator operation for grouping, selection or ranking.

Generate the API reference locally with `cargo xdocs --open`. Select a crate
in the sidebar or open `target/doc/<crate>/index.html`, for example
`target/doc/vonk_collision/index.html` or `target/doc/vonk_geometry/index.html`.

```sh
cargo doc --locked --workspace --no-deps
```

## Verify changes

See the [CI guide](.github/CI.md) for tool requirements, coverage reports,
dependency policy, API compatibility and how to rerun a failed job locally.

```sh
bash .github/ci/quality.sh
bash .github/ci/rust.sh default
```

The [Cargo aliases](.cargo/config.toml) run workspace checks with the lockfile:
`cargo xtest` runs library, binary and integration tests, `cargo xdoctest` runs
documentation examples, `cargo xcheck` checks all targets, and `cargo xlint`
runs Clippy with warnings denied. The [registration check](.github/check-test-targets.sh)
compares source modules and sibling tests with Cargo targets using Bash and `jq`.

```sh
cargo fmt --all -- --check
bash .github/check-test-targets.sh
cargo test --locked --workspace --lib --bins --tests
cargo test --locked --workspace --doc
cargo check --locked --workspace --examples
cargo check --locked --workspace --benches
cargo +stable clippy --locked --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps
```

The two test commands run the workspace tests and Rustdoc examples separately.
For a single library, use its package name, for example `cargo test --locked -p vonk-collection`.
Benchmark checks compile the definitions
without running measurements. See the [vonk-math](crates/vonk-math/BENCHMARKS.md),
[vonk-geometry](crates/vonk-geometry/BENCHMARKS.md), [vonk-spatial](crates/vonk-spatial/BENCHMARKS.md),
[vonk-collision](crates/vonk-collision/BENCHMARKS.md), [vonk-string](crates/vonk-string/BENCHMARKS.md)
and [vonk-collection](crates/vonk-collection/BENCHMARKS.md)
guides for case names and baselines.
