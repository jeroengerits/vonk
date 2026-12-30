# vonk-spatial changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check exact candidate IDs, ordered neighbors, pair changes after
  moves and removals, and byte lookups in sparse grids and voxels. The
  BSP benchmark now crosses a split plane. The planar dynamic tree pair
  case separates edge contact from overlap caused only by padding.

- R-tree tests check coincident IDs through the query and mutation traits,
  including a touching query and relocation to disjoint bounds. Grid iteration
  benchmarks consume stored values and sparse entries.

- Index update benchmarks move entries to disjoint bounds, including a move
  beyond the dynamic tree's padding.

- Guidance on filtering candidate bounds with shape tests. Added a [benchmark
  target](benches/vonk-spatial/main.rs).

### Changed

- BSP construction benchmarks reuse prepared entries and nodes.

## Development history

- 2026-12-26 (`9734bad`): Restored 3D spatial queries and indexes, including sparse voxel octrees.
- 2026-12-25 (`8ace421`): Specialized grids, trees and spatial hashes for planar queries.
- 2026-12-25 (`1d039eb`): Added spatial grids and indexes for finding nearby candidates.
