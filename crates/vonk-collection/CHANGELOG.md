# vonk-collection changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Guidance on choosing a duplicate-key policy for inventory rows. Added a [benchmark
  target](benches/vonk-collection/main.rs).

### Changed

- Benchmarks prepare fresh input iterators and right-hand ranges before timing.
- Keyed set benchmarks now include both shared and absent keys. Tests use
  the same sample to check representative order and short-circuit positions.

## Development history

- 2026-12-25 (`0ae1ed9`): Updated bounded ranking to skip candidates that cannot displace the last result, using input position to break ties.
- 2026-12-25 (`1f71db0`): Added iterator extensions for grouping, indexing, selection, set operations and ranking.
