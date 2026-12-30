# vonk-config changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks share the `HEALTH` schema. Tests cover integer
  overflow, final validation, override precedence and process variables.

- A schema test distinguishes parsing one key from validating the complete settings.

- Guidance on keeping machine-specific overrides out of replay. Added a [benchmark
  target](benches/vonk-config/main.rs).

### Changed

- Resolution benchmarks prepare override and environment inputs before timing.

## Development history

- 2026-12-25 (`529332d`): Added typed settings with defaults, validation and environment overrides from supplied values or the running process.
