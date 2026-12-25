use std::{
    fs,
    io::{self, Write},
};
use vonk_event::{
    replay::{Replay, ReplayReader, ReplayStore, portable::*},
    snapshot::{Snapshot, SnapshotReader, portable::*},
    store::{InMemoryEventStore, RecordingStore},
    stream::*,
};

#[path = "support/game.rs"]
pub mod game;

const ID: StreamId = StreamId(17);
const IMAGE: &[u8] = include_bytes!("fixtures/v1.vonksnap");
const EMPTY: &[u8] = include_bytes!("fixtures/empty.vonkreplay");
const REPLAY: &[u8] = include_bytes!("fixtures/v1.vonkreplay");
const EMBEDDED: &[u8] = include_bytes!("fixtures/embedded.vonkreplay");

fn compatible(h: &StreamHeader) -> bool {
    (h.game, h.rules, h.tick_rate, h.state_version) == (42, 2, 60, 1)
}

fn header() -> StreamHeader {
    StreamHeader {
        game: 42,
        rules: 2,
        tick_rate: 60,
        state_version: 1,
        seed: 99,
        config: b"abc".to_vec(),
        initial: vec![30],
    }
}

fn batch(tick: u64, damage: Option<u8>) -> TickBatch {
    TickBatch {
        tick,
        events: damage
            .into_iter()
            .map(|n| StoredEvent {
                phase: 3,
                schema: 7,
                version: 1,
                payload: vec![n],
            })
            .collect(),
    }
}

fn recording() -> (InMemoryEventStore, Replay, Snapshot) {
    let mut store = InMemoryEventStore::new(Limits {
        page: 1,
        ..Limits::default()
    });
    store.create_stream(ID, header()).unwrap();
    store.append(ID, Revision(0), batch(120, Some(12))).unwrap();
    let image = Snapshot::capture(&store, ID, Revision(1), 1, vec![18]).unwrap();
    store.append(ID, Revision(1), batch(121, Some(25))).unwrap();
    store.append(ID, Revision(2), batch(122, None)).unwrap();
    store.save_replay(23, ID, Revision(3)).unwrap();
    store.append(ID, Revision(3), batch(123, None)).unwrap();
    let replay = store.load_replay(23).unwrap();
    (store, replay, image)
}

#[test]
fn golden_files_freeze_header_batches_and_checkpoint() {
    let (store, replay, image) = recording();
    let mut bytes = vec![];
    save_snapshot_to(&store, &image, &mut bytes).unwrap();
    assert_eq!(bytes, IMAGE);
    assert_eq!(
        load_snapshot_from(IMAGE, Limits::default(), compatible),
        Ok(image.clone())
    );
    for (checkpoint, expected) in [(None, REPLAY), (Some(&image), EMBEDDED)] {
        bytes.clear();
        save_replay_to(&store, &replay, checkpoint, &mut bytes).unwrap();
        assert_eq!(bytes, expected);
    }
}

#[test]
fn portable_replay_plays_after_original_store_is_gone() {
    let mut bytes = vec![];
    let (replay, image) = {
        let (store, replay, image) = recording();
        save_replay_to(&store, &replay, Some(&image), &mut bytes).unwrap();
        (replay, image)
    };
    let file = load_replay_from(
        bytes.as_slice(),
        Limits {
            page: 1,
            ..Limits::default()
        },
        compatible,
    )
    .unwrap();
    assert_eq!(file.descriptor(), &replay);
    assert_eq!(file.embedded_snapshot(), Some(&image));
    assert_eq!(file.load_snapshot(ID, Revision(1)), Ok(image.clone()));
    assert_eq!(file.latest_at_or_before(ID, Revision(0)), Ok(None));
    assert_eq!(
        file.latest_at_or_before(ID, Revision(3)),
        Ok(Some(image.clone()))
    );
    assert_eq!(file.head(ID), Ok(Revision(3)));
    assert_eq!(
        file.head(StreamId(18)),
        Err(StoreError::StreamNotFound(StreamId(18)))
    );
    assert!(file.read_range(ID, Revision(0), Revision(4)).is_err());
    assert!(file.prefix(ID, Revision(4)).is_err());
    for (mut hp, mut offset) in [(30u8, Revision(0)), (image.state[0], image.revision)] {
        let mut ticks = vec![];
        loop {
            let page = replay.read_range(&file, offset, replay.target).unwrap();
            assert_eq!(page.batches.len(), 1);
            let b = &page.batches[0];
            ticks.push(b.tick);
            for event in &b.events {
                hp = hp.saturating_sub(event.payload[0]);
            }
            let Some(next) = page.next else { break };
            offset = next;
        }
        assert_eq!(hp, 0);
        assert_eq!(ticks.last(), Some(&122));
    }
}

