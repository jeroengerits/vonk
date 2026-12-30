# vonk-recording

Save confirmed simulation batches, snapshots and replay ranges in memory or\nin a SQLite database. For `vonk_core::recording`, enable `session` on `vonk-core`.

## Recording a confirmed run

Fix input order before simulation. Append one batch per tick and update
live state only after the append succeeds. If the store rejects a batch,
the example keeps both health and the stream revision at their previous values.

```rust
use vonk_recording::{store::*, stream::*, snapshot::Snapshot};
fn run(store: &mut dyn RecordingStore) -> Result<(), Box<dyn std::error::Error>> {
    let id = StreamId(7);
    store.create_stream(id, StreamHeader {
        game: 1, rules: 1, tick_rate: 60, state_version: 1,
        seed: 7, config: vec![], initial: vec![30],
    })?;
    let mut hp = 30_u8;
    let mut head = Revision(0);
    for (tick, amount) in [(120, 12), (121, 25)] {
        let batch = TickBatch { tick, events: vec![StoredEvent {
            phase: 10, schema: 1, version: 1, payload: vec![amount],
        }]};
        let working = hp.saturating_sub(amount);
        head = store.append(id, head, batch)?;
        hp = working;
        if tick == 120 {
            let image = Snapshot::capture(store, id, head, 1, vec![hp])?;
            store.save_snapshot(image)?;
        }
    }
    store.save_replay(42, id, head)?;
    store.append(id, head, TickBatch { tick: 122, events: vec![] })?;
    assert_eq!(store.load_snapshot(id, Revision(1))?.state, [18]);
    let saved = store.load_replay(42)?;
    assert_eq!(saved.target, Revision(2));
    assert_eq!(saved.read_range(store, Revision(1), saved.target)?.batches[0].tick, 121);
    assert_eq!((hp, store.head(id)?), (0, Revision(3)));
    Ok(())
}
let mut store = open_store(StoreConfig::Memory, Limits::default())?;
run(store.as_mut())?;
#[cfg(feature = "sqlite")]
{
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("session.db");
    let mut db = open_store(StoreConfig::Sqlite { path, mode: OpenMode::CreateNew },
        Limits::default())?;
    run(db.as_mut())?;
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

Use an in-memory store to test playback. Enable `sqlite` on `vonk-recording`
when the stream must survive process exit. Keep the game codec version separate
from the storage schema.

## Saving and reopening a session

```sh
cargo run --locked -p vonk-recording --example record_replay
cargo run --locked -p vonk-recording --no-default-features --example save_load -- memory
cargo run --locked -p vonk-recording --features sqlite --example save_load -- sqlite
```

Both commands use a new temporary directory. They export revision 1 and a
four-tick replay separately, advance the source to revision 5, and verify
that importing into a fresh store reproduces the original outcome.

Choose `StoreConfig::Memory` or `StoreConfig::Sqlite { path, mode }` once
with `store::open_store`. Memory lasts for one instance. For a new local
database use `OpenMode::CreateNew`. For restart pass the same path with
`OpenMode::OpenExisting`. A missing feature returns `BackendUnavailable`.
Missing, incompatible and corrupt files produce errors. Keep the current
world until the replacement has been fully reconstructed.

`Limits::default()` allows 64 streams, one million batches, four million
input records, 16 checkpoints per stream and 1,024 replay names. Each
payload, configuration or image can occupy up to 1 MiB. Total logical storage
is 64 MiB, the page size is 64 batches and the archive cap is 128 MiB. Budget
separately for container overhead, SQLite pages, temporary files and the
staged copy of the imported prefix. The default limits are configurable.

### Confirmation and recovery

1. Freeze input, simulate in a recoverable world, then append with the known
   head. A conflict reports both revisions and returns the attempted batch.
   Hold effects until confirmation. Empty ticks advance timers and revisions.
2. Capture only after committing the tick, draining simulation readers and
   clearing staging. Encode scheduler deadlines, ordering counters, generations,
   RNG and topic counts. An unsuccessful save leaves the confirmed tick intact.
3. Use `load_snapshot(id, revision)` for an exact checkpoint. A missing or
   retired image yields `SnapshotNotFound`. `ReplayRunner::play` can seek to
   an earlier endpoint within a named prefix; it reports skipped unsupported
   image versions in `skipped`. Corruption stops reconstruction. Use
   `ReplayRunner::from_start` for a complete trace. A `GameDriver` must suppress
   recording and external effects in replay mode.
4. On `CommitUnknown` stop admission and reopen. For a tick, pass the original
   offset and batch to `replay::reconcile_append`. Retry only on `Retry` with
   the original revision. For saves, compare the exact stored ID, metadata,
   prefix and bytes with the attempt. Resolve mismatches as conflicts. After
   uncertain path replacement verify the destination before retrying.

SQLite uses WAL, FULL synchronization, foreign keys and a 250 ms busy timeout.
`Busy` can be retried under the original precondition. An immediate write
transaction covers validation, inserts, counters and retention. Schema v1
uses application ID `VONK`; ordered migrations run in a transaction. Keep
the database and its active sidecars together. Use portable exports for
transfer. See `crates/vonk-recording/FORMAT.md` for quotas, CRC-32C, replacement
semantics and the independent game, archive and database versions.

### Moving both saves

The same function transfers memory to SQLite or SQLite to memory. Open the
source, create an empty destination with the desired backend, then pass both
stores and two distinct paths. Here game 1 accepts state schema 1; a real
driver must also validate the image contents, input schema and game rules.

```rust
use std::path::Path;
use vonk_recording::{store::*, stream::*, snapshot::portable::*, replay::portable::*};
fn transfer(source: &dyn RecordingStore, destination: &mut dyn RecordingStore,
            snapshot: &Path, replay: &Path) -> Result<(), StoreError> {
    let r = source.load_replay(42)?;
    let s = source.load_snapshot(r.stream_id, Revision(1))?;
    save_replay_path(source, &r, None, replay)?;
    save_snapshot_path(source, &s, snapshot)?;
    let accepts = |h: &StreamHeader| (h.game, h.rules, h.state_version) == (1, 1, 1);
    let file = load_replay_path(replay, destination.limits(), accepts)?;
    let image = load_snapshot_path(snapshot, destination.limits(), accepts)?;
    image.validate(&file)?;
    destination.import_replay(&file, file.descriptor(), Some(&image))
}
```

For separate installation, import the replay with `None`, then call
`import_snapshot(image)` on the matching prefix. Each operation is atomic;
the first remains committed if the second fails. With an embedded checkpoint
pass `file.embedded_snapshot()` to `import_replay`. A standalone image can
start a new stream using `image.branch()` at revision zero. Resume after
`last_tick`; the earlier inputs are unavailable in that branch.

### Adding an adapter

Implement `stream::{StreamReader, StreamAppender}`, the snapshot and replay
reader/store traits, then `store::RecordingStore`. Use owned, contiguous
pages and preserve the original append batch on rejection. Validate canonical
charges and prefix checksums, recheck preconditions under the write lock and
install an imported prefix and its saves atomically. Add the constructor to
`each` in `src/store.test.rs`. Run the following from the workspace:

```sh
cargo test --locked -p vonk-recording --no-default-features
cargo test --locked -p vonk-recording --features sqlite --test store --test sqlite_recovery
cargo test --locked -p vonk-recording --features sqlite --test backend_parity
```
