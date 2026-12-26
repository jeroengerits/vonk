# vonk-app changelog

## Unreleased

### Added

- [Frame loop guide](README.md) covering catch-up limits and pause behavior.

- `Lifecycle` tracks pause, mute, deferred restart and permanent shutdown without requiring a clock, audio device or window. Restart preserves mute, and shutdown cancels outstanding restarts.

## Development history

- 2026-12-25 (`9deeb92`): Added a fixed-update application loop with catch-up limits, pause handling and shutdown.
