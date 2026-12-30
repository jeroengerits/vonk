# vonk-audio changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Mono tests and benchmarks cover a tone ending inside a nonzero buffer,
  a falling sweep with noise, and a half-volume mix where one cue ends
  while another continues.

- Import PCM16 WAV samples or stream them incrementally into `StereoMixer`.
  Route voices through gain buses, move sources and listeners, and export
  48 kHz stereo WAV files. The mono `Mixer` retains its existing behavior.

- Guidance on handling mixer capacity and overlapping cues. Added a [benchmark
  target](benches/vonk-audio/main.rs).

- [Mixing guide](README.md) with a bounded voice pool and sample buffer.

### Changed

- **Breaking:** Replace `Cue::Lock`, `Cue::Clear` and `Cue::GameOver` with `Cue::Impact`, `Cue::Rise` and `Cue::Rumble`. The sound and sample counts are unchanged.

## Development history

- 2026-12-26 (`a08dbac`): Added `Impact`, `Rise` and `Rumble` as aliases for `Lock`, `Clear` and `GameOver`, respectively.
- 2026-12-25 (`0ae1ed9`): Added configurable frequency sweeps and tones with durations measured in samples.
- 2026-12-25 (`9deeb92`): Introduced a bounded mono mixer for game sound effects.
