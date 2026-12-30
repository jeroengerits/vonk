# vonk-routing changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests verify source and edge identifiers in rejected route restrictions.

- Guidance on identifying the correct edge when closing parallel roads.

- Find deterministic least-cost trips, block individual parallel edges and cache reachable or unreachable results by revision, restrictions and endpoints. Invalid requests and unrepresentable costs return distinct errors.

### Changed

- Blocked route benchmarks prepare the outgoing edge selection before timing.
