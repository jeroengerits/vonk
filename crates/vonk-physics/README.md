# vonk-physics

Advance circles and axis-aligned boxes with gravity, forces, impulses and
contact response. Positions use world units and step durations use seconds.

## Drop a body

```rust
use vonk_math::{Point2, Vector2};
use vonk_physics::{Body, Collider, step};

let mut bodies = [Body::new(Point2::ORIGIN, Collider::Circle(1.0), 2.0)];
step(&mut bodies, Vector2::new(0.0, 8.0), 0.5).unwrap();
assert_eq!(bodies[0].position, Point2::new(0.0, 2.0));
```

Call `step` once per fixed update. A successful step clears accumulated force,
so apply sustained forces again each tick. For a stationary obstacle, use zero
mass and zero velocity.

The solver checks contacts discretely. A fast body can cross a thin wall
between updates. Use smaller steps or a [linear cast](../vonk-collision/README.md)
to check the path. See the [platform example](../vonk-core/examples/platform.rs).
