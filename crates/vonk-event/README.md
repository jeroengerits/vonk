# vonk-event

From a sibling crate use `vonk-event = { path = "../vonk-event" }` and
`use vonk_event::prelude::*;`. The only default runtime dependency is the
workspace's `vonk-checksum`. Add `features = ["sqlite"]` to enable bundled SQLite
through optional `rusqlite`. This is a new package; there is no previous
event database or crate name to migrate. Keep engine-specific commands and
codecs in the game. Existing gameplay enums can be registered as single topics.

Run these examples from the workspace root:

```sh
cargo run -p vonk-event --example headless
cargo run -p vonk-event --example record_replay
```

`headless` checks two hits before a HUD read, one death and an empty extra
frame. `record_replay` checks the same outcome with reversed worker completion
order, a checkpoint after the first hit and a timer firing on an empty tick.
For `save_load` with memory or SQLite, see [Saving and reopening a session](#saving-and-reopening-a-session).

Each world owns a bus. Commit after gameplay to make damage visible together.
Two hits take health from 30 to 18 to 0. Audio can drain every tick while the
HUD reads both changes in one frame. Only the transition to zero emits death.

```rust
use vonk_event::prelude::*;

#[derive(Debug)]
struct DamageApplied {
    target: u64,
    hp_after: u16,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bus = EventBus::new();
    bus.register::<DamageApplied>(ChannelConfig {
        max_pending: 64,
        history: 256,
    })?;

    let mut audio = bus.subscribe::<DamageApplied>(Start::Now)?;
    let mut hud = bus.subscribe::<DamageApplied>(Start::Now)?;

    bus.try_publish(DamageApplied { target: 7, hp_after: 18 })?;
    assert_eq!(bus.read(&mut audio)?.count(), 0);
    bus.commit(Step::new(120, 30))?;
    assert_eq!(bus.read(&mut audio)?.count(), 1);
    assert_eq!(bus.read(&mut audio)?.count(), 0);

    bus.try_publish(DamageApplied { target: 7, hp_after: 0 })?;
    bus.commit(Step::new(121, 30))?;
    assert_eq!(bus.read(&mut audio)?.count(), 1);

    let changes: Vec<_> = bus.read(&mut hud)?
        .map(|r| (r.event.target, r.event.hp_after))
        .collect();
    assert_eq!(changes, [(7, 18), (7, 0)]);
    Ok(())
}
```

## Recording a confirmed run

The recorder freezes input order before simulation and appends exactly one
batch per completed tick. Here the game codec represents health with one byte.

```rust
use vonk_event::{store::*, stream::*, snapshot::Snapshot};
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

## Live delivery

Use Rust newtypes for separate
topics and one enum when press/release order matters. Each channel has its own
sequence. Commit distinct phases to express cross-topic causality. Empty commits
advance simulation time. Rendering and pauses leave history intact.

Budget `max_pending` for a whole burst and `history` for the longest reader pause.
For 64 facts per tick and four unread ticks, reserve 64 and 320 respectively.
Registration reserves both buffers; budget separately for payload-owned memory.
Preflight every critical output before mutating the world. Keep the input until
success. To roll back a partially staged game tick, restore a private checkpoint
with a fresh bus and readers. Atomicity covers returned commit errors only.
Process failure and panicking payload destructors can interrupt a commit.

`Start::Now` includes pending work. `Oldest` starts at the retention floor.
Treat simulation lag as a failed invariant. For a lagged HUD, rebuild from the
world, then `recover` to `Now`; use `Oldest` for effects worth catching up.
Reads take time proportional to the records inspected. Dropping a subscription
requires no cleanup. Release event borrows before publishing derived facts:

```rust
use vonk_event::prelude::*;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut bus = EventBus::new();
bus.register::<u8>(ChannelConfig { max_pending: 1, history: 3 })?;
let mut cursor = bus.subscribe::<u8>(Start::Now)?;
bus.try_publish(1u8)?;
bus.commit(Step::new(0, 0))?;
let value = *bus.reader::<u8>()?.read(&mut cursor)?.next().unwrap().event;
bus.try_publish(value)?;
# Ok(()) }
```

```compile_fail
use vonk_event::prelude::*;
fn publish(bus: &mut EventBus, cursor: &mut Subscription<u8>) {
    let record = bus.read(cursor).unwrap().next().unwrap();
    bus.try_publish(1u8).unwrap();
    println!("{}", record.event);
}
```

```compile_fail
use vonk_event::prelude::*;
fn duplicate(cursor: Subscription<u8>) { let other = cursor.clone(); }
```

```compile_fail
use vonk_event::prelude::*;
fn mismatch(bus: &EventBus, cursor: &mut Subscription<u8>) {
    bus.reader::<bool>().unwrap().read(cursor).unwrap();
}
```

## Choosing the owner

| Need | Owner |
|---|---|
| Current health or a held button | World state. Initialize a new HUD from this state. |
| A request to apply damage | A command with one responsible combat system. |
| A completed hit, even on a despawned entity | An immutable fact carrying the full entity generation and result. |
| External input that must reproduce a session | Game recorder, with stable schema identifiers and versions. |

Keep the bus private to the engine. Grant a producer a `Publisher` and a
consumer a `TopicReader`. An accepted publish does no I/O or callbacks.
Publication and lookup take amortized constant time. A successful commit
visits each registered topic and moves pending facts in FIFO order.

### Operating the bus

1. Buffer input edges in order, even during frames without a tick.
2. On the next tick, admit each edge once and commit input at phase 10.
3. Emit contact transitions at 20. At 30 check entity generations and reserve
   room for damage **and** death before applying a lethal hit.
4. Finish deferred work at 40. Let presentation consume zero or more ticks.
5. On reload create a new bus. A stale cursor returns `WrongBus` even before
   its old topic is registered. Recreate readers and initialize views again.

```rust
use vonk_event::{prelude::*, ReadError};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut bus = EventBus::new();
bus.register::<u16>(ChannelConfig { max_pending: 1, history: 1 })?;
let mut hud = bus.subscribe::<u16>(Start::Now)?;
for (tick, hp) in [(120, 18u16), (121, 0)] {
    bus.try_publish(hp)?;
    bus.commit(Step::new(tick, 30))?;
}
assert_eq!(bus.read(&mut hud).err(), Some(ReadError::Lagged { missed: 1 }));
assert_eq!(bus.recover(&mut hud, Start::Oldest)?, 1);
assert_eq!(bus.read(&mut hud)?.next().map(|r| *r.event), Some(0));
# Ok(()) }
```

### Scheduling and correction

Use `dispatcher::Outbox` per logical partition. Submit one complete set to
`EventBus::merge` per step, then commit that exact step. A rejected merge
leaves every outbox reusable. Use a separate `dispatcher::Signal` for local
synchronous callbacks. Keep the connection token alive for as long as needed.
Expose only a guarded `middleware::PublishPipeline` when a rule is mandatory.
Filters consume inspected records for their own reader. An independent
`diagnostics::Inspector` can discard old observations without moving gameplay
cursors; recover its own lag separately.

Schedule commands with `scheduler::TickScheduler::schedule_at`. Advance even on
empty ticks. Ties follow insertion order. Save the logical checkpoint including
the next sequence and pending deadlines. Restore with a trusted capacity and
obtain fresh handles. Pause by leaving the tick unchanged.

For prediction, buffer occurrences with `replay::EffectBuffer`. On correction
rewind to the last valid tick and re-simulate from confirmed inputs. Discard
the speculative world and bus together. On success append the corrected input
and confirm effects once. Confirmation is process-local. For durable rewards
use a persistent idempotency key (timeline, tick, occurrence) at the sink.
The journal never stores pending side effects.

## Saving and reopening a session

```sh
cargo run -p vonk-event --no-default-features --example save_load -- memory
cargo run -p vonk-event --features sqlite --example save_load -- sqlite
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
transfer. See [the v1 formats](FORMAT.md) for quotas, CRC-32C, replacement
semantics and the independent game, archive and database versions.

### Moving both saves

The same function transfers memory to SQLite or SQLite to memory. Open the
source, create an empty destination with the desired backend, then pass both
stores and two distinct paths. Here game 1 accepts state schema 1; a real
driver must also validate the image contents, input schema and game rules.

```rust
use std::path::Path;
use vonk_event::{store::*, stream::*, snapshot::portable::*, replay::portable::*};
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
`each` in `tests/store_contract.rs`. Run the following from the workspace:

```sh
cargo test -p vonk-event --no-default-features
cargo test -p vonk-event --features sqlite --test store_contract --test sqlite_recovery --test backend_parity
```

See [measurements and workloads](BENCHMARKS.md) for performance checks.
