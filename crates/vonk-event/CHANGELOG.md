# vonk-event changelog

## Unreleased

### Changed

- **Breaking:** Use `vonk_event::trace` for trace comparisons. Import streams, snapshots, stores and replay from `vonk_recording` and enable SQLite there. Remove the `recording` and `sqlite` features from the event dependency.

## Development history

- 2026-12-25 (`0ae1ed9`): Updated portable stream reading to bound individual sections and verify checksums as data is read.
- 2026-12-25 (`529332d`): Added typed event delivery, independent readers, deterministic replay, snapshots and memory or SQLite storage.
