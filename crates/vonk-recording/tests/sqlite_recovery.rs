#![forbid(unsafe_code)]

use rusqlite::Connection;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::TempDir;
use vonk_recording::{snapshot::Snapshot, store::*, stream::*};

const ID: StreamId = StreamId(u64::MAX);
const HIGH: u64 = 1 << 63;

fn header() -> StreamHeader {
    StreamHeader {
        game: HIGH,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: u64::MAX,
        config: vec![0],
        initial: vec![30],
    }
}

fn batch(tick: u64) -> TickBatch {
    TickBatch {
        tick,
        events: vec![StoredEvent {
            phase: 1,
            schema: u64::MAX,
            version: 1,
            payload: vec![1, 2],
        }],
    }
}

fn open(path: &Path, mode: OpenMode) -> Result<Box<dyn RecordingStore>, StoreError> {
    open_store(
        StoreConfig::Sqlite {
            path: path.into(),
            mode,
        },
        Limits::default(),
    )
}

#[test]
fn reopen_preserves_batches_snapshots_and_named_replays() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    assert_eq!(store.database_path(), Some(path.as_path()));
    store.create_stream(ID, header()).unwrap();
    store.append(ID, Revision(0), batch(HIGH - 1)).unwrap();
    let image = Snapshot::capture(&*store, ID, Revision(1), 1, vec![18]).unwrap();
    store.save_snapshot(image.clone()).unwrap();
    store.save_replay(HIGH - 1, ID, Revision(0)).unwrap();
    store.save_replay(HIGH, ID, Revision(1)).unwrap();
    store.save_replay(u64::MAX, ID, Revision(1)).unwrap();
    let replay = store.load_replay(u64::MAX).unwrap();
    store.append(ID, Revision(1), batch(HIGH)).unwrap();
    drop(store);

    let store = open(&path, OpenMode::OpenExisting).unwrap();
    assert_eq!(store.header(ID), Ok(header()));
    assert_eq!(store.head(ID), Ok(Revision(2)));
    assert_eq!(store.load_snapshot(ID, Revision(1)), Ok(image));
    assert_eq!(store.load_replay(u64::MAX), Ok(replay));
    assert_eq!(
        store
            .read_range(ID, Revision(0), Revision(2))
            .unwrap()
            .batches,
        [batch(HIGH - 1), batch(HIGH)]
    );
    let db = Connection::open(path).unwrap();
    assert_eq!(
        db.query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "wal"
    );
    let mut ticks = db
        .prepare("SELECT tick FROM batches ORDER BY tick")
        .unwrap();
    let ordered = ticks
        .query_map([], |row| row.get::<_, [u8; 8]>(0))
        .unwrap()
        .map(|tick| u64::from_be_bytes(tick.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(ordered, [HIGH - 1, HIGH]);
    let mut ids = db
        .prepare("SELECT replay_id FROM replays ORDER BY replay_id")
        .unwrap();
    let ordered = ids
        .query_map([], |row| row.get::<_, [u8; 8]>(0))
        .unwrap()
        .map(|id| u64::from_be_bytes(id.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(ordered, [HIGH - 1, HIGH, u64::MAX]);
}

#[test]
fn explicit_modes_never_reset_existing_files() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    assert_eq!(
        open(&path, OpenMode::OpenExisting).err(),
        Some(StoreError::Io(std::io::ErrorKind::NotFound))
    );
    assert!(!path.exists());
    for bytes in [&b""[..], b"not a database"] {
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(
            open(&path, OpenMode::CreateNew).err(),
            Some(StoreError::Duplicate)
        );
        assert_eq!(
            open(&path, OpenMode::OpenExisting).err(),
            Some(StoreError::Corrupt)
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    std::fs::remove_file(&path).unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE unrelated(n); INSERT INTO unrelated VALUES (1)")
        .unwrap();
    drop(db);
    let original = std::fs::read(&path).unwrap();
    assert_eq!(
        open(&path, OpenMode::OpenExisting).err(),
        Some(StoreError::Incompatible)
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
}

#[test]
fn rejected_versions_and_failed_migrations_leave_the_database_unchanged() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    store.create_stream(ID, header()).unwrap();
    drop(store);
    let db = Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA user_version=65535;")
        .unwrap();
    drop(db);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        open(&path, OpenMode::OpenExisting).err(),
        Some(StoreError::Incompatible)
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);

    let db = Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA user_version=0; DROP INDEX replays_by_stream;")
        .unwrap();
    drop(db);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        open(&path, OpenMode::OpenExisting).err(),
        Some(StoreError::Corrupt)
    );
    assert!(
        std::fs::read(&path).unwrap() == before,
        "failed migration changed the file"
    );
    let db = Connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name='replays_by_stream'",
            [],
            |r| r.get::<_, i32>(0)
        )
        .unwrap(),
        0
    );
    db.execute_batch("DROP INDEX batches_by_tick;").unwrap();
    drop(db);
    let store = open(&path, OpenMode::OpenExisting).unwrap();
    assert_eq!(store.header(ID), Ok(header()));
}

