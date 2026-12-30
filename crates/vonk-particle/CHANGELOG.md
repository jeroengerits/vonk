# vonk-particle changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- `WorldEmitter` schedules seeded three-axis motion at absolute 60 Hz ticks
  and validates world sizes, spread and projected pixel limits.

- `Emitter::frame` and `Emitter::sample` for deterministic, editable
  emission schedules, seeded velocity spread, RGBA and size transitions.

- Guidance on choosing one-shot or repeating particles. Added a [benchmark
  target](benches/vonk-particle/main.rs).

- [Particle guide](README.md) demonstrating expiry and recycling.

## Development history

- 2026-12-25 (`0ae1ed9`): Added tick-based position, expiration and recycling for particle effects.