#[test]
fn header_only_replay_has_no_phantom_tick() {
    let mut store = InMemoryEventStore::new(Limits::default());
    store.create_stream(ID, header()).unwrap();
    store.save_replay(23, ID, Revision(0)).unwrap();
    let mut bytes = vec![];
    let replay = store.load_replay(23).unwrap();
    save_replay_to(&store, &replay, None, &mut bytes).unwrap();
    assert_eq!(bytes, EMPTY);
    let file = load_replay_from(EMPTY, Limits::default(), compatible).unwrap();
    assert_eq!(file.descriptor(), &replay);
    assert_eq!(file.embedded_snapshot(), None);
    assert_eq!(
        file.read_range(ID, Revision(0), Revision(0)),
        Ok(Page {
            batches: vec![],
            next: None
        })
    );
}

#[test]
fn rejects_damage_wrong_kind_unknown_versions_and_incompatible_images() {
    let l = Limits::default();
    assert!(load_snapshot_from(REPLAY, l, compatible).is_err());
    assert_eq!(
        load_replay_from(IMAGE, l, compatible).unwrap_err(),
        StoreError::Incompatible
    );
    assert_eq!(
        load_snapshot_from(IMAGE, l, |_| false),
        Err(StoreError::Incompatible)
    );
    assert!(matches!(
        load_replay_from(EMBEDDED, l, |h| h.initial == [30]),
        Err(StoreError::Incompatible)
    ));
    assert!(
        load_snapshot_from(
            &include_bytes!("fixtures/bad-crc.vonksnap")[..],
            l,
            compatible
        )
        .is_err()
    );
    for (bad, offset) in [
        (&include_bytes!("fixtures/missing.vonkreplay")[..], 1),
        (&include_bytes!("fixtures/bad-prefix.vonkreplay")[..], 0),
    ] {
        assert_eq!(
            load_replay_from(bad, l, compatible).unwrap_err(),
            StoreError::CorruptBatch(ID, Revision(offset))
        );
    }
    for (file, replay) in [(IMAGE, false), (EMBEDDED, true)] {
        let rejected = |data: &[u8]| {
            if replay {
                load_replay_from(data, l, compatible).is_err()
            } else {
                load_snapshot_from(data, l, compatible).is_err()
            }
        };
        for i in 0..file.len() {
            assert!(rejected(&file[..i]), "truncated at {i}");
            let mut damaged = file.to_vec();
            damaged[i] ^= 0x80;
            assert!(rejected(&damaged), "changed byte {i}");
        }
        assert!(rejected(&[file, &[0]].concat()));
    }
}

