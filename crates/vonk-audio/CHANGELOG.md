# vonk-audio changelog

## Unreleased

### Added

- [Mixing guide](README.md) with a bounded voice pool and sample buffer.

### Changed

- **Breaking:** Replace `Cue::Lock`, `Cue::Clear` and `Cue::GameOver` with `Cue::Impact`, `Cue::Rise` and `Cue::Rumble`. The sound and sample counts are unchanged.

## Development history

- 2026-12-26 (`a08dbac`): Added `Impact`, `Rise` and `Rumble` as aliases for `Lock`, `Clear` and `GameOver`, respectively.
- 2026-12-25 (`0ae1ed9`): Added configurable frequency sweeps and tones with durations measured in samples.
- 2026-12-25 (`9deeb92`): Introduced a bounded mono mixer for game sound effects.
