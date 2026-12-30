---
name: vonk-data
description: Check Vonk settings, asset limits, CRC-32C, schema migrations, transactional file updates, SQLite recovery and personal score records. Use for corrupted saves, failed writes or incompatible versions.
---

# Check data before and after failure

For [VPAK archives](../../../crates/vonk-asset/README.md#package-a-scene),
run `bash scripts/verify.sh --package vonk-asset --test package`. Compare
reordered inputs byte for byte. Test malformed references with a valid
checksum separately from damaged payloads.
For VPKZ check the compressed read limit and expanded budget separately.
Run the [cooked gallery](../../../crates/vonk-core/README.md#cooked-scene)
with `gltf` disabled on the load side and compare every RGBA byte.

For persistence failures use an isolated directory and capture the last committed bytes, version and revision. Run these checks from the workspace root as applicable:

- **Migrations:** Compare a contiguous upgrade with a missing step, malformed source and oversized result. Check that the source version and bytes survive rejection. Run `cargo test --locked -p vonk-serialization --test migration`.
- **Replacement:** In `vonk-storage`, distinguish locking in `update` from staging in `replace_checked`. Reject the second validation before rename and check the destination and unrelated files. After rename, a sync failure can leave the replacement visible; inspect the file before retrying. Run `cargo test --locked -p vonk-storage --test lib`.
- **SQLite:** Reopen a temporary recording database and compare batches, snapshots and named replays. Test rejected versions and failed migrations without resetting the database. Run `cargo test --locked -p vonk-recording --features sqlite --test sqlite_recovery`. For identical bytes with divergent playback, follow `vonk-simulation`.

Save the original value or bytes. Run one valid operation and one rejected operation against equivalent initial state. Compare the returned error and the state visible to the next reader.

- **vonk-config:** Resolve defaults, supplied entries and overrides with the same key. Check invalid parsing separately from validation. Inspect typed causes and verify diagnostics omit sensitive values. Keep environment reads at the application boundary.
- **vonk-asset:** Fill the shared byte budget exactly, then exceed it by one byte. Check retained payloads and remaining capacity. A duplicate name should leave the original intact and the reader untouched.
- **vonk-serialization / vonk-checksum:** Start with a known record fixture. Check tag, version, field order and the bytes covered by the checksum. Compare CRC-32C across split points, including empty chunks. Test truncation and altered metadata separately from migration of a valid older record. Keep an independent byte fixture so encoder and decoder cannot mask a shared mistake.
- **vonk-storage / vonk-score:** Use an isolated temporary directory. Reject an update, compare the original file byte for byte, then retry to check lock release. For scores check ties, lower-is-better times and a foreign record before writing a replacement.

For a failed load, identify whether reading, framing, decoding, migration or applying the candidate failed. Check that the active game survives rejected input in the integration test.
