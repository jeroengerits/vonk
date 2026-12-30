# vonk-camera

Use `OrbitCamera` to navigate a map in a right-handed world with +Y up.
The eye starts on the +Z side of the target and looks down camera −Z.
Bind input in the caller and apply changes in event order. Each pan moves
both points in world units. Orbit adds radians, limiting pitch to ±89°.
Zoom adds world units to distance and clamps after each change. Negative
deltas zoom in. Orthographic height follows distance; perspective keeps
the specified vertical field of view.

```rust
use vonk_camera::{OrbitCamera, Projection};
use vonk_math::{Point3, Radians, Vector3};

let mut camera = OrbitCamera::new(Point3::ORIGIN, 10., 2., 40.).ok_or("bounds")?;
camera.pan(Vector3::new(3., 0., 2.)).ok_or("pan")?;
camera.orbit(Radians::ZERO, Radians::from_degrees(45.)).ok_or("orbit")?;
camera.zoom(-2.).ok_or("zoom")?;
let projection = camera.projection(Projection::Orthographic, 16./9., 0., 32.)
    .ok_or("projection")?;
let clip = projection * camera.view().ok_or("view")? * camera.target().to_vector().extend(1.);
assert!(clip.x.abs() < 1e-5 && clip.y.abs() < 1e-5);
# Ok::<(), &'static str>(())
```

Matrices act on column vectors: `projection * view * model` applies the
model first. Clip depth runs from zero to W. Use width divided by height
for aspect and increasing nonnegative clipping distances. Perspective
requires a positive near distance and a field of view strictly between
zero and π radians.

All inputs must be finite. Choose `0 < min ≤ distance ≤ max`. Invalid
requests return `None` and leave camera state unchanged. Matrix queries
can also return `None` when the result exceeds the available precision.

For a top-down editor, use `Projection::Orthographic` to keep equal lengths at
different depths the same size. Choose perspective when depth should change
apparent size.

## Integration and checks

For `vonk_core::camera`, enable `camera` on `vonk-core`.

```sh
cargo test --locked -p vonk-camera
```
