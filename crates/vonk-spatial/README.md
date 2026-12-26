# vonk-spatial

Use `AabbQuery<Aabb3>` with `Bvh<3>` for static [3D scenes](../../docs/3d.md),
or `DynamicAabbTree<3>` for moving boxes. `Octree` partitions a fixed root
region. `Grid3`, `VoxelGrid` and `SparseVoxelOctree` store cell data.
See [ray candidates](src/bvh.test.rs) and [voxel tests](src/voxels.test.rs).

Use `AabbQuery<Aabb2>` to search a BVH or any of the mutable indexes below.
Each matching ID appears once.
Touching boxes count, and callers should handle results in any order.
Flat boxes and points participate in the same closed-boundary test.
After an update, searches use the replacement bounds, even if the previous
and current boxes share an index cell.
`MutableSpatialIndex` adds insertion, updates and removal for `RTree`,
`SpatialHash`, `DynamicAabbTree` and `QuadTree`. Each index
retains its own construction parameters and domain restrictions.
See the [shared interfaces](src/spatial.rs) and [cross-index tests](src/spatial.test.rs).

Use `SweepAndPrune::<2>::default()` for
all-pairs broad-phase detection. Insert closed AABBs by unique `u64` ID.
After updates or removals, `overlapping_pairs()` sorts endpoints again and
returns lexicographically sorted ID pairs including boundary contact.
See the [collision example](../vonk-collision/examples/contacts.rs) for swept bounds.

Choose a grid for cell values or an index for finding objects by position.
Import points and vectors from [vonk-math](../vonk-math/README.md), shapes and
`BoundingVolume` from [vonk-geometry](../vonk-geometry/README.md), and indexes from
`vonk_spatial`. See the [import guide](../../README.md#imports).

Run the example and tests from the workspace root:

```sh
cargo run --locked -p vonk-spatial --example spatial
cargo test --locked -p vonk-spatial
cargo test --locked -p vonk-spatial --test lib --test spatial --test bvh
cargo doc --locked -p vonk-spatial --no-deps
```

The [cross-index tests](src/spatial.test.rs) compare queries with direct
scans.

## Ray candidates

`Bvh::ray_candidates` returns object IDs in unspecified order. Look up each
candidate in your scene, test its shape, and keep the smallest hit distance
if you need the nearest object.

```rust
use vonk_geometry::{Aabb2, Ray2};
use vonk_math::{Point2, Vector2};
use vonk_spatial::Bvh;

let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
let tree = Bvh::<2>::try_new(&[(17, bounds)]).unwrap();
let ray = Ray2::try_new(Point2::new(1.5, 1.5), Vector2::X).unwrap();
assert_eq!(tree.ray_candidates(ray), [17]);
```

The ray starts inside the box. It misses the triangle with vertices
`(0, 0)`, `(2, 0)` and `(0, 2)` because it points away from the diagonal.
The [ray example](examples/spatial.rs) tests each candidate triangle and
checks the nearest hit against a full scan.

## Choosing spatial storage

Grids own their values. Object indexes copy points or closed boxes associated
with unique `u64` IDs; keep the corresponding objects in your scene. Rebuild
static indexes when those objects move. A failed mutation leaves the old
entry intact. `SpatialError` distinguishes invalid input, out-of-domain data,
size overflow, duplicate IDs and missing IDs.

Here n counts occupied cells or indexed objects, g counts all dense cells,
d is tree depth and b counts bucket links.
Space excludes query output. The last column describes worst-case queries,
including cases where overlapping bounds prevent pruning.

| Structure | Use and updates | Storage | Worst-case query |
|---|---|---|---|
| `Grid2<T>` | Fixed extent, one mutable value per cell | O(g) | O(1) lookup, O(g) iteration |
| `SparseGrid<T, 2>` | Signed keys, insert, replace or remove isolated cells | O(n) | O(n) lookup under collisions; expected O(1) |
| `SpatialHash<2>` | Moving boxes of similar size; overlap and radius queries | O(n + b) | O(n) scan for large or unaddressable queries; at most 4,096 buckets per entry |
| `QuadTree` | Moving boxes inside a fixed root; straddlers stay at the parent | O(1 + nd) | O(1 + nd), depth capped at 64 |
| `KdTree<2>` | Static points for nearest and radius searches | O(n) | O(n) nearest or radius; O(n log(k + 1)) for k ≥ 1 nearest |
| `Bvh<2>` | Static boxes for overlap or forward ray candidates | O(n) | O(n) |
| `DynamicAabbTree<2>` | Moving boxes with optional padding; enumerate touching pairs | O(n) | O(n) overlap, O(n²) pairs |
| `RTree<2>` | Mixed-size boxes with insertion, movement and removal | O(n) | O(n) |

Uniform cells include the lower face and exclude the upper. Dense buffers
vary X fastest.

Box queries include touching and flat boxes and return each matching ID once.
Treat results as unordered except for nearest neighbors, ordered by squared
distance then ID. Radius tests include equality. Each overlapping pair lists
the smaller ID first. For an exact shape hit, test the candidates against
the original shapes.

## Numerical boundaries

KD-tree distances and BVH centroids widen coordinates before arithmetic.
BVH rays include grazing contacts and forward hits beyond `f32::MAX`.
A dynamic tree keeps the tight box when
padding would overflow. If a radius search cannot form a finite bounding
box, the spatial hash scans all entries with the same squared-distance test.
