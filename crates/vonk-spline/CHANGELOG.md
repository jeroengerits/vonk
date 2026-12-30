# vonk-spline changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks share asymmetric Bézier and Catmull–Rom roads.
  Tests check derivatives, chord lengths and both lane offsets at 37%
  of the estimated distance.

- Guidance on reusing length tables for distance-based movement.

- Evaluate planar cubic Bézier and uniform Catmull–Rom positions and tangents.
- Build bounded arc length tables to sample centerlines and signed lane offsets by distance.