#[test]
fn quotas_bound_declared_and_aggregate_sizes() {
    let exact = Limits {
        streams: 1,
        batches: 3,
        events: 2,
        snapshots: 1,
        replays: 1,
        payload: 3,
        bytes: 48 + 28 + 47 + 47 + 24 + 80,
        page: 1,
        archive: EMBEDDED.len(),
    };
    load_replay_from(EMBEDDED, exact, compatible).unwrap();
    for small in [
        Limits {
            streams: 0,
            ..exact
        },
        Limits {
            batches: 2,
            ..exact
        },
        Limits { events: 1, ..exact },
        Limits {
            snapshots: 0,
            ..exact
        },
        Limits {
            replays: 0,
            ..exact
        },
        Limits {
            payload: 2,
            ..exact
        },
        Limits {
            bytes: exact.bytes - 1,
            ..exact
        },
        Limits { page: 0, ..exact },
        Limits {
            archive: EMBEDDED.len() - 1,
            ..exact
        },
    ] {
        assert!(
            matches!(
                load_replay_from(EMBEDDED, small, compatible),
                Err(StoreError::Capacity)
            ),
            "{small:?}"
        );
    }
    for start in [26, 38, 106] {
        let mut bytes = REPLAY[..start].to_vec();
        bytes.extend(u64::MAX.to_le_bytes());
        assert!(matches!(
            load_replay_from(bytes.as_slice(), exact, compatible),
            Err(StoreError::Capacity)
        ));
    }
    let mut huge = IMAGE[..10].to_vec();
    huge.extend(u64::MAX.to_le_bytes());
    assert_eq!(
        load_snapshot_from(huge.as_slice(), exact, compatible),
        Err(StoreError::Capacity)
    );
}

#[test]
fn failed_export_preserves_the_previous_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    let (store, mut replay, mut image) = recording();
    save_snapshot_path(&store, &image, &path).unwrap();
    assert_eq!(
        load_snapshot_path(&path, Limits::default(), compatible),
        Ok(image.clone())
    );
    replay.prefix ^= 1;
    assert_eq!(
        save_replay_path(&store, &replay, None, &path),
        Err(StoreError::Corrupt)
    );
    assert_eq!(fs::read(&path).unwrap(), IMAGE);
    replay.prefix ^= 1;
    save_replay_path(&store, &replay, Some(&image), &path).unwrap();
    let loaded = load_replay_path(&path, Limits::default(), compatible).unwrap();
    assert_eq!(loaded.descriptor(), &replay);
    image.state[0] = 0;
    assert_eq!(
        save_snapshot_path(&store, &image, &path),
        Err(StoreError::Corrupt)
    );
    assert_eq!(fs::read(&path).unwrap(), EMBEDDED);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn short_writes_full_disk_and_failed_flush_propagate() {
    struct Sink {
        bytes: Vec<u8>,
        limit: usize,
        fail_flush: bool,
    }
    impl Write for Sink {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            let n = 3.min(self.limit - self.bytes.len()).min(data.len());
            self.bytes.extend_from_slice(&data[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            if self.fail_flush {
                Err(io::Error::other("disk full"))
            } else {
                Ok(())
            }
        }
    }
    let (store, replay, image) = recording();
    let mut sink = Sink {
        bytes: vec![],
        limit: REPLAY.len(),
        fail_flush: false,
    };
    save_replay_to(&store, &replay, None, &mut sink).unwrap();
    assert_eq!(sink.bytes, REPLAY);
    sink.bytes.clear();
    sink.limit -= 1;
    assert_eq!(
        save_replay_to(&store, &replay, None, &mut sink),
        Err(StoreError::Io(io::ErrorKind::WriteZero))
    );
    sink.bytes.clear();
    sink.fail_flush = true;
    assert_eq!(
        save_snapshot_to(&store, &image, &mut sink),
        Err(StoreError::Io(io::ErrorKind::Other))
    );
}

#[test]
fn eof_check_retries_an_interrupted_read() {
    struct Interrupted<'a>(&'a [u8], bool);
    impl io::Read for Interrupted<'_> {
        fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
            if self.0.is_empty() && !self.1 {
                self.1 = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.0.read(data)
        }
    }
    let image =
        load_snapshot_from(Interrupted(IMAGE, false), Limits::default(), compatible).unwrap();
    assert_eq!(image.last_tick, 120);
}

