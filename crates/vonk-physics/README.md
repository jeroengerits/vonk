# vonk-physics

Advance circles and axis-aligned boxes with gravity, forces, impulses and
contact response. Positions use world units and step durations use seconds.

## Character movement

Use `Character3` for an upright player with feet at the bottom center.
The default body is 0.6 units wide and 1.8 high. It climbs steps up to
0.35 units and walks slopes up to 45 degrees.

```rust
use vonk_math::{Point3, Vector3};
use vonk_physics::{Body3, Character3, CharacterConfig, CharacterInput, Collider3};
let floor = Body3::new(Point3::new(0., -0.5, 0.),
    Collider3::Box(Vector3::new(10., 0.5, 10.)), 0.);
let mut player = Character3::default();
let command = CharacterInput { velocity: Vector3::X * 3., jump: true };
player.step(&[floor], CharacterConfig::default(), command, 1. / 60.)?;
assert!(player.feet.y > 0. && !player.grounded);
# Ok::<(), vonk_collision::CollisionError>(())
```

Send a jump press once. The host supplies XZ velocity in world units per
second, including air control. Motion sweeps the box horizontally and then
vertically. A step needs clear upward and forward paths and a walkable
landing. The controller checks support before a jump and after movement.

Pass only box colliders. Each tick treats their poses as stationary and
leaves them unchanged. Spawn outside solids. An invalid step preserves the
previous state. Keep fixed ticks small relative to stair spacing: a tick
can climb one riser and resolve up to six horizontal contacts. Replay with
the same ordered body poses, settings, tick length and commands. Copy
`Character3` for a checkpoint. See the [GPU course](../../docs/3d.md#character-controller).

## Rotating bodies

```rust
use vonk_math::{Point3, Vector3};
use vonk_physics::{Body3, Collider3, step3};

let mut bodies = [Body3::new(Point3::ORIGIN, Collider3::Box(Vector3::ONE), 2.)];
bodies[0].impulse_at(Vector3::Y, Point3::new(1., 0., 0.)).unwrap();
step3(&mut bodies, -Vector3::Y * 9.81, 1. / 120.).unwrap();
assert!(bodies[0].angular_velocity.z > 0.);
```

Box dimensions are local half-extents. Use zero mass and zero velocities for
fixed obstacles. Apply world-space forces and torque each tick. A successful
step consumes them; a failed step preserves the entire slice. Inertia assumes
uniform density. The solver integrates angular momentum in world space and
uses the updated orientation to recover angular velocity.

`step3` tests every moving or dynamic pair against other bodies in slice
order. It uses collision manifolds for like shapes and a local closest-point
test for sphere-box contacts. It corrects overlap separately from velocity,
then limits tangential impulses by friction. Restitution uses the higher
coefficient and applies at closing speeds of at least 0.25 units/s.
Use small fixed steps: discrete sampling can miss thin obstacles and deep
stacks can drift. See the [rendered example](../../docs/3d.md#rigid-bodies).

## Joints

Pass a stable body slice and local anchor offsets to `step3_with_joints`.
The first index defines the reference frame for the second. For example,
this pendulum hangs two units below a fixed pivot and swings about Z:

```rust
use vonk_math::{Point3, Rotation3, Vector3};
use vonk_physics::{Body3, Collider3, Joint3, JointKind, step3_with_joints};
let mut bodies = [
    Body3::new(Point3::ORIGIN, Collider3::Sphere(0.1), 0.),
    Body3::new(Point3::new(0., -2., 0.), Collider3::Sphere(0.3), 1.),
];
let hinge = Joint3 {
    bodies: [0, 1],
    anchors: [Vector3::ZERO, Vector3::Y * 2.],
    kind: JointKind::Hinge {
        axis: Vector3::Z,
        relative: Rotation3::IDENTITY,
        limits: Some([-0.65, 0.65]),
    },
};
bodies[1].velocity = Vector3::X;
step3_with_joints(&mut bodies, -Vector3::Y * 9.81, 1. / 120., &[hinge]).unwrap();
```

For `Fixed` and `Hinge`, use `a.orientation.inverse() * b.orientation`
as `relative` to make the initial pose the reference. Hinge limits use
signed radians; keep motion per tick small enough to avoid wrapping past
±π. `Distance` sets the anchor separation; zero allows free rotation at
a shared pivot. `Spring` applies axial stiffness and viscous damping.
Directly linked pairs skip collision checks. External contacts still apply.

Reindex joints when removing or reordering bodies. Invalid inputs reject
the whole step. Projection and sequential impulses are approximate: long
chains, extreme mass ratios and incompatible joints can drift. The solver
does not report convergence. See the [rendered mechanism](../../docs/3d.md#joints).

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

## Integration and checks

For `vonk_core::physics`, enable `physics` on `vonk-core`.

```sh
cargo test --locked -p vonk-physics
```