#[test]
fn competing_writers_recheck_the_head_and_return_the_rejected_batch() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut writer = SqliteEventStore::open(&path, OpenMode::CreateNew, Limits::default()).unwrap();
    writer.create_stream(ID, header()).unwrap();
    let mut other =
        SqliteEventStore::open(&path, OpenMode::OpenExisting, Limits::default()).unwrap();
    let lock = Connection::open(&path).unwrap();
    lock.execute_batch("BEGIN IMMEDIATE").unwrap();
    let failure = writer.append(ID, Revision(0), batch(5)).unwrap_err();
    assert_eq!(failure.reason, StoreError::Busy);
    assert_eq!(failure.batch, batch(5));
    assert_eq!(other.head(ID), Ok(Revision(0)));
    lock.execute_batch("ROLLBACK").unwrap();
    let start = std::sync::Barrier::new(2);
    let race = |store: &mut SqliteEventStore, tick| {
        start.wait();
        store.append(ID, Revision(0), batch(tick))
    };
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| race(&mut writer, 5));
        let b = race(&mut other, 6);
        (a.join().unwrap(), b)
    });
    let (winner, loser, err) = match (a, b) {
        (Ok(Revision(1)), Err(err)) => (5, 6, err),
        (Err(err), Ok(Revision(1))) => (6, 5, err),
        results => panic!("unexpected results: {results:?}"),
    };
    assert_eq!(
        err.reason,
        StoreError::Conflict {
            id: ID,
            expected: Revision(0),
            actual: Revision(1)
        }
    );
    assert_eq!(err.batch, batch(loser));
    assert_eq!(
        writer
            .read_range(ID, Revision(0), Revision(1))
            .unwrap()
            .batches,
        [batch(winner)]
    );
}

#[test]
fn failed_eviction_and_failed_append_roll_back_data_and_usage() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let limits = Limits {
        snapshots: 1,
        batches: 2,
        events: 2,
        ..Limits::default()
    };
    let config = StoreConfig::Sqlite {
        path: path.clone(),
        mode: OpenMode::CreateNew,
    };
    let mut store = open_store(config, limits).unwrap();
    store.create_stream(ID, header()).unwrap();
    store.append(ID, Revision(0), batch(10)).unwrap();
    let one = Snapshot::capture(&*store, ID, Revision(1), 1, vec![18]).unwrap();
    store.save_snapshot(one.clone()).unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TRIGGER fail BEFORE UPDATE ON usage BEGIN SELECT RAISE(ABORT,'write failure'); END;").unwrap();
    let failure = store.append(ID, Revision(1), batch(11)).unwrap_err();
    assert_eq!(failure.batch, batch(11));
    assert_eq!(store.head(ID), Ok(Revision(1)));
    db.execute_batch("DROP TRIGGER fail").unwrap();
    store.append(ID, Revision(1), failure.batch).unwrap();
    let two = Snapshot::capture(&*store, ID, Revision(2), 1, vec![0]).unwrap();
    db.execute_batch(
        "CREATE TRIGGER fail BEFORE INSERT ON snapshots BEGIN SELECT RAISE(IGNORE); END;",
    )
    .unwrap();
    assert_eq!(store.save_snapshot(two.clone()), Err(StoreError::Corrupt));
    assert_eq!(store.load_snapshot(ID, Revision(1)), Ok(one));
    db.execute_batch("DROP TRIGGER fail").unwrap();
    store.save_snapshot(two.clone()).unwrap();
    assert_eq!(store.load_snapshot(ID, Revision(2)), Ok(two));
    assert_eq!(
        store.load_snapshot(ID, Revision(1)),
        Err(StoreError::SnapshotNotFound(ID, Revision(1)))
    );
}

