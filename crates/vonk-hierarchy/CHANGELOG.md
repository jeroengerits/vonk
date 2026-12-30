# vonk-hierarchy changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks share a rotated, sheared hierarchy. Tests check
  child order, local transforms across branch changes, cycle rejection
  and stale parent handles after slot reuse.

- Guidance on resolving transforms after a parent change.

- [Parenting guide](README.md) covering cycles and inherited transforms.

## Development history

- 2026-12-26 (`a08dbac`): Added parent and child queries, cycle checks during reparenting and world transforms inherited through the entity hierarchy.
