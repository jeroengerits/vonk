# vonk-physics changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks exercise a two-axis impulse and a collision between
  unequal masses. Tests check both bodies after rejection, retry and a
  second step without reapplying the force.

- `Character3` sweeps against oriented boxes, slides along walls, checks
  ground and stair clearance, follows walkable slopes and jumps on command.

- `step3_with_joints` connects local anchors with fixed, distance,
  limited or free hinge, and damped spring constraints. Linked pairs skip
  mutual contact while exchanging impulses with other bodies.

- `Body3`, `Collider3` and `step3` simulate oriented boxes and spheres with
  angular inertia, off-center impulses, torque, friction and restitution.

- Guidance on retrying a rejected step with pending forces.

- [Physics guide](README.md) covering gravity, fixed updates and fast bodies.

## Development history

- 2026-12-26 (`9f3632e`): Updated contact correction to skip bodies with zero inverse mass when distributing displacement.
- 2026-12-26 (`a08dbac`): Added fixed-step gravity, forces, impulses and contact response for circles and axis-aligned boxes.