#[test]
fn corrupt_rows_and_missing_interior_batches_are_never_silently_skipped() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    store.create_stream(ID, header()).unwrap();
    for i in 0..3 {
        store.append(ID, Revision(i), batch(i)).unwrap();
    }
    let one = Snapshot::capture(&*store, ID, Revision(1), 1, vec![18]).unwrap();
    store.save_snapshot(one).unwrap();
    store.save_replay(7, ID, Revision(3)).unwrap();
    let replay = store.load_replay(7).unwrap();
    let db = Connection::open(&path).unwrap();
    for damage in [
        "UPDATE batches SET data=zeroblob(length(data))",
        "UPDATE batches SET prefix=0",
        "UPDATE batches SET records=zeroblob(8)",
        "DELETE FROM batches",
    ] {
        db.execute_batch("SAVEPOINT damage").unwrap();
        db.execute(&format!("{damage} WHERE offset=?"), [1_u64.to_be_bytes()])
            .unwrap();
        assert_eq!(
            replay
                .read_range(&*store, Revision(0), Revision(3))
                .unwrap()
                .batches
                .len(),
            3
        );
        db.execute_batch("RELEASE damage").unwrap();
        assert_eq!(
            replay.read_range(&*store, Revision(0), Revision(3)),
            Err(StoreError::CorruptBatch(ID, Revision(1)))
        );
        if damage != "DELETE FROM batches" {
            let data = batch(1).encode();
            let bytes = [(data.len() as u64).to_le_bytes().as_slice(), &data].concat();
            let prefix = batch(1).prefix(batch(0).prefix(header().prefix()));
            db.execute(
                "UPDATE batches SET data=?,prefix=?,records=? WHERE offset=?",
                rusqlite::params![bytes, prefix, 1_u64.to_be_bytes(), 1_u64.to_be_bytes()],
            )
            .unwrap();
        }
    }
    db.execute_batch("UPDATE snapshots SET image=zeroblob(length(image)); UPDATE replays SET prefix=0; UPDATE streams SET header=zeroblob(length(header));").unwrap();
    assert_eq!(
        store.load_snapshot(ID, Revision(1)),
        Err(StoreError::Corrupt)
    );
    assert_eq!(store.load_replay(7), Err(StoreError::Corrupt));
    assert_eq!(store.header(ID), Err(StoreError::Corrupt));
}

#[test]
fn interrupted_commit_never_exposes_a_partial_tick() {
    const FILE: &str = "VONK_CHILD_RECOVERY_DB";
    const PHASE: &str = "VONK_CHILD_RECOVERY_PHASE";
    if let Some(path) = std::env::var_os(FILE) {
        let path = Path::new(&path);
        let mut store = open(path, OpenMode::OpenExisting).unwrap();
        let phase = std::env::var(PHASE).unwrap();
        let db = Connection::open(path).unwrap();
        match phase.as_str() {
            "before" => {
                // Emulate a process lost between the row insert and the head update.
                db.execute_batch("BEGIN IMMEDIATE;
                    INSERT INTO batches SELECT x'FFFFFFFFFFFFFFFF',offset,tick,records,data,checksum,prefix
                    FROM batches WHERE stream_id=zeroblob(8);").unwrap();
                assert_eq!(db.changes(), 1);
                db.cache_flush().unwrap();
            }
            "after" => {
                store.append(ID, Revision(0), batch(120)).unwrap();
            }
            "verify-before" | "verify-after" => {
                let expected = if phase == "verify-before" { 0 } else { 1 };
                assert_eq!(store.head(ID), Ok(Revision(expected)));
                assert_eq!(
                    db.query_row(
                        "SELECT count(*) FROM batches WHERE stream_id=?",
                        [ID.0.to_be_bytes()],
                        |r| r.get::<_, i64>(0)
                    )
                    .unwrap(),
                    i64::try_from(expected).unwrap()
                );
                if expected == 1 {
                    let inputs = store.read_range(ID, Revision(0), Revision(1)).unwrap();
                    assert_eq!(inputs.batches, [batch(120)]);
                    assert_eq!(
                        store.prefix(ID, Revision(1)),
                        Ok(batch(120).prefix(header().prefix()))
                    );
                    let error = store.append(ID, Revision(0), batch(120)).unwrap_err();
                    assert!(matches!(
                        error.reason,
                        StoreError::Conflict {
                            actual: Revision(1),
                            ..
                        }
                    ));
                }
                return;
            }
            _ => panic!("unexpected child phase"),
        }
        println!("reached-{phase}");
        std::io::stdout().flush().unwrap();
        let mut ack = String::new();
        std::io::stdin().read_line(&mut ack).unwrap();
        panic!("child received acknowledgment");
    }

    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    store.create_stream(ID, header()).unwrap();
    store.create_stream(StreamId(0), header()).unwrap();
    store.append(StreamId(0), Revision(0), batch(120)).unwrap();
    drop(store);
    let command = |phase: &str| {
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "interrupted_commit_never_exposes_a_partial_tick",
            "--nocapture",
        ])
        .env(FILE, &path)
        .env(PHASE, phase);
        cmd
    };
    for phase in ["before", "after"] {
        let mut child = command(phase)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let reached = out
            .lines()
            .any(|line| line.unwrap().contains(&format!("reached-{phase}")));
        if reached {
            child.kill().unwrap();
        }
        let status = child.wait().unwrap();
        drop(input);
        assert!(
            reached && !status.success(),
            "child failed to stop at {phase}: {status}"
        );
        let check = command(&format!("verify-{phase}")).output().unwrap();
        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );
    }
}

