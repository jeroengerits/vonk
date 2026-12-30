# vonk-geometry

For [3D scenes](../../docs/3d.md), use `Ray3`, `Plane`, `Triangle3`, `Aabb3`,
`Obb3`, `Sphere` and `Capsule3`. `Frustum` supports visibility tests.
`TriangleMesh` describes a surface; use `ConvexPolyhedron` for a closed convex
solid. See [mesh queries](src/meshes.test.rs) and [bounds tests](src/bounds.test.rs).

For `vonk_core::geometry`, enable `geometry` on `vonk-core`.

Use `vonk_geometry::prelude::*` alongside `vonk_math::prelude::*` to bring common
query traits into scope. Import shapes directly, such as `vonk_geometry::Circle`.
See the [query guide](src/lib.rs) for a task-to-trait reference.

For `Aabb2` and `Circle`, `shape_cast_f64` takes a full
displacement array and preserves the first contact fraction before rounding
to `ShapeCast`'s `UnitInterval`. Use [vonk-collision](../vonk-collision/README.md)
for mixed convex pairs, two moving bodies or contact geometry.

Circle casts include both endpoints. A point moving down the line `x = 1`
from positive `y` to zero first touches the unit circle centered at the
origin at `(1, 0)`, at fraction `1`. Use `contains` or `intersects`
to check initial overlap. A rounded center distance can hide a small gap.

