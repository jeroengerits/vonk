use vonk_event::trace::first_difference;
use vonk_recording::{replay::*, snapshot::*, store::*, stream::*};
const ID: StreamId = StreamId(17);
#[path = "support/damage.rs"]
mod damage;
use damage::Counter;

#[test]
fn memory_backend_starts_without_a_database_or_a_stream() {
    let mut store = open_store(StoreConfig::Memory, Limits::default()).unwrap();
    assert_eq!(store.database_path(), None);
    assert!(store.head(damage::ID).is_err());
    store.create_stream(damage::ID, damage::header()).unwrap();
    assert_eq!(store.head(damage::ID), Ok(damage::ZERO));
}

#[cfg(feature = "sqlite")]
#[test]
fn a_new_database_cannot_be_created_twice() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let mut store = SqliteEventStore::open(&path, OpenMode::CreateNew, Limits::default()).unwrap();
    store.create_stream(damage::ID, damage::header()).unwrap();
    drop(store);
    assert!(matches!(
        SqliteEventStore::open(&path, OpenMode::CreateNew, Limits::default()),
        Err(StoreError::Duplicate)
    ));
    let restored =
        SqliteEventStore::open(&path, OpenMode::OpenExisting, Limits::default()).unwrap();
    assert_eq!(restored.header(damage::ID).unwrap(), damage::header());
}

#[test]
fn snapshot_import_requires_the_confirmed_prefix() {
    use damage::{END, ID, ZERO};
    let source = damage::recorded();
    let image = source.load_snapshot(ID, END).unwrap();
    let mut missing = InMemoryEventStore::new(Limits::default());
    assert!(missing.import_snapshot(image.clone()).is_err());
    let mut target = damage::written();
    assert_eq!(target.latest_at_or_before(ID, END).unwrap(), None);
    target.import_snapshot(image.clone()).unwrap();
    assert_eq!(target.latest_at_or_before(ID, ZERO).unwrap(), None);
    assert_eq!(
        target.latest_at_or_before(ID, END).unwrap(),
        Some(image.clone())
    );
    assert_eq!(target.load_snapshot(ID, END).unwrap(), image);
    assert_eq!(target.head(ID).unwrap(), END);
}

#[test]
fn one_event_stream_preserves_framing_and_named_prefix() {
    use damage::{END, ID, ZERO};
    let limits = Limits::default();
    let mut s = InMemoryEventStore::new(limits);
    assert!(s.head(ID).is_err());
    let h = damage::header();
    let header = h.encode();
    assert_eq!(h.validate(&limits).unwrap(), header.len());
    assert_eq!(StreamHeader::decode(&header, &limits).unwrap(), h);
    s.create_stream(ID, h.clone()).unwrap();
    assert_eq!(s.head(ID).unwrap(), ZERO);
    assert_eq!(s.header(ID).unwrap(), h);
    assert_eq!(s.prefix(ID, ZERO).unwrap(), h.prefix());
    let input = damage::batch();
    let bytes = input.encode();
    assert_eq!(input.validate(&limits).unwrap(), bytes.len() + 8);
    assert_eq!(TickBatch::decode(&bytes, &limits).unwrap(), input);
    assert_eq!(ZERO.advance(None, &input).unwrap(), END);
    assert_eq!(s.append(ID, ZERO, input.clone()).unwrap(), END);
    assert_eq!(s.prefix(ID, END).unwrap(), input.prefix(h.prefix()));
    assert_eq!(
        reconcile_append(&s, ID, ZERO, &input),
        Ok(AppendStatus::Committed(END))
    );
    s.save_replay(2, ID, END).unwrap();
    let replay = s.load_replay(2).unwrap();
    assert_eq!(replay.target, END);
    assert_eq!(
        replay.read_range(&s, ZERO, END).unwrap().batches,
        std::slice::from_ref(&input)
    );
    let mut copy = InMemoryEventStore::new(limits);
    copy.import_replay(&s, &replay, None).unwrap();
    assert_eq!(copy.load_replay(2).unwrap(), replay);
    assert_eq!(copy.read_range(ID, ZERO, END).unwrap().batches, [input]);
    assert_eq!(copy.latest_at_or_before(ID, END).unwrap(), None);
}

