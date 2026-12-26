use vonk_recording::snapshot::*;
use vonk_recording::{store::*, stream::*};

#[cfg(not(feature = "sqlite"))]
#[test]
fn disabled_sqlite_never_creates_a_file_or_falls_back_to_memory() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let config = StoreConfig::Sqlite {
        path: path.clone(),
        mode: OpenMode::CreateNew,
    };
    assert_eq!(
        open_store(config, Limits::default()).err(),
        Some(StoreError::BackendUnavailable)
    );
    assert!(!path.exists());
}

#[test]
fn quota_rejections_preserve_all_other_streams_and_their_budgets() {
    each(
        Limits {
            batches: 2,
            events: 1,
            replays: 1,
            snapshots: 0,
            ..Limits::default()
        },
        |s| {
            let a = StreamId(1);
            let b = StreamId(2);
            s.create_stream(a, header()).unwrap();
            s.create_stream(b, header()).unwrap();
            let input = TickBatch {
                tick: 0,
                events: vec![StoredEvent {
                    phase: 1,
                    schema: 3,
                    version: 1,
                    payload: vec![0],
                }],
            };
            s.append(a, Revision(0), input.clone()).unwrap();
            let err = s.append(b, Revision(0), input.clone()).unwrap_err();
            assert_eq!(err.reason, StoreError::Capacity);
            assert_eq!(err.batch, input);
            s.append(b, Revision(0), tick(0)).unwrap();
            assert_eq!(
                s.append(a, Revision(1), tick(1)).unwrap_err().reason,
                StoreError::Capacity
            );
            let image = Snapshot::capture(s, b, Revision(1), 1, vec![1]).unwrap();
            assert_eq!(s.save_snapshot(image), Err(StoreError::Capacity));
            s.save_replay(1, a, Revision(1)).unwrap();
            assert_eq!(s.save_replay(2, b, Revision(1)), Err(StoreError::Capacity));
            assert_eq!(s.load_replay(1).unwrap().stream_id, a);
            assert_eq!(s.load_replay(2), Err(StoreError::ReplayNotFound(2)));
        },
    );
}

#[test]
fn replay_from_s1_matches_full_replay_suffix() {
    each(
        Limits {
            snapshots: 1,
            ..Limits::default()
        },
        |s| {
            let id = StreamId(0);
            s.create_stream(id, header()).unwrap();
            s.save_replay(0, id, Revision(0)).unwrap();
            s.append(id, Revision(0), tick(120)).unwrap();
            let one = Snapshot::capture(s, id, Revision(1), 1, vec![18]).unwrap();
            s.save_snapshot(one.clone()).unwrap();
            s.append(id, Revision(1), tick(121)).unwrap();
            s.save_replay(2, id, Revision(2)).unwrap();
            assert_eq!(
                s.save_replay(2, id, Revision(1)),
                Err(StoreError::Duplicate)
            );
            assert!(s.save_replay(3, id, Revision(3)).is_err());
            s.append(id, Revision(2), tick(122)).unwrap();
            let r = s.load_replay(2).unwrap();
            assert_eq!(r.target, Revision(2));
            assert_eq!(
                r.read_range(s, one.revision, r.target).unwrap().batches,
                &r.read_range(s, Revision(0), r.target).unwrap().batches[1..]
            );
            assert!(r.read_range(s, Revision(0), Revision(3)).is_err());
            let two = Snapshot::capture(s, id, Revision(2), 1, vec![0]).unwrap();
            s.save_snapshot(two).unwrap();
            assert_eq!(s.load_replay(2).unwrap(), r);
            let mut dest = InMemoryEventStore::new(s.limits());
            dest.import_replay(s, &r, Some(&one)).unwrap();
            assert_eq!(dest.head(id), Ok(r.target));
            assert_eq!(dest.import_replay(s, &r, None), Err(StoreError::Duplicate));
            assert_eq!(dest.load_snapshot(id, one.revision), Ok(one));
            assert_eq!(s.load_replay(0).unwrap().target, Revision(0));
        },
    )
}
#[test]
fn immutable_vector_model() {
    each(
        Limits {
            page: 3,
            ..Limits::default()
        },
        |s| {
            let mut model: [Vec<TickBatch>; 2] = Default::default();
            let ids = [StreamId(1), StreamId(1 << 63)];
            for id in ids {
                s.create_stream(id, header()).unwrap();
            }
            let mut seed = 1009_u64;
            for i in 0..128 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let k = (seed >> 63) as usize;
                let id = ids[k];
                let list = &mut model[k];
                let n = list.len() as u64;
                let mut b = tick((1 << 63) - 2 + n);
                if seed & 4 != 0 {
                    b.events.push(StoredEvent {
                        phase: 1,
                        schema: 3,
                        version: 1,
                        payload: seed.to_le_bytes().to_vec(),
                    });
                }
                let stale = seed & 8 != 0;
                let result = s.append(id, Revision(n + u64::from(stale)), b.clone());
                if stale {
                    assert_eq!(result.unwrap_err().batch, b)
                } else {
                    list.push(b);
                    assert_eq!(result, Ok(Revision(n + 1)))
                }
                let head = list.len() as u64;
                assert_eq!(s.head(id), Ok(Revision(head)), "seed 1009 prefix {i}");
                let from = seed % (head + 1);
                assert_eq!(
                    s.read_range(id, Revision(from), Revision(head))
                        .unwrap()
                        .batches,
                    &list[from as usize..(from + 3).min(head) as usize]
                );
            }
        },
    )
}