Use shapes, queries and geometric algorithms with points, vectors and
transformations from [vonk-math](../vonk-math/README.md). The [geometry example](examples/geometry.rs)
finds a nearest point on a circle through a generic query.
See the [import guide](../../README.md#imports) for a ray query using all three libraries.

Run the examples and tests from the workspace root:

```sh
cargo run --locked -p vonk-geometry --example geometry
cargo run --locked -p vonk-geometry --example algorithms
cargo test --locked -p vonk-geometry
cargo test --locked -p vonk-geometry --test traits --test bounds --test paths
cargo doc --locked -p vonk-geometry --no-deps
```

## Shape queries

Import shapes directly from `vonk_geometry`. Each `try_new` checks the input and returns
`None` for invalid geometry. Use `Point2` for positions and vectors
for directions. A `ray_intersection` returns the nearest forward distance in
world units, or `None` for a miss or an unrepresentable distance. Rays starting
in a filled region hit at zero.

These parallel rays start two units to the left of the circle's center.
The first reaches the boundary after one unit. The second misses.

```rust
use vonk_geometry::{Ray2, Circle};
use vonk_math::{Point2, Vector2};

let circle = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
let center_ray = Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap();
let offset_ray = Ray2::try_new(Point2::new(-2., 1.1), Vector2::X).unwrap();
assert_eq!(circle.ray_intersection(center_ray), Some(1.));
assert_eq!(circle.ray_intersection(offset_ray), None);
```

For a box, `intersects_ray` tests the closed forward interval in `f64`.
This includes grazing hits and distances too large for `ray_intersection`.
`try_expanded` rounds each face outward and rejects negative, nonfinite or
unrepresentable padding.

## Geometry capabilities

Import [capability traits](src/traits.rs) from the crate root. Each trait is
open to implementations on your own types. Name the operand for pair queries
and constrain associated types when the dimension matters:

```rust
use vonk_geometry::{ClosestPoint, Distance};
use vonk_math::{Point2, Scalar};

fn nearest<S: ClosestPoint<Point = Point2> + Distance<Point2>>(
    shape: &S, p: Point2,
) -> (Point2, Scalar) {
    (shape.closest_point(p), shape.distance_to(&p))
}
```

| Capabilities | Supported queries |
|---|---|
| `Contains`, `ClosestPoint`, `Distance` | Closed regions include their boundaries. Points and vectors support same-type distance. |
| `SignedDistance` | Boxes, circles and capsules are negative inside. |
| `Intersects`, `Intersection` | Intervals and axis-aligned boxes return their closed overlap. Lines and segments return enums that preserve coincidence. Circles have a Boolean test. |
| `RayCast`, `ShapeCast` | `ray_cast` uses world units. `moving.shape_cast(&fixed, displacement)` returns the first fraction in `[0,1]` for two circles or two axis-aligned boxes of the same type. Initial contact returns zero. |
| `BoundingVolume`, `SupportMap` | Bounds round outward. Support queries take a `UnitVector2` and break ties deterministically. Unrepresentable results return `None`. |
| `Centroid` | Uses uniform geometric weight. The centroid of a concave polygon can lie outside its perimeter. |
| `Transformable` | `try_transform(&pose)` applies an isometry and revalidates the result. Axis-aligned boxes produce oriented boxes. |
| `SampleSurface`, `SampleInterior` | Circles and axis-aligned boxes take independent `UnitInterval` coordinates. Closed endpoints may reach boundaries. Zero measure returns `None`. |

Use `intersects_with` when only the predicate matters. `intersection_with`
returns `None` for empty or unrepresentable geometry. For example, overlapping
segments return `SegmentIntersection::Segment` while the inherent
`intersection` still reports only unique points. See the [generic tests](src/traits.test.rs)
for the complete operand and dimension matrix and [geometry example](examples/geometry.rs)
for a working query. When precision matters, call `distance_to` directly:
rounding the closest point before measuring can lose separation.

## Shape pairs

`Contains` asks whether the receiver contains the entire operand. `ShapeCast`
moves the receiver against a stationary operand. A stationary sweep returns
zero for initial contact and `None` for separation. A hit exactly at the end
of the displacement counts. Nonfinite displacements return `None`.

| Operands | Traits | `Intersection` output |
|---|---|---|
| Two `Interval` values | `Contains`, `Intersects`, `Distance`, `Intersection` | `Interval`, including a shared endpoint |
| Two `Aabb2` values | `Contains`, `Intersects`, `Distance`, `Intersection`, `ShapeCast` | Same box type, including zero extents |
| Two `Circle` values | `Contains`, `Intersects`, `Distance`, `ShapeCast` | — |
| Two `Line2` values | `Intersects`, `Intersection` | `LineIntersection`: point or line |
| Two `LineSegment2` values | `Intersects`, `Intersection` | `SegmentIntersection`: point or segment |

## Sampling

Supply independent uniform `UnitInterval` values (`U` below). The same input
always selects the same point. Both endpoints are valid, so an interior
sample can land on the boundary. An unrepresentable result or zero measure
for the requested distribution gives `None`.

| Shape | `SampleSurface` input | `SampleInterior` input | Mapping |
|---|---|---|---|
| `Circle` | `U` | `[U; 2]` | Turn fraction, then square root of the area fraction for radial scaling |
| `Aabb2` | `U` | `[U; 2]` | Edges weighted by length; independent interior coordinates |

## Shape families

In the table below, **projection** includes `ClosestPoint` and `Distance` to a
point. **Bounds** means `BoundingVolume`, **support** means `SupportMap`, and
**motion** means `Transformable` with the matching isometry. The pair and
sampling tables above list additional operations.

| Types | Point queries and properties |
|---|---|
| `Interval` | Scalar containment, projection and centroid |
| `Point2` | Same-type distance, centroid, bounds, support and motion |
| `Vector2` | Same-type distance |
| `Line2`, `Ray2` | Projection and motion |
| `LineSegment2` | Projection, centroid, bounds, support and motion; ray cast in 2D |
| `Triangle2`, `Quad2` | Containment, projection, ray cast, bounds, centroid and motion; support for triangles |
| `Aabb2`, `Obb2`, `Circle`, `Capsule2` | Containment, projection, signed distance, ray cast, bounds, support, centroid and motion |
| `Ellipse` | Containment, projection, ray cast, bounds, support and centroid |
| `Polygon`, `ConvexPolygon` | Containment, projection, ray cast, bounds, centroid and motion; support for `ConvexPolygon` |

## Construction and validation

| Family | Conventions | Checks |
|---|---|---|
| [`Line2`, `Ray2`, `LineSegment2`](src/paths.rs) | Line and ray directions are normalized. Segments accept coincident endpoints and use fractions in `[0,1]`. | [Paths](src/paths.test.rs) |
| [`Triangle2`, `Quad2`](src/faces.rs) | Supply perimeter order. `Quad2` chooses an interior diagonal. | [Faces](src/faces.test.rs) |
| [`Aabb2`, `Rectangle`, `Obb2`](src/bounds.rs) | `Rectangle` aliases `Aabb2`. A rigidly transformed box has oriented axes. | [Bounds](src/bounds.test.rs) |
| [`Circle`, `Ellipse`, `Capsule2`](src/solids.rs) | Ellipses have positive axis-aligned radii. Capsules sweep a disk along a segment. | [Solids](src/solids.test.rs) |
| [`Polygon`, `ConvexPolygon`](src/polygons.rs) | Supply a simple 2D perimeter in either winding, without repeating the first vertex. Convex outlines allow collinear points along an edge. | [Polygons](src/polygons.test.rs) |

Polygon validation checks edge pairs. Orientation and in-circle predicates use `f64` filters
and arithmetic expansions for uncertain signs. Constructed positions still
round to `Scalar`. Rounding a constructed shape can erase a short edge or
change its topology.

## Geometry algorithms

Import these operations from `vonk_geometry` alongside `vonk_math::prelude::*`. The
[algorithms example](examples/algorithms.rs) builds a hull and enclosing
rectangle, partitions a box into nearest-site cells and casts a ray against
an extracted contour.

| Question | Operation and result |
|---|---|
| Where does a ray enter a box? | `Aabb2::ray_intersection` includes tangency and returns zero inside. A miss or out-of-range distance gives `None`. |
| Which cells does a line visit? | `bresenham` lazily rasterizes both integer endpoints with reversible ties. `dda2` visits half-open unit cells occupied for positive distance, stepping tied axes together. A ray that misses yields no cells. |
| Which points enclose a cloud? | `ConvexPolygon::try_from_points` starts the strict counterclockwise hull at lowest `(y, x)`. `minimum_area_rectangle` rounds extents outward in the stored frame. |
| How can I split a polygon? | `Polygon::triangulate` returns counterclockwise source indices, skipping straight runs. `clip_by` returns positive-area convex pieces. Concave inputs can produce several pieces sharing boundaries, even within one connected region. |
| Which sites are neighbors? | `delaunay2` returns counterclockwise source triples, or an empty list for collinear sites. `voronoi2` returns cells clipped to a positive-area `Aabb2`, in input order. The first exact duplicate owns the site. Other copies and zero-area cells yield `None`. |
| Which samples can I omit? | `simplify_polyline2` returns increasing indices into an open path. The finite nonnegative tolerance is a distance to the replacement segment. Repeated endpoints retain their distinct indices. |
| Where does a sampled field cross a threshold? | `marching_squares` returns individual directed segments. Supply finite unit-spaced samples with X fastest, then Y, and at least two samples per axis. Equality counts as inside. |

`GeometryError` distinguishes invalid input, insufficient dimension, size
overflow, an unrepresentable result and inconsistent topology. For example,
three collinear sites cannot form a filled hull. Two-dimensional hull sorting
costs O(n log n); validating h corners adds O(h²). Calipers then take O(h).
See each operation's rustdoc for the other
costs and tie rules. Contour saddle tests use `f64`: extremely close values
can tie. An exact interior point contact keeps regions separate.