#[test]
fn portable_files_preserve_the_same_checkpoint_as_the_stream_encoders() {
    use damage::{END, ID};
    use vonk_recording::{replay::portable::*, snapshot::portable::*};
    let mut s = damage::written();
    let limits = s.limits();
    let image = Snapshot::capture(&s, ID, END, 1, vec![1]).unwrap();
    assert_eq!((image.last_tick, image.revision), (1, END));
    assert_eq!(image.branch().initial, [1]);
    assert_eq!(Snapshot::decode(&image.encode(), &limits).unwrap(), image);
    image.validate(&s).unwrap();
    s.save_snapshot(image.clone()).unwrap();
    s.save_replay(1, ID, END).unwrap();
    let replay = s.load_replay(1).unwrap();
    let mut bytes = Vec::new();
    let mut snapshot = Vec::new();
    save_replay_to(&s, &replay, Some(&image), &mut bytes).unwrap();
    save_snapshot_to(&s, &image, &mut snapshot).unwrap();
    let loaded = load_replay_from(bytes.as_slice(), limits, |_| true).unwrap();
    assert_eq!(loaded.descriptor(), &replay);
    assert_eq!(loaded.embedded_snapshot(), Some(&image));
    assert_eq!(
        load_snapshot_from(snapshot.as_slice(), limits, |_| true).unwrap(),
        image
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("replay");
    let save = dir.path().join("snapshot");
    std::fs::write(&file, b"old").unwrap();
    std::fs::write(&save, b"old").unwrap();
    save_replay_path(&s, &replay, Some(&image), &file).unwrap();
    save_snapshot_path(&s, &image, &save).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert_eq!(std::fs::read(&save).unwrap(), snapshot);
    let disk = load_replay_path(&file, limits, |_| true).unwrap();
    assert_eq!(disk.descriptor(), &replay);
    assert_eq!(disk.embedded_snapshot(), Some(&image));
    assert_eq!(load_snapshot_path(&save, limits, |_| true).unwrap(), image);
}

#[test]
fn a_pending_byte_is_either_rewound_or_confirmed_once() {
    let mut effects = EffectBuffer::new(10);
    effects.push(1, 1, 1u8).unwrap();
    assert_eq!(effects.rewind(0), Ok(1));
    assert_eq!(effects.confirm(1).unwrap(), []);
    let mut effects = EffectBuffer::new(10);
    effects.push(1, 1, 1u8).unwrap();
    assert_eq!(effects.confirm(1).unwrap(), [1]);
    assert_eq!(effects.confirm(1).unwrap(), []);
}

#[test]
fn replay_damage_once_from_header_or_checkpoint() {
    use damage::{END, ZERO};
    let store = damage::recorded();
    let header = store.header(damage::ID).unwrap();
    assert!(Counter::supports(1));
    assert!(!Counter::supports(2));
    let mut game = Counter::restore(&header, None).unwrap();
    assert_eq!(game.0, 3);
    let mut input = damage::batch();
    game.tick(&input, ExecutionMode::Replay).unwrap();
    assert_eq!(game.0, 1);
    input.events.clear();
    input.tick += 1;
    game.tick(&input, ExecutionMode::Replay).unwrap();
    assert_eq!(game.0, 1);
    let replay = store.load_replay(1).unwrap();
    let full = ReplayRunner::from_start::<Counter>(&store, &replay).unwrap();
    let play = ReplayRunner::play::<Counter>(&store, &replay, Some(END)).unwrap();
    let seek = ReplayRunner::seek::<Counter>(&store, damage::ID, END).unwrap();
    assert_eq!((full.from, full.game.0), (ZERO, 1));
    assert_eq!((play.from, play.game.0), (END, 1));
    assert_eq!((seek.from, seek.game.0), (END, 1));
    let mut snapshot = store.load_snapshot(damage::ID, END).unwrap();
    assert_eq!(Counter::restore(&header, Some(&snapshot)).unwrap().0, 1);
    snapshot.state_version = 2;
    assert!(matches!(
        Counter::restore(&header, Some(&snapshot)),
        Err(DriverError::Incompatible)
    ));
    let mut invalid = damage::batch();
    invalid.events.push(invalid.events[0].clone());
    invalid.events[1].payload.clear();
    assert_eq!(
        game.tick(&invalid, ExecutionMode::Replay),
        Err(DriverError::Decode { index: 1 })
    );
}
fn journal() -> InMemoryEventStore {
    let mut s = InMemoryEventStore::new(Limits {
        page: 1,
        ..Limits::default()
    });
    s.create_stream(
        ID,
        StreamHeader {
            game: 1,
            rules: 1,
            tick_rate: 60,
            state_version: 1,
            seed: 0,
            config: vec![],
            initial: vec![30],
        },
    )
    .unwrap();
    for (offset, amount) in [12, 25, 0].into_iter().enumerate() {
        s.append(
            ID,
            Revision(offset as u64),
            TickBatch {
                tick: 120 + offset as u64,
                events: vec![StoredEvent {
                    phase: 10,
                    schema: 1,
                    version: 1,
                    payload: vec![amount],
                }],
            },
        )
        .unwrap();
    }
    s.save_replay(5, ID, Revision(2)).unwrap();
    s
}
#[test]
fn memory_journal_preserves_header_and_replay_boundary() {
    let s = journal();
    assert_eq!(s.database_path(), None);
    assert_eq!(s.limits().page, 1);
    let header = s.header(ID).unwrap();
    assert_eq!(header.initial, [30]);
    assert_eq!(s.prefix(ID, Revision(0)).unwrap(), header.prefix());
    assert_eq!(s.head(ID).unwrap(), Revision(3));
    assert_eq!(s.load_replay(5).unwrap().target, Revision(2));
    assert!(s.latest_at_or_before(ID, Revision(2)).unwrap().is_none());
    assert!(Counter::supports(header.state_version));
    assert!(!Counter::supports(2));
    let mut counter = Counter::restore(&header, None).unwrap();
    assert_eq!(counter.0, 30);
    let page = s.read_range(ID, Revision(0), Revision(1)).unwrap();
    counter
        .tick(&page.batches[0], ExecutionMode::Replay)
        .unwrap();
    assert_eq!(counter.0, 18);
}

#[test]
fn replay_from_s1_matches_full_replay_suffix() {
    let mut s = journal();
    let r = s.load_replay(5).unwrap();
    let full = ReplayRunner::play::<Counter>(&s, &r, None).unwrap();
    assert_eq!(full.game.0, 0);
    let one = Snapshot::capture(&s, ID, Revision(1), 1, vec![18]).unwrap();
    s.save_snapshot(one).unwrap();
    let exact = ReplayRunner::play::<Counter>(&s, &r, Some(Revision(1))).unwrap();
    assert_eq!(exact.game.0, 18);
    let future = Snapshot::capture(&s, ID, Revision(2), 99, vec![0]).unwrap();
    s.save_snapshot(future).unwrap();
    let suffix = ReplayRunner::play::<Counter>(&s, &r, None).unwrap();
    assert_eq!(suffix.game.0, full.game.0);
    assert_eq!(suffix.from, Revision(1));
    assert_eq!(suffix.skipped, [Revision(2)]);
    assert!(ReplayRunner::play::<Counter>(&s, &r, Some(Revision(3))).is_err());
    assert_eq!(
        ReplayRunner::seek::<Counter>(&s, ID, Revision(0))
            .unwrap()
            .game
            .0,
        30
    );
}
#[test]
fn incompatible_images_and_bad_input_leave_active_state_alone() {
    let mut s = journal();
    let active = Counter(17);
    let invalid = Snapshot::capture(&s, ID, Revision(1), 1, vec![]).unwrap();
    s.save_snapshot(invalid).unwrap();
    assert!(matches!(
        ReplayRunner::seek::<Counter>(&s, ID, Revision(2)),
        Err(ReplayError::Driver {
            reason: DriverError::InvalidState,
            ..
        })
    ));
    let mut s = journal();
    s.append(
        ID,
        Revision(3),
        TickBatch {
            tick: 123,
            events: vec![StoredEvent {
                phase: 10,
                schema: 1,
                version: 2,
                payload: vec![],
            }],
        },
    )
    .unwrap();
    assert!(matches!(
        ReplayRunner::seek::<Counter>(&s, ID, Revision(4)),
        Err(ReplayError::Driver {
            id: ID,
            offset: Revision(3),
            reason: DriverError::Decode { index: 0 }
        })
    ));
    assert_eq!(active.0, 17);
    assert_eq!(s.head(ID), Ok(Revision(4)));
}
#[path = "support/game.rs"]
pub mod game;
#[test]
fn scheduled_command_and_trace_survive_the_exact_checkpoint() {
    let mut store = InMemoryEventStore::new(Limits {
        page: 1,
        ..Limits::default()
    });
    let live = game::record(&mut store).unwrap();
    assert_eq!(live.hp, 0);
    assert_eq!(live.counts, [2, 1, 1]);
    let replay = store.load_replay(game::SAVE).unwrap();
    let full = ReplayRunner::from_start::<game::Game>(&store, &replay).unwrap();
    assert_eq!(full.from, Revision(0));
    assert_eq!(full.game.image(), live.image());
    assert_eq!(first_difference(&live.trace, &full.game.trace), None);
    assert!(full.game.effects.is_empty());
    let suffix = ReplayRunner::play::<game::Game>(&store, &replay, None).unwrap();
    assert_eq!(suffix.from, Revision(1));
    assert_eq!(suffix.game.image(), live.image());
    assert_eq!(first_difference(&live.trace[1..], &suffix.game.trace), None);
    assert!(suffix.game.effects.is_empty());
    let mut old = live
        .bus
        .subscribe::<game::Damage>(vonk_event::Start::Now)
        .unwrap();
    assert!(matches!(
        suffix.game.bus.read(&mut old),
        Err(vonk_event::ReadError::WrongBus)
    ));
    let mut other = live.trace.clone();
    other.reverse();
    assert_eq!(first_difference(&live.trace, &other).unwrap().index, 0);
    other.swap(2, 3);
    assert_eq!(first_difference(&live.trace, &other), None);
}
#[test]
fn corrected_prediction_never_emits_a_death_reward() {
    let mut store = InMemoryEventStore::new(Limits::default());
    store.create_stream(game::ID, game::header()).unwrap();
    store
        .append(game::ID, Revision(0), game::hit(120, 12))
        .unwrap();
    let one = ReplayRunner::seek::<game::Game>(&store, game::ID, Revision(1))
        .unwrap()
        .game;
    let checkpoint = Snapshot::capture(&store, game::ID, Revision(1), 1, one.image()).unwrap();
    store.save_snapshot(checkpoint.clone()).unwrap();
    let mut pending = EffectBuffer::new(2);
    assert!(pending.confirm(120).unwrap().is_empty());
    let mut predicted = game::Game::restore(&game::header(), Some(&checkpoint)).unwrap();
    predicted
        .tick(&game::hit(121, 25), ExecutionMode::Prediction)
        .unwrap();
    assert_eq!(predicted.counts, [2, 1, 0]);
    for (i, e) in predicted.effects.into_iter().enumerate() {
        pending.push(121, i as u64, e).unwrap();
    }
    assert_eq!(pending.rewind(120), Ok(2));
    let mut corrected = ReplayRunner::seek::<game::Game>(&store, game::ID, Revision(1))
        .unwrap()
        .game;
    let input = game::hit(121, 5);
    corrected.tick(&input, ExecutionMode::Prediction).unwrap();
    for (i, e) in corrected.effects.into_iter().enumerate() {
        pending.push(121, i as u64, e).unwrap();
    }
    store.append(game::ID, Revision(1), input.clone()).unwrap();
    let effects = pending.confirm(121).unwrap();
    assert_eq!(effects.len(), 1);
    assert_eq!(
        (effects[0].topic, corrected.hp, corrected.counts),
        (0, 13, [2, 0, 0])
    );
    assert!(pending.confirm(121).unwrap().is_empty());
    assert!(pending.rewind(120).is_err());
    assert_eq!(
        store
            .read_range(game::ID, Revision(1), Revision(2))
            .unwrap()
            .batches,
        [input]
    );
    assert_eq!(store.head(game::ID), Ok(Revision(2)));
}

#[test]
fn effect_capacity_preserves_earlier_occurrences() {
    let mut b = EffectBuffer::new(3);
    b.push(5, 2, "later").unwrap();
    b.push(4, 1, "first").unwrap();
    assert_eq!(
        b.push(4, 1, "duplicate"),
        Err((EffectError::Duplicate, "duplicate"))
    );
    b.push(5, 1, "earlier").unwrap();
    assert_eq!(b.push(6, 0, "full"), Err((EffectError::Full, "full")));
    assert_eq!(b.confirm(4).unwrap(), ["first"]);
    assert_eq!(b.push(4, 2, "old"), Err((EffectError::Confirmed, "old")));
    assert!(b.confirm(3).is_err());
    assert_eq!(b.confirm(5).unwrap(), ["earlier", "later"]);
}
struct BrokenRead(InMemoryEventStore, fn(&mut Page) -> Result<(), StoreError>);
impl StreamReader for BrokenRead {
    fn limits(&self) -> Limits {
        self.0.limits()
    }
    fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
        self.0.head(id)
    }
    fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
        self.0.header(id)
    }
    fn prefix(&self, id: StreamId, r: Revision) -> Result<u32, StoreError> {
        self.0.prefix(id, r)
    }
    fn read_range(&self, id: StreamId, from: Revision, to: Revision) -> Result<Page, StoreError> {
        let mut page = self.0.read_range(id, from, to)?;
        if from == Revision(1) {
            (self.1)(&mut page)?;
        }
        Ok(page)
    }
}
impl SnapshotReader for BrokenRead {
    fn load_snapshot(&self, id: StreamId, at: Revision) -> Result<Snapshot, StoreError> {
        self.0.load_snapshot(id, at)
    }
    fn latest_at_or_before(
        &self,
        id: StreamId,
        at: Revision,
    ) -> Result<Option<Snapshot>, StoreError> {
        self.0.latest_at_or_before(id, at)
    }
}
#[test]
fn mid_page_failure_propagates_without_installing_a_partial_replay() {
    let s = BrokenRead(journal(), |_| Err(StoreError::Busy));
    let r = s.0.load_replay(5).unwrap();
    assert!(matches!(
        ReplayRunner::play::<Counter>(&s, &r, None),
        Err(ReplayError::Store(StoreError::Busy))
    ));
    let mut dest = InMemoryEventStore::new(s.limits());
    assert_eq!(dest.import_replay(&s, &r, None), Err(StoreError::Busy));
    assert_eq!(dest.head(ID), Err(StoreError::StreamNotFound(ID)));
}
#[test]
fn malformed_pages_cannot_confirm_or_install_a_tick() {
    for edit in [
        |page: &mut Page| {
            page.batches.clear();
            Ok(())
        },
        |page: &mut Page| {
            page.next = Some(Revision(2));
            Ok(())
        },
        |page: &mut Page| {
            page.batches.push(page.batches[0].clone());
            Ok(())
        },
    ] {
        let source = BrokenRead(journal(), edit);
        let input = source
            .0
            .read_range(ID, Revision(1), Revision(2))
            .unwrap()
            .batches
            .remove(0);
        assert_eq!(
            reconcile_append(&source, ID, Revision(1), &input),
            Err(StoreError::CorruptBatch(ID, Revision(1)))
        );
        reject_source(&source);
    }
}

