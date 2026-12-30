# vonk-score changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Guidance on keeping rank and personal record ordering consistent. Added a
  [benchmark target](benches/vonk-score/main.rs).

- [Ranking guide](README.md) covering tied results and persistent personal bests.

### Changed

- Made `persistence` a default feature. Disable default features to use ranking without storage or serialization; `load` and `record` require `persistence`.

## Development history

- 2026-12-25 (`0ae1ed9`): Added ranking and persistent personal records for games where either higher or lower scores win.
