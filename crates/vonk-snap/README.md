# vonk-snap

Snap planar edits to a square grid, a heading, vertices or a sampled spline.
All operations leave inputs unchanged and allocate no storage on the heap.

```rust
use vonk_math::{Point2, Radians, Vector2};
use vonk_snap::{nearest_segment, nearest_vertex, snap_angle, snap_direction, snap_grid};

let cursor = Point2::new(3., -1.);
assert_eq!(snap_grid(cursor, 2.), Some(Point2::new(4., -2.)));
let step = Radians::from_degrees(90.);
assert_eq!(snap_angle(Radians::from_degrees(350.), step), Some(Radians::ZERO));
assert_eq!(snap_direction(Vector2::new(4., -1.), step), Some(Vector2::X));

let samples = [Point2::new(0., 0.), Point2::new(4., 0.)];
assert_eq!(nearest_vertex(cursor, &samples, 1.), None);
let hit = nearest_segment(cursor, &samples, 1.).expect("within radius");
assert_eq!((hit.segment, hit.t, hit.point), (0, 0.75, Point2::new(3., 0.)));
```

Coordinates, grid spacing and inclusive Euclidean radii share world units.
Grid midpoints round away from the origin on each axis. Headings start at
positive X and wrap after one turn. Angular midpoints advance counterclockwise
to the next multiple of the radian increment or back to zero. Direction
snapping returns a unit vector.

Searches keep the lowest input index on equal distances. Each adjacent pair
defines one segment. Repeat the first sample at the end to close a path.
`t` measures the fraction along the winning chord; repeated samples give `t = 0`.

`None` indicates no match, any nonfinite input (including any sample), negative
radius, nonpositive spacing or increment, a zero direction, or grid overflow.

Try `nearest_vertex` before `nearest_segment` when endpoints should win.
Reverse that order for a tool that should slide along the closest edge.

## Integration and checks

For `vonk_core::snap`, enable `snap` on `vonk-core`.

```sh
cargo test --locked -p vonk-snap
```