fn reject_source(source: &BrokenRead) {
    let saved = source.0.load_replay(5).unwrap();
    assert!(matches!(
        ReplayRunner::from_start::<Counter>(source, &saved),
        Err(ReplayError::Store(StoreError::CorruptBatch(..)))
    ));
    assert!(
        vonk_recording::replay::portable::save_replay_to(source, &saved, None, std::io::sink())
            .is_err()
    );
    let mut dest = InMemoryEventStore::new(source.limits());
    assert!(dest.import_replay(source, &saved, None).is_err());
    assert_eq!(dest.head(ID), Err(StoreError::StreamNotFound(ID)));
}
#[test]
fn mismatched_prefix_is_rejected_by_all_readers() {
    let source = BrokenRead(journal(), |page| {
        page.batches[0].events[0].payload[0] = 5;
        Ok(())
    });
    reject_source(&source);
    let mut stale = source.0.load_replay(5).unwrap();
    stale.prefix ^= 1;
    assert_eq!(
        stale.read_range(&source, Revision(0), stale.target),
        Err(StoreError::Corrupt)
    );
    assert!(matches!(
        ReplayRunner::play::<Counter>(&source, &stale, None),
        Err(ReplayError::Store(StoreError::Corrupt))
    ));
    let mut dest = InMemoryEventStore::new(source.limits());
    assert_eq!(
        dest.import_replay(&source, &stale, None),
        Err(StoreError::Corrupt)
    );
    assert_eq!(dest.head(ID), Err(StoreError::StreamNotFound(ID)));
}
#[test]
fn uncertain_append_requires_matching_stored_input() {
    let s = journal();
    let input = s
        .read_range(ID, Revision(1), Revision(2))
        .unwrap()
        .batches
        .remove(0);
    assert_eq!(
        reconcile_append(&s, ID, Revision(1), &input),
        Ok(AppendStatus::Committed(Revision(2)))
    );
    assert_eq!(
        reconcile_append(&s, ID, Revision(3), &input),
        Ok(AppendStatus::Retry(Revision(3)))
    );
    assert_eq!(
        reconcile_append(&s, ID, Revision(0), &input),
        Err(StoreError::Conflict {
            id: ID,
            expected: Revision(0),
            actual: Revision(3)
        })
    );
}
#[test]
fn append_failure_keeps_confirmed_state_and_effects_for_retry() {
    let mut active = game::Game::restore(&game::header(), None).unwrap();
    let mut store = InMemoryEventStore::new(Limits::default());
    store.create_stream(game::ID, game::header()).unwrap();
    let first = active
        .confirm(&mut store, Revision(0), game::hit(120, 12))
        .unwrap();
    let prior = active.image();
    let failure = active
        .confirm(&mut store, Revision(0), game::hit(121, 25))
        .unwrap_err();
    assert_eq!(active.image(), prior);
    assert_eq!(active.effects.len(), 1);
    assert_eq!(store.head(game::ID), Ok(first));
    assert!(matches!(failure.reason, StoreError::Conflict { .. }));
    active.confirm(&mut store, first, failure.batch).unwrap();
    assert_eq!(
        (active.hp, active.counts, active.effects.len()),
        (0, [2, 1, 0], 3)
    );
}