#[test]
fn imports_are_atomic_and_a_standalone_checkpoint_can_branch() {
    let l = Limits::default();
    let image = load_snapshot_from(IMAGE, l, compatible).unwrap();
    let mut dest = InMemoryEventStore::new(l);
    let branch = StreamId(18);
    dest.create_stream(branch, image.branch()).unwrap();
    dest.append(branch, Revision(0), batch(image.last_tick + 1, Some(5)))
        .unwrap();
    let correction = dest.read_range(branch, Revision(0), Revision(1)).unwrap();
    assert_eq!(
        dest.header(branch).unwrap().initial[0] - correction.batches[0].events[0].payload[0],
        13
    );
    assert!(dest.import_snapshot(image.clone()).is_err());
    let file = load_replay_from(REPLAY, l, compatible).unwrap();
    dest.import_replay(&file, file.descriptor(), None).unwrap();
    assert_eq!(dest.latest_at_or_before(ID, Revision(3)), Ok(None));
    dest.import_snapshot(image.clone()).unwrap();
    assert!(dest.import_snapshot(image.clone()).is_err());
    assert_eq!(
        dest.import_replay(&file, file.descriptor(), None),
        Err(StoreError::Duplicate)
    );
    assert_eq!(dest.load_snapshot(ID, Revision(1)), Ok(image.clone()));
    assert_eq!(dest.head(branch), Ok(Revision(1)));
    let mut collision = InMemoryEventStore::new(l);
    collision.create_stream(branch, header()).unwrap();
    collision.save_replay(23, branch, Revision(0)).unwrap();
    assert_eq!(
        collision.import_replay(&file, file.descriptor(), None),
        Err(StoreError::Duplicate)
    );
    assert_eq!(collision.head(ID), Err(StoreError::StreamNotFound(ID)));
    assert_eq!(collision.load_replay(23).unwrap().stream_id, branch);
    let file = load_replay_from(EMBEDDED, l, compatible).unwrap();
    let mut full = InMemoryEventStore::new(Limits { snapshots: 0, ..l });
    assert_eq!(
        full.import_replay(&file, file.descriptor(), file.embedded_snapshot()),
        Err(StoreError::Capacity)
    );
    assert_eq!(full.head(ID), Err(StoreError::StreamNotFound(ID)));
    assert_eq!(full.load_replay(23), Err(StoreError::ReplayNotFound(23)));
    let mut different = InMemoryEventStore::new(l);
    different.create_stream(ID, header()).unwrap();
    different
        .append(ID, Revision(0), batch(120, Some(1)))
        .unwrap();
    assert_eq!(different.import_snapshot(image), Err(StoreError::Corrupt));
    assert_eq!(different.latest_at_or_before(ID, Revision(1)), Ok(None));
}

#[test]
fn long_sessions_support_random_seek_after_the_input_is_dropped() {
    let l = Limits {
        page: 7,
        ..Limits::default()
    };
    let file = {
        let mut store = InMemoryEventStore::new(l);
        store.create_stream(ID, header()).unwrap();
        for i in 0..6000 {
            store.append(ID, Revision(i), batch(120 + i, None)).unwrap();
        }
        store.save_replay(23, ID, Revision(6000)).unwrap();
        let mut data = vec![];
        save_replay_to(&store, &store.load_replay(23).unwrap(), None, &mut data).unwrap();
        load_replay_from(data.as_slice(), l, compatible).unwrap()
    };
    for i in [5999, 0, 4095, 5459, 7] {
        let page = file.read_range(ID, Revision(i), Revision(6000)).unwrap();
        assert_eq!(page.batches[0], batch(120 + i, None));
        assert_eq!(page.batches.len(), 7.min(6000 - i) as usize);
        assert_eq!(page.next, (i + 7 < 6000).then_some(Revision(i + 7)));
    }
}

#[test]
fn correctly_checksummed_impossible_or_unlinked_checkpoints_fail() {
    let l = Limits::default();
    for data in [
        &include_bytes!("fixtures/wrong-stream.vonkreplay")[..],
        &include_bytes!("fixtures/stale.vonkreplay")[..],
        &include_bytes!("fixtures/future.vonkreplay")[..],
    ] {
        assert!(load_replay_from(data, l, compatible).is_err());
    }
    let impossible = &include_bytes!("fixtures/impossible.vonksnap")[..];
    assert_eq!(
        load_snapshot_from(impossible, l, compatible),
        Err(StoreError::Corrupt)
    );
}

