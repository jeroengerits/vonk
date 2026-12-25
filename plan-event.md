# vonk-event — Rust game engine implementation plan

**Target**  ·  Cargo package `vonk-event`  ·  `crates/vonk-event/`  ·  `use vonk_event::prelude::*`

Build a standalone Rust crate for typed publish/subscribe, deterministic delivery and recorded game sessions. The engine chooses when facts become visible. Each consumer owns its reading position. A game can record inputs, restore a checkpoint and reproduce the same outcome without repeating presentation effects.

**First playable milestone** — Two hits land before the next rendered frame. Combat applies both hits, publishes one death, and leaves health at zero. Audio observes two hits. The HUD catches up in one read. An extra frame produces no duplicate feedback.

**Completion milestone** — Run the same game with an in-memory store and a persistent SQLite store. Save a snapshot after the first hit and a replay after the final tick. Exit, reopen the database in a new process and resume from the snapshot. Transfer both saves between backends. Every route must reproduce the same state and matching trace. A corrected prediction produces no ghost death or duplicate reward.

**Naming** — Use `name = "vonk-event"` in Cargo, `crates/vonk-event/` on disk and `vonk_event` in Rust. Keep `plan-event.md` as the OpenCode entry point. Follow the [Cargo library target naming rules](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#library).

## 1. OpenCode execution contract

Place this file at the workspace root. Start OpenCode there and run the following goal.

```text
/goal Implement @plan-event.md E01–E27 for vonk-event with TDD, DDD and SOLID. Verify interchangeable memory/SQLite stores and snapshot/replay saves across restarts. Resume verified work, parallelize independent tasks, report and checkpoint each batch, rerun failed and affected tests, then run all release checks.
```

The goal covers **all 15 modules**, `prelude.rs` and `lib.rs`. The playable milestone is an intermediate checkpoint. Continue through both storage backends, scheduling, replay, portable files, diagnostics and final verification. Both adapters must ship. The SQLite feature lets consumers opt in at build time. Keep the plan filename stable.

### How to work

1. **Inspect first.** Read applicable `AGENTS.md` files, Cargo manifests, toolchain constraints, CI, existing event code, tests, examples and current changes. Record the starting test status of affected packages. Reuse working behavior. Keep unrelated work intact.
2. **Use one package.** If the engine already has an equivalent crate, migrate it in place to `crates/vonk-event` and update its package name, workspace membership, path dependencies, imports, examples, documentation, CI and generated lockfile as applicable. Preserve unrelated modules named `event` and any user changes. If a distinct package already owns `vonk-event`, resolve its identity before merging or replacing code.
3. **Use test-driven development (TDD).** For each observable behavior, write the smallest failing test, run it and confirm the intended failure. Implement the smallest passing change. Refactor behind green tests. A typo, broken fixture or missing toolchain does not demonstrate a failing behavior. Add a regression test before correcting each discovered defect.
4. **Respect dependencies.** Use the task tables in section 7. Run independent tests or tasks in parallel when their inputs are ready and their write sets do not overlap. Serialize changes to shared manifests, exports, fixtures and the progress file. Integrate and verify the combined result after every batch.
5. **Keep the loop short.** During development rerun failures and tests affected by the change, including downstream callers. A change to a shared invariant widens the affected set. Run the entire release checklist after integration. Fix failures and repeat invalidated checks.
6. **Finish autonomously.** Resolve routine implementation choices using workspace conventions. If genuinely blocked, record the evidence and continue independent work. Never weaken a test, silence a lint broadly or mark an unavailable check as passed.

### Checkpoint and resume

Use one progress file at `docs/vonk-event-progress.md`, or the repository's existing equivalent. Update it after every batch and before handing off. Keep the plan as the specification. Record the source revision, relevant working-tree changes and a short fingerprint of the tested inputs, including uncommitted changes.

| IDs | State | Evidence | Changed files and dependencies | Next action |
| --- | --- | --- | --- | --- |
| E01 | pending | No runs yet | Workspace and crate manifests | Inspect existing code and baseline |

Use `pending`, `red`, `green`, `done` or `blocked`. For each task record the failing test name and reason, passing command and result, relevant files, outstanding risks and next unfinished test. Mark `done` only after refactoring and verifying acceptance. On resume, compare evidence with the current tree. Carry forward the existing progress log when renaming the crate. Keep completed work whose inputs still match. When upgrading an earlier plan, recheck E01, E04, E14–E17 and E20–E21 against the revised names, contracts and examples. A previous E21 release does not satisfy the new E27 gate. Reopen only changed or affected tasks. Resume an existing failing test before writing another one.

After each batch report one short update with completed IDs, total progress out of 27, passing or failing checks, blockers and next IDs. Keep long logs in the workspace. Do not invent test counts or benchmark results.

## 2. Domain model and module ownership

### Domain language

| Game question | Mechanism | Example |
| --- | --- | --- |
| What happened? | Immutable event, zero or more readers | `DamageApplied`, `EntityDied`, `LapCompleted` |
| Who must act? | Command with one responsible owner | `ApplyDamage`, `Respawn`, `Despawn` |
| What is true now? | World state or a query | Health, position, button held, line of sight |
| What must be reproducible? | Versioned external facts in an ordered stream | An input edge admitted at a particular tick and phase |
| Where can reconstruction start? | Consistent snapshot at a stream revision | World state just after tick 120 |
| Which run should a player watch? | Saved replay with a fixed end revision | A race ending at lap three, even if the player kept driving |
| What survives closing the game? | A committed SQLite record or a completed portable save | A checkpoint and a replay opened tomorrow |

Keep combat, input mapping, entity ownership, physics, UI, audio and network policy in their own domains. Use transitions such as `TriggerEntered` or `JumpPressed`. Keep continuous transforms, per-particle updates and contact manifolds with their owners. Prefer generation-aware entity handles and enough immutable data for consumers to react after an entity disappears.

### Bounded contexts and source layout

Use one independently buildable crate. Each directory below is relative to `crates/vonk-event/src/` and has a `mod.rs` entry point. Split internal files by responsibility as behavior grows. Add files with their first passing behavior. Keep implementation details private.

| Context | Module | Responsibility and primary types | Tasks |
| --- | --- | --- | --- |
| Shared vocabulary | `event/` | `Event`, `Step`, `Sequence`, `EventRef` and record metadata | E01–E02 |
| Live delivery | `queue/` | Bounded FIFO staging and reusable producer `Outbox<E>` | E02, E09 |
| Live delivery | `channel/` | One concrete `Channel<E>`, limits, retained ring and sequence arithmetic | E02 |
| Live delivery | `subscription/` | `Subscription<E>`, `Start`, borrowed iterator, lag and recovery | E03 |
| Live delivery | `bus/` | `EventBus` identity, registry and atomic visibility across registered channels | E04 |
| Live delivery | `pubsub/` | Typed `Publisher<E>` and `TopicReader<E>` views over the same bus | E04 |
| Delivery policy | `dispatcher/` | Deterministic outbox merge and isolated synchronous `Signal<E>` connections | E09–E10 |
| Delivery policy | `filter/` | Borrowed per-reader predicates and generation-aware target matching | E11 |
| Delivery policy | `middleware/` | Opt-in ordered admission checks before staging | E12 |
| Scheduled work | `scheduler/` | `TickScheduler<C>` and generation-checked `ScheduleHandle` for due commands | E13 |
| Recorded history | `stream/` | `StreamHeader`, `StreamId`, `Revision`, `StoredEvent`, `TickBatch`, ordered ranges and schema metadata | E14 |
| Recorded history | `store/` | Shared ports, `RecordingStore`, `InMemoryEventStore`, `SqliteEventStore`, transactions and migrations | E15–E17, E22–E23, E26 |
| Reconstruction | `snapshot/` | `Snapshot`, `SnapshotStore`, capture, exact restore, selection and portable snapshot I/O | E16, E24–E26 |
| Reconstruction | `replay/` | `ReplayStore`, `ReplayRunner`, game driver, trace comparison, confirmed effects and portable replay I/O | E17–E18, E24–E26 |
| Observability | `diagnostics/` | Value-only statistics, high-water marks and opt-in bounded inspector | E06, E19 |

`lib.rs` documents guarantees, declares modules and re-exports the public surface. `prelude.rs` re-exports common live types only, including `EventBus`, `Event`, `ChannelConfig`, `Start`, `Step`, `Subscription` and `EventRef`. Keep specialized storage, scheduling and replay APIs under their module paths. Place errors beside the operations that produce them and expose public error types through reachable paths. Keep queues, channel internals, erased registry entries and cursor fields private.

### Domain-driven design (DDD) and SOLID

Treat a bus as the consistency boundary for a live step, a single stream as the consistency boundary for an append and a scheduler as the owner of its command handles. Give each world, timeline and scheduler its own identity. Represent steps, sequences, revisions and limits as validated values. Translate between gameplay events and stored records in the game adapter. Advance cursors, revisions and clocks through their owners' operations.

- **Single responsibility.** A channel owns retention. A subscription owns progress. The bus alone makes a step visible. A stream owns revision rules. Storage adapters own persistence mechanics. The game owns mutation and meaning.
- **Open/closed.** Adding a gameplay event requires a new Rust type and registration. Extend predicates, admission rules, codecs and replay drivers without editing a central gameplay enum or adding type-specific branches.
- **Liskov substitution.** Run one conformance suite for both storage adapters with the same limits, inputs, error cases and expected outputs. Backend selection must leave the recorder, replay runner and game code unchanged. A typed publisher must return the same outcomes as direct publication.
- **Interface segregation.** Give producers publish-only access, consumers read-only access and the engine exclusive commit access. Separate read and append capabilities where a replay reader needs only reads. Keep traits small and introduce them at actual substitution points.
- **Dependency inversion.** Define storage and replay contracts in domain terms. Inject adapters into the runner. The bus requires no store, codec, clock, executor or gameplay service. The store accepts owned records and knows nothing about live subscriptions.

`event` and `stream` hold value types. `queue` feeds `channel`. The bus coordinates channels and subscriptions. `pubsub`, `dispatcher` and `middleware` call the same live operations. `filter` wraps reads. Keep stream, snapshot and replay data contracts independent of concrete storage. Define read and write traits next to the domain values they use. Compose them in `store` and put concrete adapters in `store/memory/` and `store/sqlite/`. Keep the shared file envelope in a private `stream/format.rs`. The replay runner depends only on read capabilities and game callbacks. Diagnostics expose values without taking ownership of the bus. Keep this direction acyclic and check it in review.

Use safe Rust and the standard library by default. Match the workspace edition, minimum supported Rust version and lint policy. Keep the core independent of ECS, math, graphics, audio, networking, async runtimes and serializers. Gate the optional `rusqlite` dependency and SQLite migrations behind the `sqlite` feature. Keep portable file I/O available in the default build. Document dependencies and match the workspace toolchain. Avoid a trait per struct and a separate crate per module.

`vonk-checksum` owns the incremental CRC-32C calculation shared with
`vonk-serialization`. Each format owns the bytes it covers. Keep the two
format crates independent and verify the [golden records](docs/foundations.md#running-and-restoring-a-game)
when changing either format.

## 3. Live event delivery

### Public contract

Treat this example as an executable specification. Make it a passing rustdoc test by E04. The payload deliberately has no `Clone` implementation. The numeric target keeps this example portable. Use a generation-aware handle in the game fixture.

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

| Operation | Observable contract |
| --- | --- |
| `EventBus::new()` | Create an isolated world or time domain with a fresh identity and no committed step |
| `register::<E>(config)` | Install exactly one typed channel. Require `0 < max_pending <= history`. Return a typed error on invalid limits, duplicates or failed reservation |
| `try_publish(event)` | Append an owned payload in call order. On failure return `PublishError<E>` with the original payload and reason |
| `remaining_pending::<E>()` | Report free staging slots, including zero. Unknown type is an error |
| `subscribe::<E>(Start::Now)` | Begin at the current committed tail. Events already pending become readable after commit |
| `subscribe::<E>(Start::Oldest)` | Begin at the oldest retained sequence, or the tail when empty |
| `commit(step)` | Exclusively validate the entire step and expose all pending channels together. An empty successful commit advances the step |
| `read(&mut subscription)` | Return a borrowed FIFO iterator. Advance only for records yielded by the underlying iterator |
| `recover(&mut subscription, start)` | Explicitly move a lagged cursor to the oldest retained record or the current tail. Report the exact number skipped. Reject a healthy cursor without moving it |
| `publisher::<E>()` and `reader::<E>()` | Resolve a registered topic and return a narrow borrowed view. Reuse channel operations, identity checks and errors |
| `stats::<E>()` | Return a statistics snapshot without payload access or mutation |

Use a blanket `Event` implementation for `Send + Sync + 'static` types. No derive macro, cloning, serialization or payload formatting is required. Distinguish topics that share fields with Rust newtypes. Use an enum channel for interleaved facts such as press and release. Separate types have independent FIFO order. Express cross-type causality with phases.

### Invariants and implementation

1. **Identity and lookup.** Use a private shared identity token for a bus and its subscriptions. Compare token identity before looking up the channel so stale readers always return `WrongBus`. Old subscriptions must not retain an old world's history. Use a `TypeId` lookup into a registration-ordered vector of erased channels. Downcast once per typed operation or batch. Keep actual records concrete. Runtime IDs, pointers and hash iteration never determine simulation order or stored identity.
2. **Stage.** Preallocate a bounded `Vec<E>` for pending items and a `VecDeque<Record<E>>` for retained history. Enforce logical limits even when the allocator reserves more. Accept events with zero subscribers. A successful publish moves the value once into staging. It performs no callback, blocking I/O or automatic store write.
3. **Preflight.** Order `Step { tick: u64, phase: u16 }` lexicographically. Tick gaps are legal. Reject repeated or reversed steps. Check every channel's exclusive tail plus pending length with checked arithmetic before draining anything. Reserve storage during registration. Validation failure preserves the previous step, pending batches, sequences and history across all types. Diagnostic error counters may advance.
4. **Commit.** Assign consecutive per-type sequences from zero. Evict before inserting into a full ring. Move pending items into history in FIFO order and reuse capacity. No user policy runs during commit. The atomicity guarantee covers returned errors. Document the boundary for panicking payload destructors and process failure.
5. **Read.** `EventRef<'bus, E>` contains `step`, `sequence` and `event: &'bus E`. Keep the immutable bus borrow separate from the mutable subscription borrow. A subscription is neither `Copy` nor `Clone` and holds only identity, type and next sequence. Dropping it needs no registry cleanup. Ending an iterator early leaves the remaining records unread. Finish reading before publishing derived events, using a local outbox when necessary.
6. **Recover.** Let `base` be the oldest retained sequence and `end` the exclusive tail. Positions in `base..=end` are valid. At `end` the iterator is empty. If `cursor < base`, return `Lagged { missed: base - cursor }` without movement. Recovery skips `base - cursor` at `Oldest` or `end - cursor` at `Now`. Treat a cursor beyond the tail as invalid. Never silently rewind.
7. **Bound work.** Aim for amortized constant-time lookup and staging, commit proportional to registered channels plus pending records, and reading proportional to the records inspected. Avoid per-event boxing, global locks and per-reader payload copies. Delivery tracks observation. The owning game decides whether a side effect can safely repeat.

### Capacity and failure policies

Size pending capacity for the largest burst between commits. Size history for all unread ticks plus headroom. At 64 events per tick, four unread ticks and one spare burst, start with `max_pending = 64` and `history = 320` if one phase admits at most 64 items. Payload-owned heap memory needs a separate budget.

| Condition | Required response |
| --- | --- |
| Unregistered type or full queue | Return the rejected payload with a typed reason. Preserve accepted items |
| Critical gameplay event rejected | Stop the step before exposing inconsistent state. Restore a game checkpoint or terminate that step with a surfaced error |
| Cosmetic event rejected | Permit explicit producer-side discard. Count it separately from rejection |
| Critical reader lags | Treat the gap as a failed simulation invariant. Surface the exact loss |
| Presentation reader lags | Rebuild durable UI state from the world and recover to `Now`. Effects may choose `Oldest` |
| Invalid registration, wrong world, invalid step or exhausted sequence | Return a specific error. Keep state unchanged apart from diagnostics |

Provide actionable standard error implementations. Never include event bodies in default error displays. A game with exclusive producer access checks remaining slots for **every** required output before mutating state. A lethal hit needs one damage slot and one death slot. Commit controls event visibility only. The game owns consistency across its world changes, input journal and live bus.

## 4. First playable integration

Put the reusable headless fixture in test support and expose a runnable `examples/headless.rs`. Use a small local world model so the crate tests run without the game engine. Where an engine integration already exists, exercise its real entity handle from the engine side.

| Phase | Engine work | Facts visible after commit |
| --- | --- | --- |
| 10 · Input | Assign buffered input edges once to this tick | `JumpPressed`, `FirePressed` |
| 20 · Physics | Detect contact transitions | `CollisionStarted`, `TriggerEntered` |
| 30 · Gameplay | Read contacts, validate generations and preflight outputs, then apply combat | `DamageApplied`, `EntityDied`, `ScoreChanged` |
| 40 · End of tick | Process reactions and deferred world changes | `LootDropped`, `EntityRemoved` |
| Presentation | Drain each consumer after zero or more simulation ticks | Update HUD, audio counters, particles and camera effects |

The example owns these phase numbers. A frame never clears simulation history. A paused game may use a separate frame bus for UI. If both press and release arrive in a frame with no simulation tick, buffer both. During three catch-up ticks, assign the pair once in admission order.

Start at 30 HP with audio, HUD and death subscriptions installed. Only combat mutates health. Emit death on a positive-to-zero transition.

| Moment | Action | Expected observation |
| --- | --- | --- |
| Tick 120 | Hit for 12 | HP 18. Audio drains one hit after phase 30 |
| Tick 121 | Hit for 25 | HP 0. Audio drains a second hit. One death is published |
| Tick 122 | A stale contact targets the dead entity | No third damage or second death |
| Frame A | First HUD and VFX reads | HUD observes `[18, 0]` and displays 0. VFX sees one death |
| Frame B | No simulation tick runs | All drained readers are empty |
| Scene reload | Replace the bus, then reuse the entity slot with a new generation | Old readers return `WrongBus`. Ignore stale targets. A new HUD initializes from world state |

Compare the same logical trace for one tick per frame, multiple ticks per frame, extra empty frames and pauses. Also test a full death channel before the lethal hit. HP must remain 18 and no partial damage may be staged. Retry after restoring capacity and observe the lethal transition once.

## 5. Production, selection and scheduling

### Deterministic dispatcher

Give each logical producer a reusable bounded `Outbox<E>`. The engine supplies the expected producers for a specific `Step`. Within a type and step, merge by `(system_order, partition_index, local_sequence)`. Assign logical partitions by input range so changing worker count preserves order.

- Validate the step, expected producer set, unique keys, all registrations and the combined pending capacity per type before moving any payload. Use checked totals. Scope the expected keys by type when one system writes more than one topic.
- On a missing, duplicate, unexpected, stale or oversized batch, return the error with all boxes intact. Leave existing pending records untouched. On success append after existing staged records, empty the boxes for reuse and let the engine commit separately.
- Use the same merge path with one worker and several. The bus never waits for a job. An input adapter chooses which tick admits external completions and records their admitted order when reproducibility matters.

### Local synchronous signals

Implement `dispatcher::Signal<E>` separately from gameplay publication. Support scoped connection tokens, explicit disconnect and one-shot listeners. Invoke in registration order. A disconnect before a listener's turn skips it. A listener added during emission first runs on the next emission. Reject reentrant emission of the same signal.

Release internal borrows before calling user code. A dropped token disconnects safely after signal teardown. Remove one-shot listeners before invocation. Clear the emitting guard even when a listener unwinds. UI capture and bubbling stay in the UI tree. Synchronous listeners cannot cancel gameplay facts.

### Filters and middleware

`filter` operates after commitment on a single subscriber's borrowed iterator. Support arbitrary predicates, step ranges and target extraction with full generation-aware handles. Rejected records count as inspected for that reader. Taking the first match leaves all subsequent records unread. Other readers see the full history. Report lag before filtering. Add a target index only if a benchmark justifies it and prove that its order and eviction match scanning.

`middleware` operates before staging through an explicit `PublishPipeline<E>`. Apply ordered read-only checks to `&E`. Stop at the first rejection and return the original value, rule identifier and reason. If approved, call the typed publisher once and propagate its errors unchanged. An empty pipeline is equivalent to direct publication. Rule rejections have their own counters. No checks run under a mutable registry borrow inside the bus. Games needing a mandatory rule expose only the guarded publishing path to their systems.

### Tick scheduler

Use a bounded `TickScheduler<C>` for commands owned by one consumer. A scheduled respawn becomes a gameplay command. Only successful gameplay can emit `Respawned`.

| Operation | Contract |
| --- | --- |
| `schedule_at(due_tick, command)` | Require a tick later than the last processed tick, if any. Return a handle tied to this scheduler, slot and generation. Return the command on failure |
| `schedule_after(delay, command)` | Require an initialized current tick and positive delay. Use checked tick addition |
| `cancel(handle)` | Return the still-pending command once. A stale, fired, already-cancelled or foreign handle cannot affect a replacement |
| `advance_to(tick)` | Reject backward movement. Equal ticks deliver nothing new. Return every due command through this tick in `(due_tick, insertion_sequence)` order |

Use a bounded indexed heap or ordered map plus a slot table. Release cancelled entries promptly. Repeated schedule/cancel cycles must stay bounded. Preflight insertion and handle counters before mutating. Never wrap a generation into a valid stale handle. Transfer due commands to the caller in an owned batch or a preflighted output buffer so an early iterator drop cannot silently consume them. Pause by leaving simulation time unchanged. Teardown drops remaining commands once. Checkpoint logical deadlines and tie-break order. Rebuild handles on restore.

### Diagnostics

Provide per-type accepted, rejected, pending, high-water, committed, retained and eviction counts. Count unregistered attempts at bus level. Include current step and sequence bounds. Report misses to the reader when discovered. An eviction alone does not establish a missed read. Use checked or saturating diagnostic counters with documented behavior.

Supply an opt-in bounded inspector using independent subscriptions. Select type, step range and producer when explicit provenance exists. Mark unknown provenance as unknown. Report inspector overflow and reader lag distinctly. Default to metadata only. Require an explicit formatter for payload previews and cap preview bytes safely. No formatting, string allocation or callback on the default publish path. The inspector must never hold back eviction or move a game's cursor.

## 6. Interchangeable event stores, snapshots and replays

### What a player can save

| Item | What it preserves | How to load it |
| --- | --- | --- |
| Live channel | A bounded window of recently committed events | Read with a subscription in the current world |
| Event stream | An immutable starting state and every confirmed input batch in order | Open the stream and read a chosen revision range |
| Snapshot | World state at one completed revision, including pending scheduled work | Load that exact checkpoint, or find the nearest compatible one before a target |
| Replay | The starting state and a fixed prefix of the input stream | Play from the start or seek using an eligible snapshot |
| Portable save | An independent snapshot file or a complete replay file | Open without the original process, database or live subscriptions |

The bus handles transient fan-out without serialization, file access or store calls. The game recorder selects admitted external facts such as input edges, network updates and asset completions. Encode them with stable game-owned schema identifiers and versions. Regenerate derived damage, death and presentation during replay. Recording these outcomes as additional inputs would apply them twice.

### Choose the backend once

| Adapter | Construction | Lifetime | Required behavior |
| --- | --- | --- | --- |
| `InMemoryEventStore` | `InMemoryEventStore::new(limits)` | One instance | Bounded collections, staged atomic changes and no database dependency. Explicit portable exports survive exit |
| `SqliteEventStore` | `SqliteEventStore::open(path, mode, limits)` | Local database file across processes | Transactional events, snapshots and saved replays. Reopen records without rebuilding live channels |

Both implement the same object-safe capabilities. Combine `StreamReader` and `StreamAppender` in `EventStore`, exact and nearest checkpoint operations in `SnapshotStore`, and named replay operations in `ReplayStore`. Compose these with atomic import in `RecordingStore`. The startup factory returns `Result<Box<dyn RecordingStore>, StoreError>`. Use generics with `?Sized` or object-safe methods for narrow consumers. The runner only needs reads. A `RecordingStore` instance owns one consistent view of the journal and its saves.

Expose `StoreConfig::Memory` and `StoreConfig::Sqlite { path, mode }`. Resolve configuration once during setup. If SQLite is selected without the feature, return `BackendUnavailable`. Opening a missing existing save, a corrupt database or an unsupported version must produce an explicit error. Require explicit `CreateNew` or `OpenExisting` mode. Creation must reject an occupied destination. Opening must never silently start an empty game. Use the same game loop and public errors with either backend. Put no SQL, backend matching or feature switches in gameplay.

Swapping implementations means opening a different store through the same interface. To carry progress across, export and import the selected replay and checkpoints explicitly. Keep the live game bound to its current store until validation and reconstruction succeed. No automatic fallback to memory after a storage failure.

### Stream and save contracts

- `StreamId` is a caller-supplied stable timeline ID. `StreamHeader` fixes the game and rules version, tick rate, initial state schema and bytes, deterministic configuration and RNG seed or full RNG state. Each stream has a distinct identity. Create it explicitly before recording. Revision 0 denotes that initial state.
- `Revision(u64)` counts committed **batches**. Offset 0 advances the head to 1. Each `TickBatch` stores its tick and an ordered sequence of `StoredEvent` values. Each value carries a phase, stable schema ID, nonzero version and owned bytes. The first tick is supplied by the game. Subsequent ticks must be consecutive, including an empty batch when no input occurs. Keep phase order and preserve admission order within equal phases. The live bus may skip ticks.
- Share validation and logical quotas across adapters. Bound stream, batch, event, snapshot and replay counts, individual payload size, total bytes, page size and archive size. Count initial images and empty batches. Check arithmetic before allocating or mutating. Charge logical data consistently, independent of physical SQL overhead. Expose one owned page type and a continuation offset for bounded reads. Never expose a database cursor or an internal vector.

| Operation | Same contract for memory and SQLite |
| --- | --- |
| `create_stream(id, header)` | Atomically create an empty timeline with an immutable header. Reject duplicate IDs. A failed create consumes no capacity |
| `header(id)` and `head(id)` | Return the original header and current exclusive revision respectively. A missing stream returns `StreamNotFound` |
| `append(id, expected, batch)` | Require `expected == head`. Check tick order, metadata and limits. Commit the entire batch and advance the head by one |
| `read_range(id, from, to)` | Return ordered pages over `[from, to)`. Require `from <= to <= head`. Equal bounds yield nothing. Keep the end fixed while later appends arrive |
| `save_snapshot(snapshot)` | Validate stream, prefix, revision, tick, version and quotas. Commit the new snapshot and any retention eviction together |
| `load_snapshot(id, revision)` | Return the exact checkpoint. A missing or evicted checkpoint returns `SnapshotNotFound` |
| `latest_at_or_before(id, target)` | Return the newest eligible checkpoint or no candidate. Never cross streams or exceed the requested revision |
| `save_replay(replay_id, id, target)` | Store a unique immutable reference to a confirmed prefix `[0, target)` with its header identity and checksum. Allow revision 0. Reject duplicates and targets past the head |
| `load_replay(replay_id)` | Resolve the saved header, stream and fixed target. Return a read-only replay view with bounded reads. Missing IDs return `ReplayNotFound` |
| `import_snapshot` and `import_replay` | Validate complete portable data, identity and capacity before making any imported data visible. Reject conflicts without replacing a user's saves |

Specify the stream, snapshot and replay contracts as executable examples by E17 and extend them to SQLite by E22. Implement atomic installation of validated records in each adapter as part of those contracts. E24–E25 connect the portable file decoders to those operations. Use the same driver for both adapters. The following pseudocode fixes the expected revision arithmetic. Each operation propagates errors.

```text
create_stream(run, initial_hp_30)
append(run, 0, hit_at_120_for_12)          => 1
save_snapshot(capture(run, 1))             => S1
append(run, 1, hit_at_121_for_25)          => 2
save_replay(first_two_ticks, run, 2)
append(run, 2, stale_contact_at_122)       => 3
load_snapshot(run, 1)                      => HP 18
load_replay(first_two_ticks).target        => 2
play(first_two_ticks, starting_at = S1)    => HP 0, one simulated death
head(run)                                  => 3
```

In this example, create the stream first and advance the game driver once per batch before capturing its state. Keep the saved header and original offset for exact reconstruction. Saving a replay freezes its target. It can share an immutable stream prefix in the store because that history is append-only. Later appends and snapshot eviction must never shorten, extend or invalidate it. If an adapter later supports pruning, it must preserve referenced prefixes. Never include a process pointer, Rust `TypeId`, debug string or database row address in the serialized identity.

### Atomicity and recovery

1. **Record.** Freeze admitted inputs for a tick. Preflight critical resources. Simulate in a recoverable working state. Append at the known revision before exposing irreversible effects. On a definite rejection restore the prior confirmed state, discard speculative outputs and return the original batch with a typed reason. Report expected and actual revisions on conflict. Never silently change a retry's expected revision.
2. **Commit.** A successful append includes the batch, ordered records, counters, prefix checksum and new head. Checkpoint saving is a separate operation. If it fails, keep the already committed tick and the previous valid checkpoint. Reconstruct the missing suffix from the journal.
3. **Reconcile.** When a commit result is uncertain, return `CommitUnknown` with operation identity. Hold new input and effects. Reopen and compare the saved record at the intended offset or save ID with the attempted contents. If identical, recover from that commit. If definitely absent and the precondition still holds, allow a retry. Otherwise surface a conflict. Never replay a side effect to guess whether an operation succeeded.
4. **Read.** Distinguish invalid requests, conflicts, capacity, missing data, lock contention, I/O failure, incompatible versions and corruption. Include stream or save ID and offset where available. A missing interior batch is corruption. Keep payloads out of default error messages. No operation may quietly truncate a read, reset an existing database or substitute an empty world.

### SQLite implementation

Keep SQL and migrations in `store/sqlite/`. Use a local file and parameterized statements. Check application identity and schema version before changing an existing database. Create schema v1 transactionally. Support ordered migrations with rollback on failure. Reject a newer or unrelated database without modifying its contents. Keep database schema, portable file format and game payload versions independent.

| Relation | Key and invariant |
| --- | --- |
| `streams` | `stream_id` with immutable header, exclusive head, last tick, prefix checksum and usage totals |
| `batches` | Unique `(stream_id, offset)` and `(stream_id, tick)`. Store one ordered, length-delimited batch with record count, checksum and prefix checksum, including empty batches |
| `snapshots` | Unique `(stream_id, revision)` with tick, prefix identity, state version, serialized state and checksum. Index for nearest-at-or-before lookup |
| `replays` | Unique `replay_id` with owning stream, frozen target revision and prefix identity. It must remain valid after checkpoint eviction |

Enable foreign keys on every connection. Verify WAL mode and `synchronous=FULL` for the local persistent profile. Use a bounded busy timeout. Perform revision and quota checks, inserts, retention changes and affected counter updates inside the same write transaction. Acquire the write transaction before reading the expected head, for example with `BEGIN IMMEDIATE`. Surface exhausted contention as `Busy`. Confirm a write only after commit succeeds. Store unsigned IDs and ordered counters without narrowing, for example as fixed-width big-endian blobs with length checks. Test ordering across the signed boundary.

Use a consistent read transaction or immutable pinned prefix for export. Close reads promptly and avoid holding a database write lock during simulation, callbacks or user file selection. Verify recovery by reopening real temporary database files in a fresh process. Force termination before commit and after commit but before the caller acknowledges it. Reopen to either the entire prior or entire committed operation, according to the controlled interruption point. Never delete or copy active SQLite sidecar files as a save mechanism.

Implementation references include SQLite's [transaction modes](https://www.sqlite.org/lang_transaction.html), [synchronous settings](https://www.sqlite.org/pragma.html#pragma_synchronous) and [storage classes and ordering](https://www.sqlite.org/datatype3.html#sort_order).

### Snapshot capture and restoration

Capture only after the tick was confirmed, staging is empty and simulation readers have drained. A snapshot carries `stream_id`, exclusive `revision > 0`, `last_tick`, game and state versions, a checksum of the exact input prefix and the owned state image. Verify the prefix exists and `last_tick` matches offset `revision - 1`. Include entity generations, RNG state, pending input where relevant, scheduled commands, logical ordering counters, tick and phase configuration and per-type trace counts. Keep runtime borrows, bus tokens, UI connections and raw subscription handles out of the image.

Accept increasing snapshot revisions per stream. Reject duplicate, older or oversized writes before eviction. At capacity retire the oldest snapshot on that stream only. Exact loading never silently substitutes a different checkpoint. Automatic seeking may skip an unsupported checkpoint schema and try an earlier compatible checkpoint or the initial state. Report this fallback. Corrupt state, a wrong timeline, incompatible rules or inconsistent tick metadata must fail explicitly.

Decode and validate into a fresh private world. Restore the logical clock and deadlines, rebuild handles and readers, and resume with the following tick. Only swap the active world after success. A standalone snapshot file can start a new timeline by using the restored state as its revision-0 header with the original tick as the time origin. Attaching that checkpoint at its original revision requires an existing matching stream prefix. A standalone checkpoint cannot recover earlier input history.

### Portable snapshot and replay files

Ship the same import and export code for both stores, including builds without SQLite. Expose `save_snapshot_to`, `load_snapshot_from`, `save_replay_to` and `load_replay_from` over standard Rust readers and writers, plus path helpers for safe file replacement. Keep I/O functions separate from database operations. Loading a file returns a validated value or a bounded staged reader. Playing it, restoring it and importing it are explicit actions.

| File | Version 1 contents | Load behavior |
| --- | --- | --- |
| `.vonksnap` | One complete checkpoint, game and schema identifiers, logical clock, stream identity, source revision, prefix checksum and state bytes | Restore privately or attach to a matching history. Permit a new timeline from that state |
| `.vonkreplay` | Saved replay ID, header with initial state, frozen target, all batches in `[0, target)` including empty ticks and an optional eligible snapshot | Play without the source database. Import to a new stream atomically, retaining order, versions and replay ID |

1. **Encode deterministically.** Document a v1 binary layout and check in golden fixtures. Use distinct magic bytes for each file kind, a format version, fixed-width little-endian lengths and integers, and bounded length-prefixed sections. Use the canonical stream and batch encoding defined in E14 for both adapters. Define a running CRC-32C over the canonical header and each length-delimited batch in order. Store the prefix value at each revision. Protect file metadata and contents with an overall CRC-32C trailer for accidental corruption detection. The checksum provides no authenticity guarantee.
2. **Save consistently.** Pin the chosen revision once. Stream batches in bounded pages. Include no machine-specific paths, database handles or wall-clock timestamps. For path saves write a unique temporary sibling, flush and sync it, then use an atomic replacement supported by the target platform. Sync directory metadata where supported. Preserve an existing save on any failure before replacement. Report uncertain completion after replacement and verify the resulting file before retrying. Clean up owned temporary files.
3. **Load defensively.** Check magic, kind, file version, lengths, quotas, checksums, game compatibility, stream identity, contiguous offsets, event order, exact batch count and optional checkpoint linkage. Reject truncation, trailing bytes, unknown required versions, overflow and impossible sizes before allocation or publication. Bound memory by page and record limits, using a staged temporary file when needed. Test a valid empty replay.
4. **Import atomically.** Stage the validated records before mutating the destination. Commit the header, batches, optional checkpoint and replay descriptor together using an in-memory staged swap or one SQLite transaction. Reject stream or save ID collisions. Importing a separate checkpoint after a replay requires a matching prefix and the same snapshot retention rules. Keep the existing world and all existing saves on rejection.
5. **Prove portability.** Export both files from each adapter. Import into fresh stores of both kinds. Compare canonical decoded records, saved targets, restored state and replay traces. Use a replay without an embedded checkpoint when testing separate checkpoint import. Also test a replay with an embedded checkpoint after the source has been removed.

### Replay and rollback algorithm

1. **Fix the target.** For a saved replay, use its frozen target or an earlier requested seek position. For direct stream replay, select an exclusive target at or below its current head. Reject out-of-range requests before changing any active world. Revision 0 returns the initial state.
2. **Restore privately.** Use a fresh game driver, fresh bus and newly installed readers. Start at the most recent compatible snapshot at or below the target, or the initial state with revision 0. Restore logical scheduler state and counters. Never reuse old bus identity.
3. **Run the suffix.** Read `[snapshot_revision, target_revision)`. Decode each event with the game adapter and check its version. Advance the same deterministic phases as live play for every tick, including empty ticks. Report stream, offset and record index for decode errors. Keep the source stream read-only. Suppress external effects and recording during reconstruction.
4. **Compare.** Check state and the simulation trace keyed by stable event type, tick, phase, per-type sequence and canonical payload. Normalize fresh-bus sequences using the saved per-type prefix counts. Compare each type's order independently. Exclude runtime identity, wall time and worker completion order. Surface the first difference. A failed replay leaves the active world untouched.
5. **Confirm or correct.** Keep speculative effects in a bounded buffer keyed by tick and logical occurrence. Confirmation releases each occurrence once in deterministic order. Repeating confirmation is harmless. Reject a rewind across confirmed ticks. On correction discard speculative effects after the last valid tick and re-simulate corrected input from the confirmed prefix. Append only confirmed input to the authoritative stream. No historical batch is rewritten. On effect-buffer exhaustion return the rejected occurrence before advancing confirmation. Preserve earlier pending effects and surface the failure to the simulation.

The game supplies the decoder, tick driver, state codec, canonical trace and effect sink. Capture the initial state in the stream header so a saved replay starts without external session data. Pass the execution mode explicitly to the driver so tests can prove that replay never records its own inputs or releases effects. The crate coordinates stream traversal, snapshot selection, errors and replay mode. Reconstructed presentation reads current state. Simulation history must never trigger real audio, achievements or network writes during replay.

### Exact reconstruction fixture

| Batch offset | Tick | Stored inputs | Head after append | Derived result |
| --- | --- | --- | --- | --- |
| 0 | 120 | Hit for 12 | 1 | HP 18. Save snapshot S1 |
| 1 | 121 | Hit for 25 | 2 | HP 0. One death |
| 2 | 122 | Stale contact | 3 | HP 0. No second death |
| 3 | 123 | Empty | 4 | Timers advance. No extra damage |

Full replay reads `[0, 4)`. Restoring S1 reads `[1, 4)` and starts at tick 121. Restoring S1 to revision 1 reads nothing. Compare the complete state and the corresponding suffix of the live trace in each run. Include a scheduled command created before S1 and due on tick 123 to prove the empty tick and scheduler state survive restoration.

Run a separate prediction branch from S1 before tick 121 is confirmed. Predict a lethal hit, then correct it to a hit for 5. The corrected world ends at 13 HP. Confirm twice. Expect zero death effects, zero death rewards and exactly one effect for the corrected hit. The authoritative stream contains only the corrected input for that tick.

### Restart and transfer acceptance test

Run this sequence with identical driver code against both implementations.

1. Play ticks 120–123, save S1 at revision 1 and save replay R4 at revision 4. Export S1 and R4 to separate files. Append a fifth empty tick to the original stream. R4 must still end at tick 123.
2. Drop every handle. For SQLite, start a separate executable process, reopen the database, assert head 5, load S1 and R4 by ID and restore tick 120 at 18 HP. Confirm R4 plays only ticks 120–123. For memory, create a fresh empty store and recover from the files.
3. Import R4 without an embedded snapshot, then S1, into an empty destination. Assert head 4. Full replay and replay from S1 both end at 0 HP with one simulated death, the scheduled command observed once and no external effects. Reopening the destination database must give the same result.
4. Load S1 alone without a journal, start a new timeline, apply the corrected hit for 5 and verify 13 HP. Reject an attempt to attach S1 to an unrelated stream. Truncate each file in turn and prove the failed load leaves the current world and previous saves usable.

## 7. Implementation backlog

Each row is a checkpoint. Start with the specified red test and split the remaining behaviors into small red–green–refactor cycles. Keep unit tests next to private logic and integration tests under `crates/vonk-event/tests/`. Test public behavior through the same API used by a game. The contracts in sections 3–6 are acceptance criteria for their owning tasks.

### Milestone A — First playable bus

| ID | Depends on | First failing test | Implement and prove before closing |
| --- | --- | --- | --- |
| E01 | — | `steps_order_by_tick_then_phase` | Migrate or scaffold `vonk-event` and verify Cargo resolves one `vonk_event` library. Preserve existing workspace callers and checkpoints. Add typed step and sequence values, event bounds and the first small passing test. Capture the two-hit scenario as the integration target |
| E02 | E01 | `full_queue_returns_original_non_clone_value` | Implement bounded pending FIFO, concrete storage, limits, preflight and ring reuse. Verify zero limits, pending larger than history, checked overflow, FIFO wraparound, eviction and single destruction |
| E03 | E02 | `dropping_a_partial_read_preserves_the_suffix` | Implement independent cursor ownership and borrowed reads. Verify both starts, empty reads, exact lag, recovery, early exit and no bus retention after teardown |
| E04 | E03 | `invalid_step_keeps_both_topics_pending` | Build identity, registry, typed views, direct API and two-pass commit. Verify duplicate registration, unknown type, wrong bus, zero readers, empty step, exhausted second channel and a successful retry. Pass the section 3 doctest |
| E05 | E04 | `two_hits_one_death_across_render_schedules` | Build the headless fixture and example. Verify the section 4 trace, overflow preflight, input press/release, catch-up, pause, independent UI and scene replacement |
| E06 | E04 | `eviction_does_not_imply_reader_loss` | Implement statistics and a seeded independent reference model. Compare observable outcomes after every generated operation and retain failing seeds |
| E07 | E04 | `steady_state_transport_reuses_capacity` | Prove bounded storage over repeated wraparound. Build the baseline benchmark harness, separate setup costs and add a reproducible allocation measurement |
| E08 | E05, E06, E07 | `public_example_matches_headless_trace` | Verify the public API from a downstream-style integration test. Document delivery, phase boundaries, memory limits, ownership and recovery. Record the playable trace and baseline. Continue to milestone B |

### Milestone B — Delivery policies and scheduled work

| ID | Depends on | First failing test | Implement and prove before closing |
| --- | --- | --- | --- |
| E09 | E08 | `shuffled_producers_yield_the_same_trace` | Implement reusable outboxes and deterministic merge. Vary worker counts and completion order. Verify existing pending order, missing and duplicate keys, wrong step and all-or-nothing capacity failure across two types |
| E10 | E08 | `disconnect_before_turn_skips_listener` | Add synchronous signals and scoped tokens. Verify registration order, one-shot, listener addition during emission, reentrancy, unwinding and safe token drop after teardown |
| E11 | E08 | `filtered_read_advances_only_the_scanning_reader` | Add iterator filters. Verify no matches, first match, early drop, lag, phase bounds and recycled entity generation. Preserve unrelated consumers |
| E12 | E08 | `first_denial_returns_payload_without_staging` | Add ordered middleware and typed denial. Verify skip of later checks, successful single admission, empty pipeline equivalence, full channel and separate rejection counts |
| E13 | E08 | `cancelled_handle_cannot_cancel_reused_slot` | Implement a tick scheduler. Verify tie order, tick jumps, pause, invalid time, foreign handles, checked overflow, full capacity, teardown and repeated cancellation without growth |

### Milestone C — Recorded history and reconstruction

| ID | Depends on | First failing test | Implement and prove before closing |
| --- | --- | --- | --- |
| E14 | E08 | `revision_counts_batches_including_empty_ticks` | Implement stream headers, explicit creation, tick and phase validation, canonical records, prefix checksums and bounded range arithmetic. Verify equal facts, missing ticks, invalid versions, reversed ranges and exhaustion |
| E15 | E14 | `competing_appends_at_one_revision_have_one_winner` | Define read and append ports, shared errors, adapter test factory and `InMemoryEventStore` with preflighted batch installation. Verify stale expected revision, retry conflict, isolated streams, ordered pagination, rejected payload ownership and exact limits with no partial writes |
| E16 | E15 | `snapshot_selection_never_crosses_target_or_stream` | Implement in-memory snapshot save, exact load, nearest selection and standalone restoration. Validate prefix, tick and version. Verify quotas, eviction, stale writes, compatibility fallback, corrupt state and unchanged state on rejection |
| E17 | E13, E16 | `replay_from_s1_matches_full_replay_suffix` | Implement named replay save/load, frozen targets, atomic installation of validated saves, the shared `RecordingStore` interface, memory factory, driver and runner. Append after a save, evict S1 and verify the replay is unchanged. Exercise revision 0, exact checkpoint, empty tick with due work, unsupported inputs, corrupt decoding, read failure, target beyond head, fresh identity and suppressed effects |
| E18 | E17 | `corrected_prediction_never_emits_a_death_reward` | Add bounded effect buffering, confirmation and rollback. Verify repeated confirmation, capacity failure, invalid rewind, changed input, no ghost effects and no duplicate recording |

### Milestone D — Integrated memory baseline

| ID | Depends on | First failing test | Implement and prove before closing |
| --- | --- | --- | --- |
| E19 | E06, E09, E11, E12 | `inspector_overflow_does_not_change_game_reads` | Implement the independent inspector, explicit provenance, selection, bounded previews and counters. Verify opt-in formatting, lag versus overflow, unknown source and no default-path observation cost |
| E20 | E09–E13, E18, E19 | `live_replay_and_restored_runs_agree` | Build `examples/record_replay.rs` and integration tests. Run section 6 across frame schedules and producer orders. Inject append failure before confirmation, then recover without double effects. Verify scheduler, filters, middleware and optional inspection together |
| E21 | E20 | `documented_public_examples_compile_and_run` | Establish the memory-only baseline. Compile public examples, verify crate rename and migration notes, and check storage-free live delivery. Keep valid results from earlier work. Continue to E22–E27 |

### Milestone E — Durable storage and portable saves

| ID | Depends on | First failing test | Implement and prove before closing |
| --- | --- | --- | --- |
| E22 | E17 | `reopen_preserves_batches_snapshots_and_named_replays` | Add the `sqlite` feature, schema, versioned migrations and `SqliteEventStore`. Wire the factory and run the complete shared contract suite against a real file. Verify unsigned boundaries, transactional quotas and stable ordered pages |
| E23 | E22 | `interrupted_commit_never_exposes_a_partial_tick` | Use a child process with deterministic interruption points. Test reopen before and after commit, uncertain acknowledgment, rollback, competing writers, busy timeout, failed snapshot eviction, migration failure, unrelated databases and unsupported schema versions |
| E24 | E17 | `portable_replay_plays_after_original_store_is_gone` | Implement v1 encoding, bounded readers, golden files, exact snapshot restore, header-only replay and replay with and without a checkpoint. Verify wrong kind, accidental corruption, oversize declarations, incompatible game data and decoding errors |
| E25 | E24 | `failed_export_preserves_the_previous_save` | Implement safe path saves, standalone snapshot branching and atomic imports. Test short writes, sync and rename failures, truncated files, stale prefixes, ID collisions, rollback during import and temporary cleanup |
| E26 | E21, E23, E25 | `memory_and_sqlite_exchange_both_save_kinds` | Run the restart and transfer scenario in section 6. Exercise all four backend pairs with one driver, check canonical bytes, later appends and checkpoint eviction, and add `examples/save_load.rs` |
| E27 | E26 | `selected_backend_runs_the_same_public_game_loop` | Run a downstream consumer with each configuration, including disabled-feature failure. Complete CI, measurements, documentation, examples and the entire release checklist. Record actual results and remaining limitations |

**Parallel work.** E05–E07 are independent after E04. After E08 start E09–E14 where isolated. Keep dispatcher implementations in separate files. E15 and E16 can progress while delivery work continues. E19 can overlap replay work once its own dependencies pass. After E17, the SQLite path E22–E23 and the file path E24–E25 can run alongside E18–E21. E26 integrates all three paths. E27 is the final release gate.

## 8. Regression and verification strategy

### Keep these exact regressions

| Setup and action | Expected observation |
| --- | --- |
| Stage X, subscribe at `Now`, read, then commit | Empty before commit. X once afterward |
| Commit X, then subscribe at each start point | `Now` sees nothing. `Oldest` sees X |
| Two readers of a non-`Clone` payload, one drains twice | Both observe the same payload. Second drain is empty |
| Commit A, B, C and consume only A | Next read yields B, C |
| History 3, commit A through E one at a time | A cursor at 0 repeatedly reports 2 missed. Recovery to `Oldest` skips 2 then reads C, D, E. Recovery to `Now` on a second cursor at 0 skips 5 |
| Pending limit 2, attempt A, B, C | Return C intact. Commit exposes A, B |
| Publish equal payloads twice | Every active reader sees two distinct consecutive sequences |
| Two pending types, then duplicate or reverse the step | Neither becomes visible. A later valid commit exposes both exactly once |
| Second channel's exclusive tail would overflow | First channel stays untouched. Preserve both batches and the previous step |
| Track drops on rejection, eviction and teardown | Each owned value drops exactly once, including a rejected value disposed of by its producer |
| Old subscription used on a replacement bus with no matching channel | Return `WrongBus` before type lookup |
| Same expected revision and two candidate writes | First valid write advances once. Second returns the original batch and a conflict |
| A later live commit evicts a recorded fact | Store reads still return the complete original input prefix |
| Failure during restore or replay | Active world, confirmed effects and recorded stream remain unchanged |
| A tick contains no recorded events | Scheduled work still runs and the stream advances one revision |

### Storage compatibility matrix

| Writer | Reader | Required route |
| --- | --- | --- |
| Memory | Fresh memory | Export both files, destroy the original store, load and import into a new instance |
| Memory | SQLite | Import into a new database, close it and load again in another process |
| SQLite | Memory | Export, remove access to the original database and play from portable files with the SQLite feature disabled |
| SQLite | SQLite | Reopen the original database by ID. Separately import both files into a second database and verify the same frozen replay |

Use one parameterized suite for creation, append, conflict, page boundaries, empty ticks, quotas, snapshot retention, exact load, named replay save/load, atomic import and error classification. Run the same seeded operation sequences with equal logical limits. Compare returned values, errors, byte-for-byte exports for equivalent inputs, snapshot choices, final state and per-type traces. Only lifecycle, durability and genuine backend I/O errors may differ. Run SQLite-specific migration, contention and restart tests separately.

Exercise failure cases with explicit barriers and fault injection. Kill only the test-owned child process. Use a fresh temporary directory per test. Verify an interrupted transaction never yields a partially visible tick or replay. Simulate a full disk or failing writer, a corrupt database, a failed database open, an archive with a valid outer checksum and an invalid inner prefix, and a replay with a missing interior batch. Assert no accidental overwrite, no partial import and no fallback to empty memory.

### Independent models and test organization

- Build the live reference model with append-only vectors, explicit retention floors and simple reader positions. Generate reproducible sequences of register, publish, subscribe, commit, partial read, recovery, reader drop and world replacement. Compare errors, data, sequences, counters and cursor movement after each operation. Print seed and minimal failing operation prefix.
- Compare the scheduler with a sorted list of active commands. Generate cancellations, invalid handles, collisions on due tick and long pauses. Compare stream operations against a vector of immutable batches per stream. Inject failures at append, read, decode and snapshot boundaries using small test adapters.
- Add compile-fail rustdoc examples for publication while an event reference is still used, cloning a subscription and passing a subscription to a mismatched typed reader. Include matching successful examples so accidental unrelated compile errors are visible.
- Keep shared test builders in `tests/support/mod.rs`. Use separate integration targets such as `live_delivery`, `headless`, `dispatch`, `scheduling`, `store_contract`, `reconstruction`, `sqlite_recovery`, `portable_saves`, `backend_parity` and `diagnostics`. Make fixtures deterministic. Use fake ticks, explicit seeds and logical producer keys. No sleeps, network services or real presentation devices.
- Use the repository's existing coverage tooling when available. Map every public success, error and recovery branch to a test. Investigate uncovered behavior and report actual coverage or the reason it could not be measured.

During development, use focused commands such as the ones below once the named targets exist. Match actual test names and check that each filter executes the intended tests.

```sh
cargo test -p vonk-event --lib full_queue_returns_original_non_clone_value
cargo test -p vonk-event --test live_delivery
cargo test -p vonk-event --no-default-features --test store_contract
cargo test -p vonk-event --features sqlite --test store_contract
cargo test -p vonk-event --features sqlite --test sqlite_recovery
cargo test -p vonk-event --no-default-features --test portable_saves
cargo test -p vonk-event --features sqlite --test backend_parity
cargo test -p vonk-event --test reconstruction
cargo test -p vonk-event --doc
```

## 9. Performance, documentation and release

### Measure before optimizing

| Workload | Measurements and interpretation |
| --- | --- |
| Live delivery | Cross 0, 1, 1,000 and 10,000 events per batch with 0, 1, 8 and 32 readers. Include small inline and large payloads, saturated history and many idle topics |
| Capacity and ownership | Benchmark rejection separately. Force repeated wraparound and confirm reserved storage plateaus after warm-up |
| Dispatch and policies | Compare single and multiple producers, empty and populated pipelines, sparse and dense filters, and inspection enabled versus disabled |
| Time and history | Measure scheduler insertion, cancellation and draining, append and range reads, snapshot size, full replay and restoration from a late checkpoint |
| Persistent I/O | Compare memory and SQLite separately. Measure durable append latency, lock waits, reopen, indexed snapshot selection, read throughput, on-disk growth and journal overhead |
| Portable saves | Record snapshot and replay bytes, save/load throughput, seek latency and maximum working memory over small and long sessions. Separate file sync from encode and decode time |

Use a plain typed vector plus cursors as the live baseline. Record hardware, compiler, profile, sample count, payload sizes, capacities, seeds, time per publish, commit time, complete fan-out time, p95 batch latency, allocation counts and peak retained memory. Reserve enough space for each throughput run. Include a representative game workload before proposing a frame-time budget.

Target **zero transport allocations after registration and reservation** for in-capacity inline publication, commit and ordinary borrowed reads. Measure in an isolated harness with warm-up. Exclude event construction, payload destructors, consumer work, recording, formatting and optional adapters. Verify memory plateaus separately from allocation counts. Investigate regressions against E07 and document trade-offs. Do not invent timing thresholds.

### Required deliverables

- `crates/vonk-event/Cargo.toml`, all 15 implemented modules, `src/lib.rs` and `src/prelude.rs`, with workspace registration and updated callers.
- Unit, integration, model, contract and documentation tests, three runnable examples (`headless`, `record_replay`, `save_load`) and reproducible benchmark targets under `benches/`.
- `crates/vonk-event/README.md` with a minimal setup, game-loop usage, API guarantees, context ownership, overflow and lag recovery, command scheduling, backend configuration and limits, durability, recording and replay, rollback, migration guidance and commands for users.
- A versioned SQLite schema, migration tests and a file-format specification with valid and invalid fixtures. Document reopening, crash recovery, exact snapshot loading, replay seeking and a complete memory-to-SQLite transfer with its reverse.
- Rustdoc for public operations, ownership, errors, ordering, complexity and any panic conditions. Include a short guide to implementing a new store adapter and running the contract tests.
- A benchmark report with environment and reproducible commands, plus a current checkpoint log. Follow existing project paths for CI and reports. Remove obsolete event infrastructure only after migrating callers and confirming the replacement.

### Final checks

Run from the workspace root. Follow any additional repository checks. If the workspace has mutually exclusive features, run its supported feature matrix and document the exact coverage. Ensure the crate works independently of unrelated workspace features.

```sh
cargo fmt --all -- --check
cargo check -p vonk-event --no-default-features
cargo test -p vonk-event --no-default-features
cargo clippy -p vonk-event --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc -p vonk-event --no-deps --all-features
cargo test --workspace --all-features
cargo run -p vonk-event --example headless
cargo run -p vonk-event --example record_replay
cargo run -p vonk-event --no-default-features --example save_load -- memory
cargo run -p vonk-event --features sqlite --example save_load -- sqlite
cargo bench -p vonk-event --all-features
```

Confirm the workspace test run included doctests and the named integration suites. Run missing targets explicitly. Inspect the final diff for unrelated edits, obsolete imports, placeholder implementations, ignored regressions and accidental dependencies. Verify all three examples assert their expected state and trace and exit unsuccessfully on mismatch. The `save_load` example must create its own temporary directory and verify both file kinds without touching existing user saves. Confirm the all-features run includes SQLite recovery and backend parity tests. Mark the SQLite-only test targets with the corresponding Cargo feature requirement. Use separate CI jobs for the memory-only and SQLite builds.

### Definition of done

- [ ] E01–E27 have acceptance evidence. Every module has behavior exercised through its intended boundary.
- [ ] Cargo resolves `vonk-event`, public imports compile, and the workspace has no stale references to the migrated crate.
- [ ] Independent readers, bounded retention, every failure path and game-loop ordering satisfy the regressions.
- [ ] Worker order and frame cadence preserve logical results. Live play, full replay and snapshot restoration agree.
- [ ] Both adapters pass the same contract suite. Backend selection changes setup only. Missing SQLite support and failed opens produce explicit errors.
- [ ] A separate process restores committed events, snapshots and named replays after restart. Interruption and conflict tests show no partial writes.
- [ ] Snapshots and replays save, load and transfer across all four backend pairings. A saved replay keeps its original endpoint. Corrupt or incompatible files leave the active game and previous saves intact.
- [ ] The corrected prediction produces 13 HP and no death effect or reward. Repeated confirmation produces no duplicate effect.
- [ ] Required checks, examples, documentation and measurements are complete. Any unavailable check is identified as unresolved.
- [ ] The checkpoint log matches the final tree. No task is marked complete using unverified evidence.

End with a concise report of completed IDs, changed paths, actual checks and results, measured performance, breaking changes and unresolved blockers. If anything remains, name the exact next test or dependency needed to resume.
