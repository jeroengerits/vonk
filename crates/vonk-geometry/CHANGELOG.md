# vonk-geometry changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests distinguish tangent and separated bounds, segment crossings,
  clipped areas, mesh and solid distances, ordered grid visits, and
  interpolation on a sloping height field. Benchmark inputs now include
  translated shapes, unequal radii, and a removable polyline point.
  Traversal cases consume each emitted cell.

- Box, circle and sphere cast benchmarks start separated and reach contact
  halfway along the displacement. Triangle and quad rays cross the face interior.
- Tests check normalized line directions, segment fractions, shape dimensions,
  touching boundaries and polygon projections.

- Guidance on testing ray hits at extreme distances. Added a [benchmark
  target](benches/vonk-geometry/main.rs).

### Changed

- Query and constructor benchmarks prepare point inputs before timing.

## Development history

- 2026-12-26 (`9734bad`): Restored solid shapes and 3D queries, including planes, frusta and height fields.
- 2026-12-26 (`55ade6a`): Improved distance calculations for points close to a ball’s surface.
- 2026-12-25 (`8ace421`): Reduced the shape and query APIs to the planar engine.
- 2026-12-25 (`043b738`): Added shapes, meshes and geometric queries.
