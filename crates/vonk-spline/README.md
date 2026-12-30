# vonk-spline

Sample a planar road centerline and preview a lane at a signed lateral offset.
Use `vonk_math::Point2` controls in one consistent unit, such as metres.

```rust
use vonk_math::Point2;
use vonk_spline::Segment2;

let road = Segment2::CatmullRom([
    Point2::new(-10., 0.),
    Point2::new(0., 0.),
    Point2::new(10., 0.),
    Point2::new(20., 0.),
]);
let arc = road.arc_length_table(32).expect("finite controls and valid count");
assert_eq!(arc.sample(arc.length() / 2., 1.5), Some(Point2::new(5., 1.5)));
```

`CubicBezier` travels from the first to the fourth control, with two handles
between them. Uniform `CatmullRom` travels from the second to the third;
the outer points determine the endpoint tangents. `position` and `tangent`
take a parameter from 0 to 1 inclusive. The tangent is the derivative in
coordinate units per unit parameter. Its magnitude can vary along the curve.

Build an arc length table once per curve edit and reuse it for distance-based
movement. Equal increments of the curve parameter can cover different
distances.

## Distance and offsets

`arc_length_table` sums straight chords over 1 to 4096 equal parameter
intervals. Each table owns a copy of the segment. Queries leave both unchanged.
Rebuild after editing controls. More subdivisions can resolve tight turns or
changes in speed. Coarse chords can underestimate length or miss a loop
entirely. There is no fixed error guarantee.

`sample(distance, offset)` searches cumulative distances, interpolates the
parameter within a chord and evaluates the cubic there. Distance starts at
zero and includes the estimated length. Zero selects the start even for
coincident controls. Positive offsets follow the unit normal `(-dy, dx)`
after normalization, so travel along +X offsets toward +Y. Use zero offset
for the centerline. A zero derivative permits only the centerline sample.

Queries return `None` for nonfinite inputs, out-of-range parameters, distances
or subdivision counts, and points or vectors that overflow `f32`. Calculations
and distance storage use `f64`.

## Integration and checks

For `vonk_core::spline`, enable `spline` on `vonk-core`.

```sh
cargo test --locked -p vonk-spline
```
