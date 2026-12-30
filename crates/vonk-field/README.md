# vonk-field

Store influence or velocity samples on a rectangular grid. Use `ScalarField`
for `f32` values and `VectorField` for `vonk_math::Vector2` values.

```rust
use vonk_field::{ScalarField, heatmap};
use vonk_math::Point2;

let mut field = ScalarField::new(3, 3, 0.0).unwrap();
assert!(field.set(1, 1, 8.0));
assert!(field.diffuse(0.125));
let influence = field.sample(Point2::new(1.5, 1.0)).unwrap();
assert_eq!(heatmap(influence, 0.0, 5.0), Some(0.5));
```

Coordinates start at `(0, 0)`. Each unit moves one column or row. Integer
coordinates mark sample centers. `values()` lists each row in increasing x
order, starting at y = 0. Bilinear sampling accepts points through the last
center on each axis. Out-of-bounds reads return `None`; out-of-bounds writes
return `false` and leave the field unchanged.

Construction returns `None` for zero dimensions, overflow or failed reservation.
Storage preserves all values. Sampling rejects nonfinite coordinates and
nonfinite samples with positive weight. `heatmap` requires finite inputs and
strictly increasing limits in the same units as the value. It clamps the
result to the unit interval.

Each `diffuse` step sends a fraction from 0 through 0.25 to each of the four
cardinal neighbors using the previous grid. A corner keeps the shares for its
two missing neighbors. This closed boundary conserves total influence up to
floating-point rounding. Invalid rates, nonfinite samples or a failed buffer
reservation return `false` and leave every cell unchanged.

Use `get` for one cell and `sample` for a position between cells. Run diffusion
once per simulation step so rendering the same frame twice leaves the field
unchanged.

## Integration and checks

For `vonk_core::field`, enable `field` on `vonk-core`.

```sh
cargo test --locked -p vonk-field
```
