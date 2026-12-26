# vonk-storage changelog

## Unreleased

### Added

- Added temporary spool files, path and file identity checks, and `replace_checked` for streamed replacements that validate the destination before staging and again before renaming.

## Development history

- 2026-12-25 (`0ae1ed9`): Added game directory resolution, size-limited reads and locked file updates for saves and records.
