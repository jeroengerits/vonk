# vonk-state changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check each guard call and the retained value after accepted,
  denied and repeated requests. Benchmarks cover all three paths.

- Guidance on handling repeated requests in a transition guard. Added a [benchmark
  target](benches/vonk-state/main.rs).

- [Transition guide](README.md) demonstrating guarded resume requests.

## Development history

- 2026-12-25 (`9deeb92`): Added guarded state transitions so games can reject invalid moves between states.
