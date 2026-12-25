# vonk-serialization implementation plan

Target `crates/vonk-serialization`, `vonk_serialization`. A game specifies
field order, versions and validation. The library owns bounded canonical bytes,
framing, integrity and the upgrade path. Storage and gameplay remain outside.

| ID | Depends on | Private module and acceptance |
|---|---|---|
| S01 | baseline | `codec`: encode fixed-width integers and length-delimited fields in little endian. Reject overflow, excess lengths, truncation and unconsumed bytes. |
| S02 | S01 | `frame`: separate four-byte kind, format u16, schema u16, payload length u32, payload, CRC-32C u32 over all preceding bytes. Validate before handing out a borrowed payload. Verify known vectors, empty and golden frames, mutations and wrong kind. |
| S03 | S02 | `migration`: contiguous one-version transforms into bounded fresh buffers, reject missing/future versions, bad input and partial failures. Current versions borrow bytes. Compare two-step upgrades with canonical current bytes. |
| S04 | S03 | Exports, example, per-operation benchmarks and [shared gate](docs/foundations.md) with separate schema and file versions, replay prefix checks and transactional restore. |
| S05 | S04 | Move incremental CRC-32C to `vonk-checksum`. Retain the public re-export. Pin split vectors, the event batch prefix and complete game bytes. Verify both backends and reverse dependencies. |

CRC detects accidental corruption only. Do not serialize native memory layout,
hash iteration order, OS paths or runtime tokens. Test `cargo test --locked -p
vonk-serialization` under the [event execution contract](plan-event.md#1-opencode-execution-contract).

## Implementation evidence

S01–04 implemented. `src/{codec,frame,migration,lib}.test.rs` failed on
missing exports before implementation. The green package run, golden
records, example, lint fixes and integration checkpoints are recorded in
the [shared ledger](docs/foundations.md#ledger). `examples/upgrade.rs`
demonstrates exact input consumption and widening a field. The engine
tests also compare incremental CRC against the event stream and reject
checksummed but inconsistent game state.
S05 implemented. The new package's test failed with E0432 before extraction.
The [workspace run](docs/foundations.md#measurements) separates the 17
serialization cases from the single checksum case.
