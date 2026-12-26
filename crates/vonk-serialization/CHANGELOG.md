# vonk-serialization changelog

## Unreleased

- Added `encoded_size` to calculate the complete framed record size before allocating or reading. It returns `None` when the payload length or total size cannot be represented.

## Development history

- 2026-12-25 (`529332d`): Added bounded binary encoding and decoding, checksummed frames, schema checks and migrations.
