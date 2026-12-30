# vonk-session changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Fixed

- Clarified that `CommandTape::is_empty` checks the whole tape. Use
  `remaining()` to detect the end of playback.

### Added

- Opt-in `VNW1` snapshots carry a bounded world image with the player
  roster through `Server::tick_with_world` and `Client::receive_with_world`.

- `Checkpointed`, `Checkpoint` and `Rollback` support bounded world history,
  branching, batch correction and authoritative snapshot reconciliation.

- Optional `multiplayer` TCP sessions replicate player positions, reconcile
  predicted commands and restore disconnected clients for 600 server ticks.

- Tests distinguish command order, idle ticks, failed journal appends and
  playback after replacing a save. Tape restoration checks the first error
  and preserves the cursor.

- Tests compare a directly simulated command sequence with a live session,
  including an empty tick, and check tape bytes after appending.

- Benchmark cases for simulation callbacks, session recording, file access and playback.

- Guidance on rewinding a command tape and branching from a consumed prefix. See the
  [branch example](examples/branch.rs).

- [Session guide](README.md) with an Emberfall save and replay walkthrough.

- Added `CommandTape` for one-byte commands, with rewindable playback and fallible restoration independent of playback position.

### Changed

- Session benchmarks use the same score simulation as the tests. Playback
  accessors and tape reads start after one step so total and remaining
  lengths differ.

- Session creation benchmarks prepare limits before timing.
- Switched the session journal and playback to `vonk-recording`. Callers can import the store error directly from `vonk_recording::store::StoreError`.

## Development history

- 2026-12-26 (`a08dbac`): Changed the error for ticking a completed simulation to `tick after simulation finished`.
- 2026-12-25 (`65c4014`): Added access to pending input and recordings, plus playback rewind.
- 2026-12-25 (`0ae1ed9`): Added seeded sessions, ordered command recording, portable saves and independent playback.
