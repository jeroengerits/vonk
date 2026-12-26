use vonk_event::trace::first_difference;
use vonk_recording::{replay::*, snapshot::*, store::*, stream::*};
const ID: StreamId = StreamId(17);
struct Counter(u8);
impl GameDriver for Counter {
    fn supports(version: u32) -> bool {
        version == 1
    }
    fn restore(h: &StreamHeader, at: Option<&Snapshot>) -> Result<Self, DriverError> {
        if h.rules != 1 {
            return Err(DriverError::Incompatible);
        }
        match at.map_or(h.initial.as_slice(), |s| &s.state) {
            [hp] => Ok(Self(*hp)),
            _ => Err(DriverError::InvalidState),
        }
    }
    fn tick(&mut self, b: &TickBatch, mode: ExecutionMode) -> Result<(), DriverError> {
        assert_eq!(mode, ExecutionMode::Replay);
        for (i, e) in b.events.iter().enumerate() {
            if e.version != 1 || e.payload.len() != 1 {
                return Err(DriverError::Decode { index: i });
            }
            self.0 = self.0.saturating_sub(e.payload[0]);
        }
        Ok(())
    }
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
