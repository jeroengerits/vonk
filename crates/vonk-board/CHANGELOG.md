# vonk-board changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks share rectangular boards. Tests check a blocked
  footprint tip, ordered neighbors and the two adjacent pairs in a run
  of three cleared rows alongside a separate removal.

- Guidance on validating footprints before compacting rows. Added a [benchmark
  target](benches/vonk-board/main.rs).

- [Board guide](README.md) showing footprint checks and line removal.

## Development history

- 2026-12-25 (`0ae1ed9`): Added footprint placement checks, four-way neighbors and row removal that preserves the order of surviving rows.
