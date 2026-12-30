# vonk-checksum changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Guidance on preserving the checksum across chunk boundaries. Added a [benchmark
  target](benches/vonk-checksum/main.rs).

## Development history

- 2026-12-25 (`529332d`): Added incremental CRC-32C so records and event streams can be checked in chunks.
