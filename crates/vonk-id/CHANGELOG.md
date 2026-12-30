# vonk-id changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Guidance on resolving delayed commands against live handles. Added a [benchmark
  target](benches/vonk-id/main.rs).

### Changed

- Pool benchmarks pass prepared snapshots directly to restoration.
- Pool tests and benchmarks share an occupied slot, three reusable slots
  and a retired slot. Restore replaces a live destination. ID cases exercise
  a saved cursor above the 32-bit range.

## Development history

- 2026-12-25 (`529332d`): Added typed persistent IDs and reusable handles. Generations distinguish a recycled slot from its previous occupant, and snapshots preserve pool state.
