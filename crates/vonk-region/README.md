# vonk-region

Validate a convex district, classify points and split it into adjacent districts.
Each `Region` owns a single simple ring without holes. Supply at least three
distinct finite `vonk_math::Point2` vertices in either winding. The closing edge
is implicit. `Region::new` preserves vertex order and straight edge subdivisions.
It returns `None` for invalid, concave, self-intersecting or zero-area rings.

## Example

```rust
use vonk_math::Point2;
use vonk_region::{Containment, Region};

let p = Point2::new;
let district = Region::new(&[p(0., 0.), p(6., 0.), p(6., 4.), p(0., 4.)])
    .expect("valid rectangle");
let (west, east) = district.split(p(2., 0.), p(2., 1.)).expect("interior cut");
assert_eq!(west.area(), 8.);
assert_eq!(east.area(), 16.);
assert_eq!(west.classify(p(2., 2.)), Containment::Boundary);
assert!(east.contains(p(2., 2.)));
assert!(west.is_adjacent(&east));
assert_eq!(west.shared_boundary_length(&east), 4.);
```

Queries and splits leave the source unchanged. `contains` includes the boundary;
non-finite query points are outside. `split` treats its two points as an infinite
directed line and returns the left side first in Cartesian coordinates. Both
boundaries follow the original traversal, inserting crossings along the way.
Coincident or non-finite line points, misses, edge tangencies and single-vertex
contacts yield `None`. Adjacency requires disjoint interiors and a shared segment
of positive length. Partial segments count, including across subdivisions.

Use `classify` when a point on a border needs a separate policy. For
neighboring districts, check `is_adjacent` before using
`shared_boundary_length` to price a common fence.

## Precision

Coordinates use `f32` in one common unit. Lengths use that unit and areas use
its square. Calculations widen to `f64` before subtraction and compare signed
cross products to zero without a snapping tolerance. Very different coordinate
scales or near-collinear inputs can lose precision. Each new crossing rounds
once to `f32` for both outputs. This can slightly change total area; if rounding
invalidates either ring, the split returns `None`. Reuse common vertices for
neighboring regions to avoid gaps from independent rounding.

## Integration and checks

For `vonk_core::region`, enable `region` on `vonk-core`.

```sh
cargo test --locked -p vonk-region
```
