---
name: vonk-data
description: Check Vonk settings precedence, asset byte limits, serialized record compatibility, CRC-32C, storage updates and personal score records.
---

# Check data before and after failure

Save the original value or bytes. Run one valid operation and one rejected operation against equivalent initial state. Compare the returned error and the state visible to the next reader.

- **vonk-config:** Resolve defaults, supplied entries and overrides with the same key. Check invalid parsing separately from validation. Inspect typed causes and verify diagnostics omit sensitive values. Keep environment reads at the application boundary.
- **vonk-asset:** Fill the shared byte budget exactly, then exceed it by one byte. Check retained payloads and remaining capacity. A duplicate name should leave the original intact and the reader untouched.
- **vonk-serialization / vonk-checksum:** Start with a known record fixture. Check tag, version, field order and the bytes covered by the checksum. Compare CRC-32C across split points, including empty chunks. Test truncation and altered metadata separately from migration of a valid older record. Keep an independent byte fixture so encoder and decoder cannot mask a shared mistake.
- **vonk-storage / vonk-score:** Use an isolated temporary directory. Reject an update, compare the original file byte for byte, then retry to check lock release. For scores check ties, lower-is-better times and a foreign record before writing a replacement.

For a failed load, identify whether reading, framing, decoding, migration or applying the candidate failed. Check that the active game survives rejected input in the integration test.
