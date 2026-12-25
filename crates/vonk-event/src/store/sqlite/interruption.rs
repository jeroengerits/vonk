use super::*;
use crate::{
    replay::{ReplayReader, ReplayStore},
    snapshot::{Snapshot, SnapshotReader},
    store::InMemoryEventStore,
};
use std::process::Command;

const CHILD: &str = "VONK_REPLAY_CHILD";
const BARRIER: &str = "VONK_REPLAY_BARRIER";

pub(super) fn stop_at(store: &SqliteEventStore, phase: &str) {
    if std::env::var_os(CHILD).as_deref() == Some(store.path.as_os_str())
        && std::env::var(BARRIER).as_deref() == Ok(phase)
    {
        store.db.cache_flush().unwrap();
        // Exit without unwinding so SQLite cannot roll back or checkpoint on drop.
        std::process::exit(42);
    }
}

#[test]
fn append_barriers_preserve_the_revision_and_input_together() {
    use crate::replay::{AppendStatus, reconcile_append};
    let id = StreamId(12);
    let limits = Limits {
        batches: 1,
        events: 2,
        ..Limits::default()
    };
    let input = TickBatch {
        tick: 120,
        events: [12, 25]
            .map(|damage| StoredEvent {
                phase: 10,
                schema: 1,
                version: 1,
                payload: vec![damage],
            })
            .into(),
    };
    if let Some(path) = std::env::var_os(CHILD) {
        let mut store = SqliteEventStore::open(path, OpenMode::OpenExisting, limits).unwrap();
        store.append(id, Revision(0), input).unwrap();
        panic!("child acknowledged the append");
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("append.db");
    let mut store = SqliteEventStore::open(&path, OpenMode::CreateNew, limits).unwrap();
    let header = StreamHeader {
        game: 7,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: 1,
        config: vec![],
        initial: vec![30],
    };
    store.create_stream(id, header.clone()).unwrap();
    drop(store);
    for (phase, expected) in [
        ("before", AppendStatus::Retry(Revision(0))),
        ("after", AppendStatus::Committed(Revision(1))),
    ] {
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::sqlite::interruption::append_barriers_preserve_the_revision_and_input_together"])
            .env(CHILD, &path)
            .env(BARRIER, phase)
            .status().unwrap();
        assert_eq!(status.code(), Some(42));
        let recovered = SqliteEventStore::open(&path, OpenMode::OpenExisting, limits).unwrap();
        assert_eq!(
            reconcile_append(&recovered, id, Revision(0), &input),
            Ok(expected)
        );
        let (head, prefix) = match expected {
            AppendStatus::Retry(at) => (at, header.prefix()),
            AppendStatus::Committed(at) => (at, input.prefix(header.prefix())),
        };
        assert_eq!(recovered.head(id), Ok(head));
        assert_eq!(recovered.prefix(id, head), Ok(prefix));
    }
}

#[test]
fn interrupted_import_exposes_all_or_none_of_the_replay() {
    let id = StreamId(u64::MAX);
    let limits = Limits {
        streams: 1,
        batches: 1,
        replays: 1,
        snapshots: 1,
        ..Limits::default()
    };
    let header = StreamHeader {
        game: 7,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: 1,
        config: vec![],
        initial: vec![30],
    };
    let mut source = InMemoryEventStore::new(limits);
    source.create_stream(id, header.clone()).unwrap();
    let batch = TickBatch {
        tick: 120,
        events: vec![],
    };
    source.append(id, Revision(0), batch.clone()).unwrap();
    source.save_replay(5, id, Revision(1)).unwrap();
    let replay = source.load_replay(5).unwrap();
    let snapshot = Snapshot::capture(&source, id, Revision(1), 1, vec![18]).unwrap();

    if let Some(path) = std::env::var_os(CHILD) {
        let mut dest = SqliteEventStore::open(path, OpenMode::OpenExisting, limits).unwrap();
        dest.import_replay(&source, &replay, Some(&snapshot))
            .unwrap();
        panic!("child acknowledged the import");
    }

    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    drop(SqliteEventStore::open(&path, OpenMode::CreateNew, limits).unwrap());
    for barrier in ["before", "after"] {
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "store::sqlite::interruption::interrupted_import_exposes_all_or_none_of_the_replay",
            ])
            .env(CHILD, &path)
            .env(BARRIER, barrier)
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(42),
            "missed {barrier} commit barrier"
        );
        let dest = SqliteEventStore::open(&path, OpenMode::OpenExisting, limits).unwrap();
        if barrier == "before" {
            assert_eq!(dest.head(id), Err(StoreError::StreamNotFound(id)));
            assert_eq!(dest.load_replay(5), Err(StoreError::ReplayNotFound(5)));
        } else {
            assert_eq!(dest.header(id), Ok(header.clone()));
            assert_eq!(dest.head(id), Ok(Revision(1)));
            assert_eq!(
                dest.read_range(id, Revision(0), Revision(1))
                    .unwrap()
                    .batches,
                std::slice::from_ref(&batch)
            );
            assert_eq!(dest.load_snapshot(id, Revision(1)), Ok(snapshot.clone()));
            assert_eq!(dest.load_replay(5), Ok(replay.clone()));
        }
    }
}
