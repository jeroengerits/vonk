# Recording format v1

The database schema, file version and game codec versions advance independently.
Unsigned integers use little-endian byte order in canonical records and files.
SQLite uses **big-endian** fixed-width blob keys so a bytewise comparison orders
the whole unsigned domain. Never serialize a native `usize` or runtime type ID.

`bytes` means a `u64` length followed by that many bytes. No alignment padding
is present. CRC-32C uses the reflected Castagnoli polynomial `0x82f63b78`,
initial value `0xffffffff` and final XOR `0xffffffff`. The check value for
ASCII `123456789` is `0xe3069283`. CRC detects accidental damage. Authenticate
untrusted saves separately.

## Canonical records

| Record | Fields in order |
|---|---|
| Header | game `u64`, rules `u32`, tick rate `u32`, state schema `u32`, seed `u64`, configuration `bytes`, initial state `bytes` |
| Batch | tick `u64`, count `u64`, count events in admitted order |
| Event | phase `u16`, schema `u64`, version `u32`, payload `bytes` |
| Checkpoint | stream ID `u64`, revision `u64`, last tick `u64`, prefix `u32`, branch header, checkpoint CRC `u32` |

Prefix zero is CRC-32C of the canonical header. To advance, resume the CRC
before its final XOR, feed the batch as `bytes` (including the length), then
apply the final XOR. Each tick contributes exactly one batch. Validate
nondecreasing phases, consecutive ticks after the first, and nonzero versions.
The game's state codec owns the logical time origin, RNG, entity generations,
pending commands, input queue and per-type trace counts.

The branch header is an inline Header with the checkpoint codec version and
state in place of the initial version and state. It preserves the original
game, rules, rate, seed and configuration. The checkpoint CRC covers the
checkpoint from stream ID through the last byte of the branch header. A
revision is an exclusive batch count. Checkpoints require revision > 0 and
last tick ≥ revision − 1. An unattached checkpoint cannot prove its own
history; attachment verifies its exact prefix and tick against the journal.

## Files

Read each row in order. Magic is eight literal ASCII bytes without a terminator.
The version is `u16` with value 1. Each file ends with a `u32` CRC-32C over
everything from the magic through the last byte before that CRC, including
version, lengths and all inner checksums. EOF must follow immediately.

### `.vonksnap`

| Field | Encoding |
|---|---|
| Magic and version | `VONKSNAP`, `u16` |
| Image | `bytes` containing exactly one canonical Checkpoint |
| File CRC | `u32` |

### `.vonkreplay`

| Field | Encoding |
|---|---|
| Magic and version | `VONKRPLY`, `u16` |
| Saved prefix | replay ID `u64`, stream ID `u64`, target `u64`, target prefix `u32` |
| Start | canonical Header as `bytes`, prefix zero `u32` |
| Records | exactly `target` repetitions of offset `u64`, canonical Batch as `bytes`, resulting prefix `u32` |
| Checkpoint | `bytes` of length zero for absent, otherwise one canonical Checkpoint |
| File CRC | `u32` |

Offsets run from 0 to target − 1. Empty ticks have count zero and still
advance the prefix. The prefix includes neither offset nor prefix words.
The last computed prefix must equal the saved target prefix. At target zero
there are no records, the saved prefix equals prefix zero, and the checkpoint
must be absent. An embedded image must match this stream and its exact tick,
prefix and game settings at a revision no later than target.

## Bounds and compatibility

The loader checks `Limits.archive` against the entire file. A replay consumes
one stream, one replay, its actual batch and event counts and zero or one
snapshot. The logical `Limits.bytes` charge is 28 for the saved prefix plus
the canonical header, each batch with its eight-byte length, and the optional
checkpoint including its own CRC. A standalone image consumes one snapshot
and its canonical size; it does not allocate the original journal.
`Limits.payload` applies individually to configuration, images and each event
payload. Supply a positive page size for replays.

Export pins the descriptor and requests one page at a time. Loading validates
one batch at a time. The staged batch data and its 12-byte-per-revision index
each spill above 64 KiB to a separate temporary file. The index includes
revision zero. Long recordings therefore need temporary disk space. Unix
unlinks the open spool files immediately; other platforms clean them up on
drop. Playback reads at most one requested page per call. Import is a separate
store operation with its own capacity checks and transaction or staging costs.

Pass a compatibility predicate to `load_snapshot_from` or `load_replay_from`
(or the corresponding `_path` function). It checks the initial header when
present and each checkpoint's branch header. Reject unknown game, rules,
schema or configuration values there. The game driver validates the state,
logical clock and individual input codecs during private reconstruction.
Check the result before changing the active world. Unknown file kinds and
versions, malformed lengths, gaps, noncanonical records, failed CRCs, extra
bytes and unsupported images all fail loading.

## Save and recovery

The `snapshot::portable` and `replay::portable` writer functions flush the
provided writer. A failed writer can contain a partial file. For a durable
slot, use `save_snapshot_path` or `save_replay_path` with the active
`RecordingStore`. Use a trusted directory on a local filesystem that supports
atomic same-directory rename. Keep its names stable during export. The
helpers reject symlink destinations, nonregular files, and the supplied
store's database, `-wal`, `-shm` and `-journal` paths. They resolve parent
aliases and compare file identity for existing aliases on Unix. On other
platforms they conservatively reject files whose creation times cannot
distinguish them from protected files.

The writer exclusively creates a sibling, flushes and syncs its contents,
closes it, and renames it over the slot. Pre-rename errors preserve the old
slot and trigger cleanup of the owned sibling. Unix then syncs the directory.
`CommitUnknown(Operation::Replace)` means the rename succeeded but the
directory sync failed. Reopen using `load_snapshot_path` or `load_replay_path`
and verify the expected image or replay identity, target and prefix before
retrying. A crash before rename may leave an unused temporary sibling.

To branch, restore the standalone image privately, create a fresh stream ID
with `image.branch()` and resume after `image.last_tick`. To transfer history,
load a replay and call
`destination.import_replay(&file, file.descriptor(), file.embedded_snapshot())`.
For a separate checkpoint, export without embedding it and call
`destination.import_snapshot(image)` after importing the replay. Both paths
preserve existing saves on rejection.

## Binary fixtures

`tests/fixtures/` contains independently encoded examples. Stream 17 has game
42, rules 2, rate 60, state schema 1, seed 99, configuration ASCII `abc` and
one initial byte 30. Replay 23 contains damage bytes 12 and 25 on ticks 120
and 121 (phase 3, schema 7, version 1), then an empty tick 122. The checkpoint
is revision 1 with state byte 18. Prefixes from revision 0 through 3 are
3945570695, 863778826, 1849272959 and 4054913479.

| Valid file | Bytes | File CRC (numeric hex) |
|---|---:|---|
| `v1.vonksnap` | 102 | `568cba74` |
| `empty.vonkreplay` | 110 | `f8ad5aaf` |
| `v1.vonkreplay` | 264 | `f3b1d7b4` |
| `embedded.vonkreplay` | 344 | `f0e2fc53` |

Each negative fixture has a valid outer CRC. `bad-crc.vonksnap` has a bad
checkpoint CRC; `impossible.vonksnap` claims 122 batches by tick 120.
`bad-prefix.vonkreplay` zeros the first resulting prefix, and
`missing.vonkreplay` omits the middle batch. `wrong-stream.vonkreplay`,
`stale.vonkreplay` and `future.vonkreplay` contain internally checksummed
images for stream 18, tick 119 or revision 4 respectively.