#[test]
fn snapshot_selection_never_crosses_target_or_stream() {
    each(
        Limits {
            snapshots: 2,
            ..Limits::default()
        },
        |s| {
            let id = StreamId(11);
            let other = StreamId(12);
            for key in [id, other] {
                s.create_stream(key, header()).unwrap();
                for i in 0..3 {
                    s.append(key, Revision(i), tick(i + 120)).unwrap();
                }
            }
            let capture = |r: u64| Snapshot::capture(s, id, Revision(r), 1, vec![r as u8]).unwrap();
            let (one, two, three) = (capture(1), capture(2), capture(3));
            assert_eq!(one.branch().initial, [1]);
            s.save_snapshot(one.clone()).unwrap();
            s.save_snapshot(two.clone()).unwrap();
            assert_eq!(s.latest_at_or_before(other, Revision(3)).unwrap(), None);
            assert_eq!(
                s.latest_at_or_before(id, Revision(1)).unwrap(),
                Some(one.clone())
            );
            for mut invalid in [three.clone(), three.clone(), three.clone()]
                .into_iter()
                .enumerate()
            {
                match invalid.0 {
                    0 => invalid.1.prefix ^= 1,
                    1 => invalid.1.last_tick += 1,
                    _ => invalid.1.state_version = 0,
                }
                assert!(s.save_snapshot(invalid.1).is_err());
            }
            assert!(s.save_snapshot(one.clone()).is_err());
            assert_eq!(s.load_snapshot(id, Revision(1)), Ok(one));
            s.save_snapshot(three).unwrap();
            assert_eq!(
                s.load_snapshot(id, Revision(1)),
                Err(StoreError::SnapshotNotFound(id, Revision(1)))
            );
            assert_eq!(s.latest_at_or_before(id, Revision(2)), Ok(Some(two)));
        },
    );
}

fn header() -> StreamHeader {
    StreamHeader {
        game: 3,
        rules: 2,
        tick_rate: 60,
        state_version: 1,
        seed: u64::MAX,
        config: vec![0],
        initial: vec![30],
    }
}
fn tick(tick: u64) -> TickBatch {
    TickBatch {
        tick,
        events: vec![],
    }
}
fn each(limits: Limits, mut run: impl FnMut(&mut dyn RecordingStore)) {
    let mut store = open_store(StoreConfig::Memory, limits).unwrap();
    run(store.as_mut());
    #[cfg(feature = "sqlite")]
    {
        let dir = tempfile::TempDir::new().unwrap();
        let config = StoreConfig::Sqlite {
            path: dir.path().join("store.db"),
            mode: OpenMode::CreateNew,
        };
        let mut store = open_store(config, limits).unwrap();
        run(store.as_mut());
    }
}

#[test]
fn import_uses_the_sources_pages_even_when_destination_reads_are_disabled() {
    use vonk_recording::replay::{ReplayReader, ReplayStore};
    let id = StreamId(4);
    let mut source = InMemoryEventStore::new(Limits::default());
    source.create_stream(id, header()).unwrap();
    source.append(id, Revision(0), tick(120)).unwrap();
    source.save_replay(5, id, Revision(1)).unwrap();
    let replay = source.load_replay(5).unwrap();
    each(
        Limits {
            page: 0,
            ..Limits::default()
        },
        |s| {
            s.import_replay(&source, &replay, None).unwrap();
            assert_eq!(s.head(id), Ok(Revision(1)));
            assert!(matches!(
                s.read_range(id, Revision(0), Revision(1)),
                Err(StoreError::Invalid(_))
            ));
        },
    );
}

