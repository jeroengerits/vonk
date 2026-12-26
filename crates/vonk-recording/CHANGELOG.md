# vonk-recording changelog

## Unreleased

### Added

- Extracted confirmed input streams, snapshots, replay and storage from `vonk-event`. Applications can now depend directly on `vonk-recording` for in-memory storage or enable `sqlite` for persistent streams.

## Development history

- 2026-12-25 (`529332d`): Introduced the original recording implementation in `vonk-event` alongside deterministic simulation.
