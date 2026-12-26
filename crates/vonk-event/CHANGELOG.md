# vonk-event changelog

## Unreleased

- Moved recording and storage to `vonk-recording`. The default `recording` feature preserves access through `vonk-event`. Disable default features for delivery alone, or enable `sqlite` for the database store.

## Development history

- 2026-12-25 (`0ae1ed9`): Updated portable stream reading to bound individual sections and verify checksums as data is read.
- 2026-12-25 (`529332d`): Added typed event delivery, independent readers, deterministic replay, snapshots and memory or SQLite storage.
