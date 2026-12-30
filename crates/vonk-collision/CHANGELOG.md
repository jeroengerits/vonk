# vonk-collision changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Collision tests and benchmarks cover competing impacts, pair-ID ties,
  moving targets and Z-axis sphere contacts. Tests check outward rounding
  of swept bounds and distinguish failed candidates from confirmed misses.
- Spatial penetration and manifold benchmarks use overlapping spheres so
  the queries produce contact data.
- Axis-aligned tests compare closest points, cast fractions and ray hits
  with independently calculated distances.

- Guidance on interpreting shape cast fractions. Added a [benchmark
  target](benches/vonk-collision/main.rs).

### Changed

- Hit selection benchmarks prepare candidate arrays before timing.

## Development history

- 2026-12-26 (`9734bad`): Restored 3D convex queries and linear casts while retaining the planar interface.
- 2026-12-26 (`55ade6a`): Added direct ball-to-ball intersection and penetration calculations.
- 2026-12-25 (`8ace421`): Simplified collision results and bounds for the 2D engine.
- 2026-12-25 (`8589157`): Added collision queries and contact handling.
