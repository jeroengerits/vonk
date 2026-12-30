# vonk-storage changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check lock contention across processes, exact read limits and
  recovery after a rejected replacement with an occupied staging name.
  Benchmarks compare cloned file handles and replace distinct records.

- Tests exercise directory creation, spool rewinding and file identity.

- Benchmark cases for record reads, directory lookup and unchanged updates.

- Guidance on reading the current value inside a locked update.

- [Storage guide](README.md) demonstrating locked save slot initialization.

- Added temporary spool files, path and file identity checks, and `replace_checked` for streamed replacements that validate the destination before staging and again before renaming.

## Development history

- 2026-12-25 (`0ae1ed9`): Added game directory resolution, size-limited reads and locked file updates for saves and records.
