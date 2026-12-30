# vonk-terrain

`HeightMap` stores finite `f32` heights in row-major order. Supply exactly
`width * height` samples with at least two along each axis. Coordinates start
at `(0, 0)` and increase by one per column (x) and row (y).

```rust
use vonk_terrain::{HeightMap, TerrainError};

fn main() -> Result<(), TerrainError> {
    let mut terrain = HeightMap::new(3, 2, vec![0., 2., 4., 1., 3., 5.])?;
    assert_eq!(terrain.elevation(1.5, 1.), Some(4.));
    assert_eq!(terrain.slope(0.5, 0.5), Some((2., 1.)));

    terrain.deform(1., 0., 1., 8.)?;
    assert_eq!(terrain.samples()[1], 10.);
    terrain.erode(1., 0.5)?;
    assert_eq!(terrain.samples()[1], 7.5);
    Ok(())
}
```

Elevation uses bilinear interpolation. Slope gives the x and y derivatives
in height units per grid unit. Grid lines use the next cell along each axis
where available. Both queries return `None` outside the closed grid or for
nonfinite coordinates.

Brushes accept a finite center, positive finite radius in grid units and
finite signed height change. The change decreases linearly with distance
and vanishes at the radius. The grid clips brushes at its edges.

Erosion uses a finite nonnegative height threshold and a rate from zero to
one inclusive. Each horizontal and vertical pair transfers one quarter of
the rate times the excess height difference downhill. All transfers use
the same starting surface. No height crosses the border, and total height
is conserved up to floating-point rounding. Invalid edits, including brush
overflow, leave the entire grid unchanged.

Use `elevation` to place an object and `slope` to evaluate the grade. After
deforming a hill, resample both before accepting a building site.

## Integration and checks

For `vonk_core::terrain`, enable `terrain` on `vonk-core`.

```sh
cargo test --locked -p vonk-terrain
```
