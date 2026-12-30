# vonk-collision

Pass both shapes in the same world frame. Choose a query by dimension:

- **2D:** `Query::default()` accepts planar shapes. Use `&dyn Shape<2>`
  to mix shape types in one collection.
- **2D or 3D:** `SpatialQuery::default()` accepts pairs of the same
  dimension. For [3D contacts](../../docs/3d.md), use `&dyn Shape<3>`.
  The `angular` threshold controls rejection of nearly parallel edge axes.
  See [3D casts](src/toi.test.rs).

Run `cargo run --locked -p vonk-collision --example contacts` to see a box contact
patch and a swept [broad phase](../vonk-spatial/README.md). The [example](examples/contacts.rs)
uses `vonk_spatial` for candidates. The library depends only on `vonk_geometry` and `vonk_math`.

Use `Query::shape_cast_vector` with a `Vector2` for the full
displacement over the step. Use `shape_cast` for `[f64; 2]` displacements.
Both distinguish a miss (`Ok(None)`) from an unresolved query (`Err`).

`Penetration::translation()` moves B to contact with A in `f64`.
`try_translation_vector()` converts that displacement to scene precision.
Use `RayHit::try_point()` and `ClosestPoints::try_points()` for scene points.
These helpers round to `f32` and return `CollisionError::Unrepresentable`
for nonfinite or out-of-range components. Keep the original arrays when
small differences matter.

| Shapes | Static queries | Linear casts |
|---|---|---|
| Two AABBs | Closed overlap, SAT for contacts | Analytic slabs |
| Two circles | Center distance and radii | Analytic quadratic |
| Pairs of AABBs, oriented boxes or convex polygons | SAT and edge clipping | Conservative advancement |
| Other combinations, including capsules and ellipses | GJK and EPA, one witness pair | Conservative advancement |

`distance` uses GJK over Minkowski support points and returns `ClosestPoints`.
`intersects` includes touching. `intersection` returns an `IntersectionResult`
with optional `Penetration`. Move B by `normal * depth` to reach contact.
Coincident centers and symmetric features can have several valid normals;
the chosen direction is deterministic for fixed inputs.
`manifold` returns a `ContactManifold` with up to two `ContactPoint` pairs.
Feature indices describe the derived topology of each
operand. Smooth contacts use `[0, 0]`. These indices are local to the query.

`ray_cast` wraps geometry ray queries in `RayHit` and inherits their `f32`
distance precision. `shape_cast` returns `ShapeHit` against a stationary target.
`time_of_impact` takes two full displacements and returns `TimeOfImpact` in
`[0, 1]`, including initial overlap at zero. Orientations stay fixed.
For two axis-aligned boxes, the contact normal is computed from relative
motion. A large shared translation can round away small differences in
world-space witness coordinates while the normal remains well defined.
Use `swept_bounds2` before broad-phase filtering.
Pass each ordered `CollisionPair` and its cast result to `first_impact` so a
failed candidate propagates. `earliest_hit` accepts already resolved hits.
Both select the lowest ID pair within `time_tolerance` of the minimum.
For example, with a tolerance of `0.125` and hits at `0.25`, `0.375` and
`0.5`, only the first two qualify. Changing their input order leaves the
eligible pairs unchanged.

Match `CollisionError` variants in code and use their display messages for
diagnostics. `InvalidInput` indicates invalid settings or inputs,
`Unrepresentable` indicates a range failure, `Stalled` means the solver could
not make reliable progress, and `IterationLimit` means it exhausted its budget.
An error leaves the collision unresolved.

Iterative casts tighten the distance test near impact and refine each time
bracket before selection. If the bracket cannot be resolved within the step
budget the query returns an error.

```rust
use vonk_collision::Query;
use vonk_geometry::Circle;
use vonk_math::{Point2, Vector2};

let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
let q = Query::default();
let (left, right) = q.distance(&a, &b)?.try_points()?;
assert_eq!(right - left, Vector2::new(2., 0.));
let hit = q.shape_cast_vector(&a, Vector2::new(4., 0.), &b)?;
assert_eq!(hit.map(|h| h.fraction), Some(0.5));
# Ok::<(), vonk_collision::CollisionError>(())
```

## Numerical limits

Coordinates originate in `f32` geometry. Computation and result arrays use
`f64`; widening cannot recover precision lost when building a shape. General
support queries use the geometry library's unit directions and witnesses.
The default distance tolerance is `1e-10` world units plus `2e-7` times the
larger bounding-box diagonal. Gaps within it may count as contact. Analytic
casts and SAT test closed boundaries directly. The time tolerance is `1e-12` of a step,
and iterative algorithms default to 128 steps each.

`Ok(None)` indicates a miss. `InvalidInput` covers invalid settings or motion;
`Unrepresentable` indicates missing bounds or support. `Stalled` and
`IterationLimit` mean the query could not resolve the result. Handle these
before advancing a simulation. Concave polygons, rotating casts, collision
response, event delivery and persistent contacts are outside this library.

## Integration and checks

For `vonk_core::collision`, enable `collision` on `vonk-core`.

```sh
cargo test --locked -p vonk-collision
```
