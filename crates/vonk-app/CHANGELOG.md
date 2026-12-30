# vonk-app changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests distinguish resuming, resetting and closing a paused frame with
  deferred work. Lifecycle benchmarks exercise mute during pause and
  shutdown with a pending restart.

- Tests check drawing while paused and the one-time shutdown request on close.
- Benchmark cases for frame scheduling and application lifecycle.

- Guidance on draining deferred updates without counting elapsed time twice.

- [Frame loop guide](README.md) covering catch-up limits and pause behavior.

- `Lifecycle` tracks pause, mute, deferred restart and permanent shutdown without requiring a clock, audio device or window. Restart preserves mute, and shutdown cancels outstanding restarts.

## Development history

- 2026-12-25 (`9deeb92`): Added a fixed-update application loop with catch-up limits, pause handling and shutdown.
