# vonk-session changelog

## Unreleased

### Added

- [Session guide](README.md) with an Emberfall save and replay walkthrough.

- Added `CommandTape` for one-byte commands, with rewindable playback and fallible restoration independent of playback position.

### Changed

- Switched the session journal and playback to `vonk-recording`. Callers can import the store error directly from `vonk_recording::store::StoreError`.

## Development history

- 2026-12-26 (`a08dbac`): Changed the error for ticking a completed simulation to `tick after simulation finished`.
- 2026-12-25 (`65c4014`): Added access to pending input and recordings, plus playback rewind.
- 2026-12-25 (`0ae1ed9`): Added seeded sessions, ordered command recording, portable saves and independent playback.
