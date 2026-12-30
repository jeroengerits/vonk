# vonk-debug changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- `Profile` retains bounded CPU spans, GPU durations and resource byte
  samples and exports Chrome Trace Event JSON with an eviction count.

- Tests check marker clipping and overflow, alternating frame intervals,
  overlay pixels, and replay cancellation and divergence. Benchmarks now
  read a paused controller, an overflowing draw list and a replay stopped
  at a mismatched digest.
- Tests check the pause flag before and after consuming queued steps.

- Benchmark cases for drawing markers, composing the overlay and inspecting
  playback, including seeking, cancellation and digest comparisons.

- Guidance on separating debugger actions from recorded commands. Added a [benchmark
  target](benches/vonk-debug/main.rs).

- [Debugging guide](README.md) for single stepping and Ricochet overlays.

### Changed

- Pause and drawing benchmarks prepare controls and marker inputs before timing.

## Development history

- 2026-12-25 (`65c4014`): Added timing overlays, debug shape drawing, single-step controls and replay inspection for finding simulation mismatches.