#[test]
fn uncertain_commit_identifies_the_write_and_preserves_input_for_reconciliation() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    store.create_stream(ID, header()).unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE invalid(stream_id BLOB REFERENCES streams DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER fault AFTER UPDATE ON usage BEGIN INSERT INTO invalid VALUES(zeroblob(8)); END;"
    ).unwrap();
    let err = store.append(ID, Revision(0), batch(120)).unwrap_err();
    assert_eq!(
        err.reason,
        StoreError::CommitUnknown(Operation::Append(ID, Revision(0)))
    );
    assert_eq!(err.batch, batch(120));
    drop(store);
    db.execute_batch("DROP TRIGGER fault").unwrap();
    let mut store = open(&path, OpenMode::OpenExisting).unwrap();
    assert_eq!(store.head(ID), Ok(Revision(0)));
    assert_eq!(store.append(ID, Revision(0), err.batch), Ok(Revision(1)));
}

#[test]
fn corrupt_head_and_out_of_range_saved_target_are_storage_errors() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("save.db");
    let mut store = open(&path, OpenMode::CreateNew).unwrap();
    store.create_stream(ID, header()).unwrap();
    store.append(ID, Revision(0), batch(120)).unwrap();
    store.save_replay(5, ID, Revision(1)).unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute("UPDATE replays SET target=?", [2_u64.to_be_bytes()])
        .unwrap();
    assert_eq!(store.load_replay(5), Err(StoreError::Corrupt));
    db.execute_batch("UPDATE streams SET head=zeroblob(8), last_tick=NULL, prefix=header_crc")
        .unwrap();
    assert_eq!(store.head(ID), Err(StoreError::Corrupt));
}

#[test]
fn import_stages_without_a_writer_lock_then_rechecks_ownership_and_capacity() {
    use std::cell::RefCell;
    use vonk_recording::replay::{ReplayReader, ReplayStore};
    struct RacingReader {
        source: InMemoryEventStore,
        competitor: RefCell<SqliteEventStore>,
        claim_name: bool,
    }
    impl StreamReader for RacingReader {
        fn limits(&self) -> Limits {
            self.source.limits()
        }
        fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
            let mut store = self.competitor.borrow_mut();
            store.create_stream(StreamId(3), header())?;
            if self.claim_name {
                store.save_replay(8, StreamId(3), Revision(0))?;
            }
            self.source.header(id)
        }
        fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
            self.source.head(id)
        }
        fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError> {
            self.source.prefix(id, at)
        }
        fn read_range(
            &self,
            id: StreamId,
            from: Revision,
            to: Revision,
        ) -> Result<Page, StoreError> {
            self.source.read_range(id, from, to)
        }
    }
    for claim_name in [true, false] {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("save.db");
        let limits = Limits {
            streams: 1,
            ..Limits::default()
        };
        let mut dest = SqliteEventStore::open(&path, OpenMode::CreateNew, limits).unwrap();
        let mut source = InMemoryEventStore::new(limits);
        source.create_stream(ID, header()).unwrap();
        source.append(ID, Revision(0), batch(120)).unwrap();
        source.save_replay(8, ID, Revision(1)).unwrap();
        let replay = source.load_replay(8).unwrap();
        let racing = RacingReader {
            source,
            claim_name,
            competitor: RefCell::new(
                SqliteEventStore::open(&path, OpenMode::OpenExisting, limits).unwrap(),
            ),
        };
        let reason = if claim_name {
            StoreError::Duplicate
        } else {
            StoreError::Capacity
        };
        assert_eq!(dest.import_replay(&racing, &replay, None), Err(reason));
        assert_eq!(dest.head(ID), Err(StoreError::StreamNotFound(ID)));
        assert_eq!(dest.head(StreamId(3)), Ok(Revision(0)));
        if claim_name {
            assert_eq!(dest.load_replay(8).unwrap().stream_id, StreamId(3));
        }
    }
}
