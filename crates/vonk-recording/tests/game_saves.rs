use vonk_recording::{
    replay::{ReplayReader, ReplayStore, portable::*},
    snapshot::{SnapshotReader, portable::*},
    store::InMemoryEventStore,
    stream::*,
};

#[path = "support/game.rs"]
pub mod game;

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

#[test]
fn runner_restores_exact_image_and_reports_bad_game_payloads() {
    use vonk_recording::replay::{DriverError, GameDriver, ReplayError, ReplayRunner};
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
    use vonk_recording::store::{OpenMode, SqliteEventStore};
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
