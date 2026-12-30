# vonk-tilemap changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks share a two-layer map with distinct neighbor
  frames. They cover replacement at a row edge, animation timing and
  traversal of every occupied cell.

- Guidance on refreshing frames after neighbor edits.

- [Tilemap guide](README.md) for layered maps, animation and neighbor masks.

## Development history

- 2026-12-26 (`a08dbac`): Added sparse tile layers, atlas frame selection, tick-based animation and autotiling based on four neighboring cells.
