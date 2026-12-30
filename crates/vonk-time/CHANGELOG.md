# vonk-time changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks exercise an anchored clock with fractional carry,
  a fixed-step backlog containing two ticks and a remainder, and a paused
  one-shot timer that has already fired.

- Restore benchmarks use saved clock, step and timer states prepared before timing.

- Guidance on combining scaled time with fixed updates and deadlines. Added a
  [benchmark target](benches/vonk-time/main.rs).

## Development history

- 2026-12-25 (`529332d`): Added pausable, scaled clocks, timers and fixed simulation steps with restorable timing state.
