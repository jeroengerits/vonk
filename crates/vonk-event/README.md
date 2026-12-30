# vonk-event

Use `vonk_event` for live delivery and `vonk_event::trace` to compare observed events.
For durable input streams, snapshots, replay and SQLite, use `vonk-recording`.

```sh
cargo run --locked -p vonk-event --example headless
```

In `examples/headless.rs`, two hits take health from 30 to 18
to 0. Audio reads each tick. The HUD sees both hits in one frame and none
in the next. Only the transition to zero emits a death event.

Give each world its own bus. Commit after gameplay so readers see all
damage from the step together.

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

Give each independent observer its own reader. If both sound and scoring need a
hit, advancing the sound reader should leave scoring free to read the same hit.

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

### Example tick order

The game chooses the phase numbers. This order makes damage visible
after contact processing:

1. Buffer input edges in order, even during frames without a tick.
2. On the next tick, admit each edge once and commit input at phase 10.
3. Emit contact transitions at 20. At 30 check entity generations and reserve
   room for both damage and death before applying a lethal hit.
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

For prediction, buffer occurrences with `vonk_recording::replay::EffectBuffer`. On correction
rewind to the last valid tick and re-simulate from confirmed inputs. Discard
the speculative world and bus together. On success append the corrected input
and confirm effects once. Confirmation is process-local. For durable rewards
use a persistent idempotency key (timeline, tick, occurrence) at the sink.
The journal never stores pending side effects.

## Integration and checks

For `vonk_core::event`, enable `simulation` on `vonk-core`.

```sh
cargo test --locked -p vonk-event
```