#[test]
fn directory_syntax_cannot_replace_a_regular_save() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _, image) = recording();
    let path = dir.path().join("slot");
    fs::write(&path, b"old").unwrap();
    for bad in [path.join(""), path.join(".")] {
        assert!(save_snapshot_path(&store, &image, &bad).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }
}

#[test]
fn runner_restores_exact_image_and_reports_bad_game_payloads() {
    use vonk_event::replay::{DriverError, GameDriver, ReplayError, ReplayRunner};
    let l = Limits {
        page: 1,
        ..Limits::default()
    };
    let accepts = |h: &StreamHeader| game::Game::restore(h, None).is_ok();
    let mut snapshot = vec![];
    let mut archive = vec![];
    let final_image = {
        let mut store = InMemoryEventStore::new(l);
        let state = game::record(&mut store).unwrap();
        let image = store.load_snapshot(game::ID, Revision(1)).unwrap();
        save_snapshot_to(&store, &image, &mut snapshot).unwrap();
        save_replay_to(
            &store,
            &store.load_replay(game::SAVE).unwrap(),
            Some(&image),
            &mut archive,
        )
        .unwrap();
        state.image()
    };
    let image = load_snapshot_from(snapshot.as_slice(), l, accepts).unwrap();
    let restored = game::Game::restore(&image.branch(), Some(&image)).unwrap();
    assert_eq!(restored.hp, 18);
    let file = load_replay_from(archive.as_slice(), l, accepts).unwrap();
    let exact =
        ReplayRunner::play::<game::Game>(&file, file.descriptor(), Some(Revision(1))).unwrap();
    assert_eq!(exact.game.image(), restored.image());
    assert!(exact.game.trace.is_empty());
    let suffix = ReplayRunner::play::<game::Game>(&file, file.descriptor(), None).unwrap();
    assert_eq!(suffix.from, Revision(1));
    assert_eq!(suffix.game.image(), final_image);
    assert!(suffix.game.effects.is_empty());
    let full = ReplayRunner::from_start::<game::Game>(&file, file.descriptor()).unwrap();
    assert_eq!(full.game.image(), final_image);
    let mut bad = InMemoryEventStore::new(l);
    bad.create_stream(game::ID, game::header()).unwrap();
    bad.append(game::ID, Revision(0), batch(120, Some(12)))
        .unwrap();
    bad.save_replay(game::SAVE, game::ID, Revision(1)).unwrap();
    archive.clear();
    save_replay_to(
        &bad,
        &bad.load_replay(game::SAVE).unwrap(),
        None,
        &mut archive,
    )
    .unwrap();
    let file = load_replay_from(archive.as_slice(), l, accepts).unwrap();
    assert!(matches!(
        ReplayRunner::from_start::<game::Game>(&file, file.descriptor()),
        Err(ReplayError::Driver {
            id: game::ID,
            offset: Revision(0),
            reason: DriverError::Decode { index: 0 }
        })
    ));
}

#[cfg(feature = "sqlite")]
#[test]
fn path_exports_use_the_active_store_database_path() {
    use vonk_event::store::{OpenMode, SqliteEventStore};
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("game.db");
    let mut store = SqliteEventStore::open(&db, OpenMode::CreateNew, Limits::default()).unwrap();
    game::record(&mut store).unwrap();
    let image = store.load_snapshot(game::ID, Revision(1)).unwrap();
    let replay = store.load_replay(game::SAVE).unwrap();
    for name in ["game.db", "game.db-wal", "game.db-shm", "game.db-journal"] {
        let path = dir.path().join(name);
        assert!(matches!(
            save_snapshot_path(&store, &image, &path),
            Err(StoreError::Invalid(_))
        ));
        assert!(matches!(
            save_replay_path(&store, &replay, None, &path),
            Err(StoreError::Invalid(_))
        ));
    }
    assert_eq!(store.load_replay(game::SAVE), Ok(replay));
}
