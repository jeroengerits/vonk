# vonk-string changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks distinguish scalar offsets from UTF-8 byte ranges,
  whitespace cleanup from identifier formatting, and numeric asset order
  from lexical order.

- Guidance on choosing character boundaries for labels. Added a [benchmark
  target](benches/vonk-string/main.rs).

### Changed

- Named formatting benchmarks prepare bindings before timing.

## Development history

- 2026-12-25 (`0ae1ed9`): Added an ASCII fast path for lowercasing words while retaining Unicode handling.
- 2026-12-25 (`1ee7431`): Added UTF-8 string and word helpers, label formatting, wildcard matching and natural sorting.
