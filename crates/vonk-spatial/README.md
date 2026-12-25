# vonk-spatial

Use `AabbQuery<Aabb2>` or `AabbQuery<Aabb3>` to search a BVH, a 3D BSP
tree or any of the mutable indexes below. Each matching ID appears once.
Touching boxes count, and callers should handle results in any order.
`MutableSpatialIndex` adds insertion, updates and removal for `RTree`,
`SpatialHash`, `DynamicAabbTree`, `QuadTree` and `Octree`. Each index
retains its own construction parameters and domain restrictions.
See the [shared interfaces](src/spatial.rs) and [cross-index tests](src/spatial.test.rs).

Use `SweepAndPrune::<2>::default()` or `SweepAndPrune::<3>::default()` for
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
scans. See [benchmarks](BENCHMARKS.md) for operation IDs and filters.

## Ray candidates

`Bvh::ray_candidates` returns object IDs in unspecified order. Look up each
candidate in your scene, test its shape, and keep the smallest hit distance
if you need the nearest object.

```rust
use vonk_geometry::{Aabb3, Ray3};
use vonk_math::{Point3, Vector3};
use vonk_spatial::Bvh;

let bounds = Aabb3::try_new(Point3::new(-1., -1., -1.), Point3::new(1., 1., 1.)).unwrap();
let tree = Bvh::<3>::try_new(&[(17, bounds)]).unwrap();
let ray = Ray3::try_new(Point3::new(-2., 0.9, 0.9), Vector3::X).unwrap();
assert_eq!(tree.ray_candidates(ray), [17]);
```

The ray crosses the box near its edge. If object 17 is a unit sphere
centered at the origin, the [sphere test](../vonk-geometry/README.md#shape-queries)
rejects it. The [mesh example](examples/spatial.rs) applies both steps to
triangle faces and checks the result against a full scan.

## Choosing spatial storage

Grids own their values. Object indexes copy points or closed boxes associated
with unique `u64` IDs; keep the corresponding objects in your scene. Rebuild
static indexes when those objects move. A failed mutation leaves the old
entry intact. `SpatialError` distinguishes invalid input, out-of-domain data,
size overflow, duplicate IDs and missing IDs.

Here n counts occupied cells or indexed objects, g counts all dense cells,
d is tree depth, p is the number of partition nodes and b counts bucket links.
Space excludes query output. The last column describes worst-case queries,
including cases where overlapping bounds prevent pruning.

| Structure | Dimensions | Use and updates | Storage | Worst-case query |
|---|---|---|---|---|
| `Grid2<T>`, `Grid3<T>` | 2, 3 | Fixed extent, one mutable value per cell | O(g) | O(1) lookup, O(g) iteration |
| `SparseGrid<T, D>` | 2, 3 | Signed keys, insert, replace or remove isolated cells | O(n) | O(n) lookup under collisions; expected O(1) |
| `SpatialHash<D>` | 2, 3 | Moving boxes of similar size; overlap and radius queries | O(n + b) | O(n) scan for large or unaddressable queries; at most 4,096 buckets per entry |
| `QuadTree`, `Octree` | 2, 3 | Moving boxes inside a fixed root; straddlers stay at the parent | O(1 + nd) | O(1 + nd), depth capped at 64 |
| `KdTree<D>` | 2, 3 | Static points for nearest and radius searches | O(n) | O(n) nearest or radius; O(n log(k + 1)) for k ≥ 1 nearest |
| `Bvh<D>` | 2, 3 | Static boxes for overlap or forward ray candidates | O(n) | O(n) |
| `DynamicAabbTree<D>` | 2, 3 | Moving boxes with optional padding; enumerate touching pairs | O(n) | O(n) overlap, O(n²) pairs |
| `BspTree` | 3 | Static boxes and caller-defined `BspNode` partition rooted at index zero | O(n + p) | O(n + p) overlap, at most 64 branches for point location |
| `RTree<D>` | 2, 3 | Mixed-size boxes with insertion, movement and removal | O(n) | O(n) |
| `VoxelGrid<T>` | 3 | Dense rectangular volume, set or clear individual voxels | O(g) | O(1) lookup, O(g) full visit |
| `SparseVoxelOctree<T>` | 3 | Power-of-two cube, set or clear along shared paths | O(1 + nd) | O(1 + d) lookup, O(1 + nd) full visit |

Uniform cells include the lower face and exclude the upper. Dense buffers
vary X fastest. Voxel visits use half-open integer ranges and borrow occupied
values. An invalid coordinate is an error; an empty voxel yields `Ok(None)`.

Box queries include touching and flat boxes and return each matching ID once.
Treat results as unordered except for nearest neighbors, ordered by squared
distance then ID. Radius tests include equality. Each overlapping pair lists
the smaller ID first. For an exact shape hit, test the candidates against
the original shapes. The [spatial example](examples/spatial.rs) indexes mesh
faces by their bounding boxes and selects the nearest triangle hit.

## Numerical boundaries

KD-tree distances and BVH centroids widen coordinates before arithmetic.
BVH rays include grazing contacts and forward hits beyond `f32::MAX`.
For BSP routing, points on the plane go to the front; boxes touching or
crossing it stay at the branch. A dynamic tree keeps the tight box when
padding would overflow. If a radius search cannot form a finite bounding
box, the spatial hash scans all entries with the same squared-distance test.
