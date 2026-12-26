# vonk-score changelog

## Unreleased

### Added

- [Ranking guide](README.md) covering tied results and persistent personal bests.

### Changed

- Made `persistence` a default feature. Disable default features to use ranking without storage or serialization; `load` and `record` require `persistence`.

## Development history

- 2026-12-25 (`0ae1ed9`): Added ranking and persistent personal records for games where either higher or lower scores win.
