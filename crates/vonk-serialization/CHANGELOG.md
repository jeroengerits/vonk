# vonk-serialization changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests compare each integer width and a complete `SAVE` record with
  independent wire bytes. Benchmarks use distinct format and schema values
  and exercise unsigned widening at the exact output limit.

- Benchmark cases for framing, integer codecs, payloads and schema upgrades.

- Guidance on validating a migrated payload before installing it.

- Added `encoded_size` to calculate the complete framed record size before allocating or reading. It returns `None` when the payload length or total size cannot be represented.

### Removed

- **Breaking:** Import `crc32c` directly from `vonk_checksum` instead of `vonk_serialization`.

## Development history

- 2026-12-25 (`529332d`): Added bounded binary encoding and decoding, checksummed frames, schema checks and migrations.
