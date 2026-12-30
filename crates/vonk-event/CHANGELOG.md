# vonk-event changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Guidance on using independent readers for the same event. Added a [benchmark
  target](benches/vonk-event/main.rs).

### Changed

- Recovery benchmarks start with an evicted event. Tests distinguish
  skipping three events at the current tail from skipping one at the
  oldest retained event. The discard case counts a full registered topic,
  and reader and inspector callbacks consume their results.

- Relative scheduling benchmarks initialize the clock before insertion.
  Scheduler tests and timings share tied deadlines, a later command and
  a cancellation. Drain, handle and rejection cases consume each item.
  Publisher capacity is sampled with two staged events.

- Merge timing starts after the producer list and borrowed batches are ready. Discard takes an owned error directly.
- **Breaking:** Use `vonk_event::trace` for trace comparisons. Import streams, snapshots, stores and replay from `vonk_recording` and enable SQLite there. Remove the `recording` and `sqlite` features from the event dependency.

## Development history

- 2026-12-25 (`0ae1ed9`): Updated portable stream reading to bound individual sections and verify checksums as data is read.
- 2026-12-25 (`529332d`): Added typed event delivery, independent readers, deterministic replay, snapshots and memory or SQLite storage.
