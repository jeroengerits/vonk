# vonk-geometry

Use `vonk_geometry::prelude::*` alongside `vonk_math::prelude::*` to bring common
query traits into scope. Import shapes directly, such as `vonk_geometry::Sphere`.
See the [query guide](src/lib.rs) for a task-to-trait reference.

For `Aabb2`, `Aabb3`, `Circle` and `Sphere`, `shape_cast_f64` takes a full
displacement array and preserves the first contact fraction before rounding
to `ShapeCast`'s `UnitInterval`. Use [vonk-collision](../vonk-collision/README.md)
for mixed convex pairs, two moving bodies or contact geometry.

Use shapes, mesh queries and geometric algorithms with points, vectors and
transformations from [vonk-math](../vonk-math/README.md). The [geometry example](examples/geometry.rs)
finds a nearest point on a sphere, transforms a normal and projects a point.
See the [import guide](../../README.md#imports) for a ray query using all three libraries.

Run the examples and tests from the workspace root:

```sh
cargo run --locked -p vonk-geometry --example geometry
cargo run --locked -p vonk-geometry --example algorithms
cargo test --locked -p vonk-geometry
cargo test --locked -p vonk-geometry --test traits --test bounds --test paths
cargo doc --locked -p vonk-geometry --no-deps
```

See [benchmarks](BENCHMARKS.md) for operation IDs and filters.

## Shape queries

Import shapes directly from `vonk_geometry`. Each `try_new` checks the input and returns
`None` for invalid geometry. Use `Point2` or `Point3` for positions and vectors
for directions. A `ray_intersection` returns the nearest forward distance in
world units, or `None` for a miss or an unrepresentable distance. Rays starting
in a filled region hit at zero. A ray parallel to a plane or triangle has no
unique transverse hit.

These parallel rays start two units to the left of the sphere's center.
The first reaches its surface after one unit. The second passes outside
the sphere even though it crosses the [bounding box](../vonk-spatial/README.md#ray-candidates).

```rust
use vonk_geometry::{Ray3, Sphere};
use vonk_math::{Point3, Vector3};

let sphere = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
let center_ray = Ray3::try_new(Point3::new(-2., 0., 0.), Vector3::X).unwrap();
let offset_ray = Ray3::try_new(Point3::new(-2., 0.9, 0.9), Vector3::X).unwrap();
assert_eq!(sphere.ray_intersection(center_ray), Some(1.));
assert_eq!(sphere.ray_intersection(offset_ray), None);
```

For a box, `intersects_ray` tests the closed forward interval in `f64`.
This includes grazing hits and distances too large for `ray_intersection`.
`try_expanded` rounds each face outward and rejects negative, nonfinite or
unrepresentable padding. For plane classification, `signed_distance_f64`
preserves small signs that can round to zero in `f32`. `signed_distance_range`
returns the minimum and maximum over a closed `Aabb3`.

## Geometry capabilities

Import [capability traits](src/traits.rs) from the crate root. Each trait is
open to implementations on your own types. Name the operand for pair queries
and constrain associated types when the dimension matters:

```rust
use vonk_geometry::{ClosestPoint, Distance};
use vonk_math::{Point3, Scalar};

fn nearest<S: ClosestPoint<Point = Point3> + Distance<Point3>>(
    shape: &S, p: Point3,
) -> (Point3, Scalar) {
    (shape.closest_point(p), shape.distance_to(&p))
}
```

| Capabilities | Supported queries |
|---|---|
| `Contains`, `ClosestPoint`, `Distance` | Closed regions include their boundaries. Paths and surfaces project onto the geometry. Meshes measure distance to faces; convex polyhedra include their interiors. Points and vectors support same-type distance. Frusta support point containment only. |
| `SignedDistance` | Boxes, balls and capsules are negative inside. Planes are negative behind their normal. |
| `Intersects`, `Intersection` | Intervals and axis-aligned boxes return their closed overlap. Planar lines and segments, ray/plane in either order and plane/plane return enums that preserve coincidence. Balls have a Boolean test. |
| `RayCast`, `ShapeCast` | `ray_cast` uses world units. `moving.shape_cast(&fixed, displacement)` returns the first fraction in `[0,1]` for two balls or two axis-aligned boxes of the same type. Initial contact returns zero. |
| `BoundingVolume`, `SupportMap` | Bounds round outward. Support queries take a `UnitVector2` or `UnitVector3` and break ties deterministically. Unrepresentable results return `None`. Height fields use grid extrema directly. |
| `Centroid`, `SurfaceArea`, `Volume` | Use uniform geometric weight. `SurfaceArea` includes open 3D surfaces. `Volume` requires an enclosed body. Filled planar shapes keep their `area()` methods. |
| `Transformable` | `try_transform(&pose)` applies an isometry and revalidates the result. Axis-aligned boxes produce oriented boxes. |
| `SampleSurface`, `SampleInterior` | Circles, spheres and axis-aligned boxes take independent `UnitInterval` coordinates. `Triangle3` supports surface samples. Closed endpoints may reach boundaries. Zero measure returns `None`. |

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
| Two `Aabb2` or two `Aabb3` values | `Contains`, `Intersects`, `Distance`, `Intersection`, `ShapeCast` | Same box type, including zero extents |
| Two `Circle` or two `Sphere` values | `Contains`, `Intersects`, `Distance`, `ShapeCast` | — |
| Two `Line2` values | `Intersects`, `Intersection` | `LineIntersection`: point or line |
| Two `LineSegment2` values | `Intersects`, `Intersection` | `SegmentIntersection`: point or segment |
| `Ray3` and `Plane`, either order | `Intersects`, `Intersection` | `RayPlaneIntersection`: point or ray |
| Two `Plane` values | `Intersects`, `Intersection` | `PlaneIntersection`: line or plane |

## Sampling

Supply independent uniform `UnitInterval` values (`U` below). The same input
always selects the same point. Both endpoints are valid, so an interior
sample can land on the boundary. An unrepresentable result or zero measure
for the requested distribution gives `None`.

| Shape | `SampleSurface` input | `SampleInterior` input | Mapping |
|---|---|---|---|
| `Circle` | `U` | `[U; 2]` | Turn fraction, then square root of the area fraction for radial scaling |
| `Sphere` | `[U; 2]` | `[U; 3]` | Axial position and azimuth, then cube root of the volume fraction for radial scaling |
| `Triangle3` | `[U; 2]` | — | Area fraction from the first vertex and position along the opposite edge |
| `Aabb2` | `U` | `[U; 2]` | Edges weighted by length; independent interior coordinates |
| `Aabb3` | `[U; 2]` | `[U; 3]` | Faces weighted by area; independent interior coordinates |

## Shape families

In the table below, **projection** includes `ClosestPoint` and `Distance` to a
point. **Bounds** means `BoundingVolume`, **support** means `SupportMap`, and
**motion** means `Transformable` with the matching isometry. The pair and
sampling tables above list additional operations.

| Types | Point queries and properties |
|---|---|
| `Interval` | Scalar containment, projection and centroid |
| `Point2/3` | Same-type distance, centroid, bounds, support and motion |
| `Vector2/3/4` | Same-type distance |
| `Line2/3`, `Ray2/3` | Projection and motion |
| `LineSegment2/3` | Projection, centroid, bounds, support and motion; ray cast in 2D |
| `Plane` | Projection, signed distance, ray cast and motion |
| `Triangle2/3`, `Quad2/3` | Projection, ray cast, bounds, centroid and motion; containment in 2D, surface area in 3D and support for triangles |
| `Aabb2/3`, `Obb2/3`, `Circle`, `Sphere`, `Capsule2/3` | Containment, projection, signed distance, ray cast, bounds, support, centroid and motion; surface area and volume in 3D |
| `Frustum` | Point containment; sphere and box culling are conservative |
| `Ellipse`, `Ellipsoid` | Containment, projection, ray cast, bounds, support and centroid; volume in 3D |
| `Cylinder`, `Cone`, `ConvexPolyhedron` | Containment, projection, ray cast, bounds, support, centroid, motion, surface area and volume |
| `Polygon`, `ConvexPolygon` | Containment, projection, ray cast, bounds, centroid and motion; support for `ConvexPolygon` |
| `TriangleMesh` | Surface projection, ray cast, bounds, surface area, area-weighted centroid and motion |
| `HeightField` | Bounds; use `height_at` for interpolation and `to_mesh` for surface queries |

## Construction and validation

| Family | Conventions | Checks |
|---|---|---|
| [`Line2`, `Line3`, `Ray2`, `Ray3`, `LineSegment2`, `LineSegment3`, `Plane`](src/paths.rs) | Line and ray directions are normalized. Segments accept coincident endpoints and use fractions in `[0,1]`. Plane distances are signed. | [Paths](src/paths.test.rs) |
| [`Triangle2`, `Triangle3`, `Quad2`, `Quad3`](src/faces.rs) | Supply perimeter order. `Quad2` chooses an interior diagonal. `Quad3` can be nonplanar and uses the first-to-third diagonal. Both sides of a surface accept ray hits. | [Faces](src/faces.test.rs) |
| [`Aabb2`, `Aabb3`, `Rectangle`, `Obb2`, `Obb3`, `Frustum`](src/bounds.rs) | `Rectangle` aliases `Aabb2`. A rigidly transformed box has oriented axes. Frustum extraction takes `projection * view` with depth `[0,1]`; sphere and box culling can retain objects near corners. | [Bounds](src/bounds.test.rs) |
| [`Circle`, `Sphere`, `Ellipse`, `Ellipsoid`, `Capsule2`, `Capsule3`, `Cylinder`, `Cone`](src/solids.rs) | Ellipses and ellipsoids have positive axis-aligned radii. Capsules sweep a ball along a segment. Cylinder and cone axes run from the base to the top or apex. | [Solids](src/solids.test.rs) |
| [`Polygon`, `ConvexPolygon`](src/polygons.rs) | Supply a simple 2D perimeter in either winding, without repeating the first vertex. Convex outlines allow collinear points along an edge. | [Polygons](src/polygons.test.rs) |
| [`TriangleMesh`, `ConvexPolyhedron`, `HeightField`](src/meshes.rs) | A mesh measures distance to a surface. A convex polyhedron requires a closed, consistently wound mesh and includes its interior. Terrain stores Y heights on a unit XZ grid, with X varying fastest. | [Meshes](src/meshes.test.rs) |

Polygon validation checks edge pairs. Convex polyhedron validation checks
every vertex against each face. Mesh ray and nearest-point queries scan the
faces. Orientation, plane-side and in-circle predicates use `f64` filters
and arithmetic expansions for uncertain signs. Constructed positions still
round to `Scalar`. Rounding a constructed shape can erase a short edge or
change its topology.

## Geometry algorithms

Import these operations from `vonk_geometry` alongside `vonk_math::prelude::*`. The
[algorithms example](examples/algorithms.rs) builds a hull and enclosing
rectangle, partitions a box into nearest-site cells and casts a ray against
an extracted surface.

| Question | Operation and result |
|---|---|
| Where does a ray enter a box or hit a face? | `Aabb2/3::ray_intersection` includes tangency and returns zero inside. `Triangle3::ray_hit` accepts either winding and returns distance and weights in vertex order. A miss or out-of-range distance gives `None`. |
| Which cells does a line visit? | `bresenham` lazily rasterizes both integer endpoints with reversible ties. `dda2` and `dda3` visit half-open unit cells occupied for positive distance, stepping tied axes together. A ray that misses yields no cells. |
| Which points enclose a cloud? | `ConvexPolygon::try_from_points` starts the strict counterclockwise hull at lowest `(y, x)`. `minimum_area_rectangle` rounds extents outward in the stored frame. `ConvexPolyhedron::try_from_points` builds an outward-facing closed mesh. |
| How can I split a polygon? | `Polygon::triangulate` returns counterclockwise source indices, skipping straight runs. `clip_by` returns positive-area convex pieces. Concave inputs can produce several pieces sharing boundaries, even within one connected region. |
| Which sites are neighbors? | `delaunay2` returns counterclockwise source triples, or an empty list for collinear sites. `voronoi2` returns cells clipped to a positive-area `Aabb2`, in input order. The first exact duplicate owns the site. Other copies and zero-area cells yield `None`. |
| Which samples can I omit? | `simplify_polyline2` and `simplify_polyline3` return increasing indices into an open path. The finite nonnegative tolerance is a distance to the replacement segment. Repeated endpoints retain their distinct indices. |
| Where does a sampled field cross a threshold? | `marching_squares` returns individual directed segments. `marching_cubes` returns a mesh facing decreasing values, or `None` for an empty surface. Supply finite unit-spaced samples with X fastest, then Y, then Z, and at least two samples per axis. Equality counts as inside. |

`GeometryError` distinguishes invalid input, insufficient dimension, size
overflow, an unrepresentable result and inconsistent topology. For example,
three collinear sites cannot form a filled hull. Two-dimensional hull sorting
costs O(n log n); validating h corners adds O(h²). Calipers then take O(h).
QuickHull uses O(n) storage, with up to O(n³) reassignment work and O(h² + nh)
validation and enclosure checks. See each operation's rustdoc for the other
costs and tie rules. Contour saddle tests use `f64`: extremely close values
can tie. An exact interior point contact keeps regions separate.