#[test]
fn import_is_atomic_at_exact_global_limits() {
    let id = StreamId(u64::MAX);
    let mut source = InMemoryEventStore::new(Limits::default());
    source.create_stream(id, header()).unwrap();
    source.append(id, Revision(0), tick(3)).unwrap();
    let image = Snapshot::capture(&source, id, Revision(1), 1, vec![1]).unwrap();
    use vonk_recording::replay::{ReplayReader, ReplayStore};
    source.save_replay(42, id, Revision(1)).unwrap();
    let replay = source.load_replay(42).unwrap();
    let bytes = 2 * header().encode().len() + 24 + image.encode().len() + 28;
    for limit in [bytes - 1, bytes] {
        each(
            Limits {
                bytes: limit,
                ..Limits::default()
            },
            |s| {
                s.create_stream(StreamId(0), header()).unwrap();
                let result = s.import_replay(&source, &replay, Some(&image));
                if limit < bytes {
                    assert_eq!(result, Err(StoreError::Capacity));
                    assert_eq!(s.head(id), Err(StoreError::StreamNotFound(id)));
                    assert_eq!(s.load_replay(42), Err(StoreError::ReplayNotFound(42)));
                    s.import_replay(&source, &replay, None).unwrap();
                } else {
                    result.unwrap();
                    assert_eq!(s.load_snapshot(id, Revision(1)), Ok(image.clone()));
                }
                assert_eq!(s.load_replay(42), Ok(replay.clone()));
                assert_eq!(
                    s.import_replay(&source, &replay, None),
                    Err(StoreError::Duplicate)
                );
            },
        );
    }
}

#[test]
fn competing_appends_at_one_revision_have_one_winner() {
    each(
        Limits {
            page: 1,
            ..Limits::default()
        },
        |s| {
            let id = StreamId(u64::MAX);
            assert_eq!(s.head(id), Err(StoreError::StreamNotFound(id)));
            s.create_stream(id, header()).unwrap();
            assert_eq!(s.create_stream(id, header()), Err(StoreError::Duplicate));
            assert_eq!(s.header(id).unwrap(), header());
            assert_eq!(s.append(id, Revision(0), tick(120)), Ok(Revision(1)));
            let failure = s.append(id, Revision(0), tick(121)).unwrap_err();
            assert_eq!(failure.batch, tick(121));
            assert_eq!(
                failure.reason,
                StoreError::Conflict {
                    id,
                    expected: Revision(0),
                    actual: Revision(1)
                }
            );
            assert!(s.append(id, Revision(1), tick(123)).is_err());
            s.append(id, Revision(1), failure.batch).unwrap();
            let page = s.read_range(id, Revision(0), Revision(2)).unwrap();
            assert_eq!(page.batches, [tick(120)]);
            s.append(id, Revision(2), tick(122)).unwrap();
            let last = s.read_range(id, page.next.unwrap(), Revision(2)).unwrap();
            assert_eq!(
                last,
                Page {
                    batches: vec![tick(121)],
                    next: None
                }
            );
            assert!(
                s.read_range(id, Revision(1), Revision(1))
                    .unwrap()
                    .batches
                    .is_empty()
            );
            assert!(s.read_range(id, Revision(1), Revision(4)).is_err());
        },
    )
}
#[test]
fn exact_charges_and_failed_create_are_atomic() {
    let id = StreamId(0);
    each(
        Limits {
            bytes: 70,
            streams: 1,
            ..Limits::default()
        },
        |s| {
            let mut h = header();
            h.rules = 0;
            assert!(s.create_stream(id, h).is_err());
            s.create_stream(id, header()).unwrap();
            assert_eq!(
                s.create_stream(StreamId(1), header()),
                Err(StoreError::Capacity)
            );
            s.append(id, Revision(0), tick(0)).unwrap();
            assert_eq!(
                s.append(id, Revision(1), tick(1)).unwrap_err().reason,
                StoreError::Capacity
            );
            assert_eq!(s.head(id), Ok(Revision(1)));
        },
    )
}
