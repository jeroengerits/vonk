# vonk-math changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check signed rotations, coordinate conversions, shear inversion,
  linear solves and the eigenvalues of a symmetric three-row matrix.
  Rotation and basis benchmarks now exercise nonidentity conversions.

- Shared triangular matrices distinguish rows from columns and expose
  transposed cofactors in two, three and four dimensions.

- Scalar tests distinguish cubic and quintic easing at one quarter, check
  negative wrapping and pin inclusive comparison thresholds. Arithmetic
  benchmarks use unequal operands and partially overlapping intervals.

- Tests distinguish incident and outgoing rays, quarter-arc interpolation,
  weighted positions and directions, and composition on either side of a
  translated nonuniform scale. Benchmarks now use finite component divisors,
  valid affine normal matrices and an off-axis point with nonzero depth.

- Tests check all three rows of pivoted LU, square QR and singular-value
  factors against a shared benchmark input. Float storage tests distinguish
  axis order, signed diagonal entries and invalid extents.

- Benchmark fixtures exercise distinct interpolation endpoints, angular
  wraparound and vector clamping across multiple axes.
- Tests check vector projections and dependent bases in each dimension,
  coordinate conversions, angle wrapping and matrix construction.

- Extended [benchmark coverage](BENCHMARKS.md) to coordinate conversions,
  spatial transforms, quaternion rotations and structured matrices.

- Guidance on composing nonuniform transforms without losing shear.

### Changed

- Vector clamp benchmarks prepare upper bounds before timing.

## Development history

- 2026-12-26 (`9734bad`): Restored 3D transforms, projections, quaternion rotations and 4×4 matrices.
- 2026-12-26 (`2514042`, `e03fc42`): Prepared the standalone 0.1.0 release and expanded numerical regression checks.
- 2026-12-25 (`8ace421`): Narrowed the engine’s math API to planar operations.
- 2026-12-25 (`79f9ff8`): Introduced vectors, matrices, rotations and transforms.
