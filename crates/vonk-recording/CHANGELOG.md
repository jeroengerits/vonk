# vonk-recording changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Fixed

- Snapshot import benchmarks now attach a checkpoint to a matching confirmed
  prefix. Replay benchmarks and reconstruction tests share the same damage
  driver, event payload and checkpoint. Append and snapshot benchmarks retain
  the destination until timing ends.

### Added

- In-memory tests check the database path, initial prefix, saved revision and first replay tick. Save benchmarks prepare output buffers and database paths before timing.
- Tests distinguish batch framing costs from encoded lengths and check
  revision paging, standalone decoding and snapshot linkage.

- Guidance on choosing a store and versioning game data. Added a [benchmark
  target](benches/vonk-recording/main.rs).

- Extracted confirmed input streams, snapshots, replay and storage from `vonk-event`. Applications can now depend directly on `vonk-recording` for in-memory storage or enable `sqlite` for persistent streams.

## Development history

- 2026-12-25 (`529332d`): Introduced the original recording implementation in `vonk-event` alongside deterministic simulation.
