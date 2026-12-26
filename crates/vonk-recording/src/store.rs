//! Select a backend at startup. Storage never participates in live publication.
mod memory {
    use super::{RecordingStore, charge};
    use crate::replay::*;
    use crate::snapshot::*;
    use crate::stream::*;
    use std::collections::BTreeMap;

    struct Timeline {
        header: StreamHeader,
        initial_crc: u32,
        batches: Vec<(TickBatch, u32)>,
        snapshots: BTreeMap<Revision, Snapshot>,
    }
    impl Timeline {
        fn head(&self) -> Revision {
            Revision(self.batches.len() as u64)
        }
        fn prefix(&self, at: Revision) -> Result<u32, StoreError> {
            if at > self.head() {
                return Err(StoreError::Invalid("revision range or page size"));
            }
            Ok(if at.0 == 0 {
                self.initial_crc
            } else {
                self.batches[at.0 as usize - 1].1
            })
        }
    }
    /// Quota-limited, process-local store. Dropping the store discards all timelines.
    pub struct InMemoryEventStore {
        limits: Limits,
        streams: BTreeMap<StreamId, Timeline>,
        replays: BTreeMap<u64, (StreamId, Revision, u32)>,
        bytes: usize,
        batches: usize,
        events: usize,
    }
    impl InMemoryEventStore {
        /// Starts empty. Zero count limits disable the associated writes.
        pub fn new(limits: Limits) -> Self {
            Self {
                limits,
                streams: BTreeMap::new(),
                replays: BTreeMap::new(),
                bytes: 0,
                batches: 0,
                events: 0,
            }
        }
        fn stream(&self, id: StreamId) -> Result<&Timeline, StoreError> {
            self.streams.get(&id).ok_or(StoreError::StreamNotFound(id))
        }
    }
    impl StreamReader for InMemoryEventStore {
        fn limits(&self) -> Limits {
            self.limits
        }
        fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
            Ok(self.stream(id)?.header.clone())
        }
        fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
            Ok(self.stream(id)?.head())
        }
        fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError> {
            self.stream(id)?.prefix(at)
        }
        fn read_range(
            &self,
            id: StreamId,
            from: Revision,
            to: Revision,
        ) -> Result<Page, StoreError> {
            let t = self.stream(id)?;
            let end = t.head().page(from, to, self.limits.page)?;
            Ok(Page {
                batches: t.batches[from.0 as usize..end.0 as usize]
                    .iter()
                    .map(|(b, _)| b.clone())
                    .collect(),
                next: (end < to).then_some(end),
            })
        }
    }
    impl StreamAppender for InMemoryEventStore {
        fn create_stream(&mut self, id: StreamId, header: StreamHeader) -> Result<(), StoreError> {
            if self.streams.contains_key(&id) {
                return Err(StoreError::Duplicate);
            }
            charge(self.streams.len(), 1, self.limits.streams)?;
            let bytes = charge(
                self.bytes,
                header.validate(&self.limits)?,
                self.limits.bytes,
            )?;
            let initial_crc = header.prefix();
            self.streams.insert(
                id,
                Timeline {
                    header,
                    initial_crc,
                    batches: vec![],
                    snapshots: BTreeMap::new(),
                },
            );
            self.bytes = bytes;
            Ok(())
        }
        fn append(
            &mut self,
            id: StreamId,
            expected: Revision,
            batch: TickBatch,
        ) -> Result<Revision, AppendError> {
            let Some(t) = self.streams.get_mut(&id) else {
                return Err(AppendError {
                    batch,
                    reason: StoreError::StreamNotFound(id),
                });
            };
            let plan = (|| {
                let actual = t.head();
                if actual != expected {
                    return Err(StoreError::Conflict {
                        id,
                        expected,
                        actual,
                    });
                }
                let next = actual.advance(t.batches.last().map(|(b, _)| b.tick), &batch)?;
                let l = &self.limits;
                let bytes = charge(self.bytes, batch.validate(l)?, l.bytes)?;
                let batches = charge(self.batches, 1, l.batches)?;
                let events = charge(self.events, batch.events.len(), l.events)?;
                let prefix = batch.prefix(t.prefix(actual)?);
                t.batches.try_reserve(1).map_err(|_| StoreError::Capacity)?;
                Ok((next, bytes, batches, events, prefix))
            })();
            let (next, bytes, batches, events, prefix) = match plan {
                Ok(plan) => plan,
                Err(reason) => return Err(AppendError { batch, reason }),
            };
            t.batches.push((batch, prefix));
            self.bytes = bytes;
            self.batches = batches;
            self.events = events;
            Ok(next)
        }
    }
    impl ReplayReader for InMemoryEventStore {
        fn load_replay(&self, replay_id: u64) -> Result<Replay, StoreError> {
            let &(stream_id, target, prefix) = self
                .replays
                .get(&replay_id)
                .ok_or(StoreError::ReplayNotFound(replay_id))?;
            Ok(Replay {
                replay_id,
                stream_id,
                target,
                prefix,
                header: self.header(stream_id)?,
            })
        }
    }
    impl ReplayStore for InMemoryEventStore {
        fn save_replay(
            &mut self,
            replay_id: u64,
            id: StreamId,
            target: Revision,
        ) -> Result<(), StoreError> {
            if self.replays.contains_key(&replay_id) {
                return Err(StoreError::Duplicate);
            }
            let prefix = self.prefix(id, target)?;
            charge(self.replays.len(), 1, self.limits.replays)?;
            self.bytes = charge(self.bytes, 28, self.limits.bytes)?;
            self.replays.insert(replay_id, (id, target, prefix));
            Ok(())
        }
    }
    impl RecordingStore for InMemoryEventStore {
        fn import_replay(
            &mut self,
            source: &dyn StreamReader,
            r: &Replay,
            image: Option<&Snapshot>,
        ) -> Result<(), StoreError> {
            if self.replays.contains_key(&r.replay_id) || self.streams.contains_key(&r.stream_id) {
                return Err(StoreError::Duplicate);
            }
            let mut stage = super::stage_import(self.limits, source, r, image)?;
            charge(self.streams.len(), 1, self.limits.streams)?;
            charge(self.replays.len(), 1, self.limits.replays)?;
            let bytes = charge(self.bytes, stage.bytes, self.limits.bytes)?;
            let batches = charge(self.batches, stage.batches, self.limits.batches)?;
            let events = charge(self.events, stage.events, self.limits.events)?;
            self.streams.append(&mut stage.streams);
            self.replays.append(&mut stage.replays);
            self.bytes = bytes;
            self.batches = batches;
            self.events = events;
            Ok(())
        }
    }
    impl SnapshotReader for InMemoryEventStore {
        fn load_snapshot(&self, id: StreamId, at: Revision) -> Result<Snapshot, StoreError> {
            self.stream(id)?
                .snapshots
                .get(&at)
                .cloned()
                .ok_or(StoreError::SnapshotNotFound(id, at))
        }
        fn latest_at_or_before(
            &self,
            id: StreamId,
            target: Revision,
        ) -> Result<Option<Snapshot>, StoreError> {
            Ok(self
                .stream(id)?
                .snapshots
                .range(..=target)
                .next_back()
                .map(|(_, s)| s.clone()))
        }
    }
    impl SnapshotStore for InMemoryEventStore {
        fn save_snapshot(&mut self, snapshot: Snapshot) -> Result<(), StoreError> {
            let size = snapshot.validate(self)?;
            let images = &mut self
                .streams
                .get_mut(&snapshot.stream_id)
                .ok_or(StoreError::StreamNotFound(snapshot.stream_id))?
                .snapshots;
            if images
                .last_key_value()
                .is_some_and(|(r, _)| *r >= snapshot.revision)
            {
                return Err(StoreError::Invalid("snapshot revision must increase"));
            }
            if self.limits.snapshots == 0 {
                return Err(StoreError::Capacity);
            }
            let retire = images.len() == self.limits.snapshots;
            let credit = if retire {
                let (_, oldest) = images.first_key_value().ok_or(StoreError::Corrupt)?;
                oldest.size(&self.limits)?
            } else {
                0
            };
            let bytes = charge(self.bytes - credit, size, self.limits.bytes)?;
            if retire {
                images.pop_first();
            }
            images.insert(snapshot.revision, snapshot);
            self.bytes = bytes;
            Ok(())
        }
    }
}
#[cfg(feature = "sqlite")]
mod sqlite {
    #[cfg(test)]
    mod interruption {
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
                    .map(|value| StoredEvent {
                        phase: 10,
                        schema: 1,
                        version: 1,
                        payload: vec![value],
                    })
                    .into(),
            };
            if let Some(path) = std::env::var_os(CHILD) {
                let mut store =
                    SqliteEventStore::open(path, OpenMode::OpenExisting, limits).unwrap();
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
                let recovered =
                    SqliteEventStore::open(&path, OpenMode::OpenExisting, limits).unwrap();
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
                let mut dest =
                    SqliteEventStore::open(path, OpenMode::OpenExisting, limits).unwrap();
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
    }
    mod saves {
        use super::{
            RecordingStore, SqliteEventStore, Usage, blob, change_one, charge, key, number,
            stage_import,
        };
        use crate::{
            replay::{Replay, ReplayReader, ReplayStore},
            snapshot::{Snapshot, SnapshotReader, SnapshotStore},
            stream::*,
        };
        use rusqlite::{OptionalExtension, params};
        use std::path::Path;

        impl SqliteEventStore {
            fn snapshot(
                &self,
                id: StreamId,
                at: Revision,
                exact: bool,
            ) -> Result<Option<Snapshot>, StoreError> {
                self.head(id)?;
                let mut stmt = self.db.prepare(
                    "SELECT revision,tick,prefix,state_version,image FROM snapshots
             WHERE stream_id=? AND revision<=? ORDER BY revision DESC LIMIT 1",
                )?;
                let mut rows = stmt.query([key(id.0), key(at.0)])?;
                let Some(row) = rows.next()? else {
                    return Ok(None);
                };
                let revision = Revision(number(row, 0)?);
                if exact && revision != at {
                    return Ok(None);
                }
                let image = Snapshot::decode(blob(row, 4)?, &self.limits)?;
                if image.stream_id != id
                    || image.revision != revision
                    || image.last_tick != number(row, 1)?
                    || image.prefix != row.get::<_, u32>(2)?
                    || image.state_version != row.get::<_, u32>(3)?
                {
                    return Err(StoreError::Corrupt);
                }
                image.validate(self)?;
                Ok(Some(image))
            }

            fn insert_snapshot(
                &self,
                usage: &mut Usage,
                image: &Snapshot,
            ) -> Result<(), StoreError> {
                let size = image.validate(self)?;
                let id = key(image.stream_id.0);
                let latest = self
            .db
            .query_row(
                "SELECT revision FROM snapshots WHERE stream_id=? ORDER BY revision DESC LIMIT 1",
                [id],
                |r| number(r, 0),
            )
            .optional()?;
                if latest.is_some_and(|latest| latest >= image.revision.0) {
                    return Err(StoreError::Invalid("snapshot revision must increase"));
                }
                let count: i64 = self.db.query_row(
                    "SELECT count(*) FROM snapshots WHERE stream_id=?",
                    [id],
                    |r| r.get(0),
                )?;
                let count = usize::try_from(count).map_err(|_| StoreError::Capacity)?;
                if self.limits.snapshots == 0 || count > self.limits.snapshots {
                    return Err(StoreError::Capacity);
                }
                if count == self.limits.snapshots {
                    let credit: i64 = self.db.query_row(
                        "DELETE FROM snapshots WHERE stream_id=?1 AND revision=(
                    SELECT min(revision) FROM snapshots WHERE stream_id=?1
                 ) RETURNING length(image)",
                        [id],
                        |r| r.get(0),
                    )?;
                    let credit = usize::try_from(credit).map_err(|_| StoreError::Corrupt)?;
                    usage.bytes = usage.bytes.checked_sub(credit).ok_or(StoreError::Corrupt)?;
                }
                usage.bytes = charge(usage.bytes, size, self.limits.bytes)?;
                change_one(
                    &self.db,
                    "INSERT INTO snapshots(stream_id,revision,tick,prefix,state_version,image) VALUES (?,?,?,?,?,?)",
                    params![
                        id,
                        key(image.revision.0),
                        key(image.last_tick),
                        image.prefix,
                        image.state_version,
                        image.encode()
                    ],
                )?;
                Ok(())
            }

            fn contains_replay(&self, replay_id: u64) -> Result<bool, StoreError> {
                Ok(self.db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM replays WHERE replay_id=?)",
                    [key(replay_id)],
                    |r| r.get(0),
                )?)
            }

            fn insert_replay(
                &self,
                usage: &mut Usage,
                replay_id: u64,
                id: StreamId,
                target: Revision,
            ) -> Result<(), StoreError> {
                if self.contains_replay(replay_id)? {
                    return Err(StoreError::Duplicate);
                }
                let prefix = self.prefix(id, target)?;
                usage.replays = charge(usage.replays, 1, self.limits.replays)?;
                usage.bytes = charge(usage.bytes, 28, self.limits.bytes)?;
                change_one(
                    &self.db,
                    "INSERT INTO replays(replay_id,stream_id,target,prefix) VALUES (?,?,?,?)",
                    params![key(replay_id), key(id.0), key(target.0), prefix],
                )?;
                Ok(())
            }
        }

        impl SnapshotReader for SqliteEventStore {
            fn load_snapshot(&self, id: StreamId, at: Revision) -> Result<Snapshot, StoreError> {
                self.snapshot(id, at, true)?
                    .ok_or(StoreError::SnapshotNotFound(id, at))
            }

            fn latest_at_or_before(
                &self,
                id: StreamId,
                target: Revision,
            ) -> Result<Option<Snapshot>, StoreError> {
                self.snapshot(id, target, false)
            }
        }

        impl SnapshotStore for SqliteEventStore {
            fn save_snapshot(&mut self, snapshot: Snapshot) -> Result<(), StoreError> {
                self.write(
                    Operation::Snapshot(snapshot.stream_id, snapshot.revision),
                    |usage| self.insert_snapshot(usage, &snapshot),
                )
            }
        }

        impl ReplayReader for SqliteEventStore {
            fn load_replay(&self, replay_id: u64) -> Result<Replay, StoreError> {
                let (stream_id, target, prefix) = self
                    .db
                    .query_row(
                        "SELECT stream_id,target,prefix FROM replays WHERE replay_id=?",
                        [key(replay_id)],
                        |r| {
                            Ok((
                                StreamId(number(r, 0)?),
                                Revision(number(r, 1)?),
                                r.get::<_, u32>(2)?,
                            ))
                        },
                    )
                    .optional()?
                    .ok_or(StoreError::ReplayNotFound(replay_id))?;
                match self.prefix(stream_id, target) {
                    Ok(actual) if actual == prefix => {}
                    Ok(_) | Err(StoreError::Invalid(_) | StoreError::StreamNotFound(_)) => {
                        return Err(StoreError::Corrupt);
                    }
                    Err(error) => return Err(error),
                }
                Ok(Replay {
                    replay_id,
                    stream_id,
                    target,
                    prefix,
                    header: self.header(stream_id)?,
                })
            }
        }

        impl ReplayStore for SqliteEventStore {
            fn save_replay(
                &mut self,
                replay_id: u64,
                id: StreamId,
                target: Revision,
            ) -> Result<(), StoreError> {
                self.write(Operation::Replay(replay_id), |usage| {
                    self.insert_replay(usage, replay_id, id, target)
                })
            }
        }

        impl RecordingStore for SqliteEventStore {
            fn database_path(&self) -> Option<&Path> {
                Some(&self.path)
            }

            fn import_replay(
                &mut self,
                source: &dyn StreamReader,
                replay: &Replay,
                image: Option<&Snapshot>,
            ) -> Result<(), StoreError> {
                let id = replay.stream_id;
                if self.contains_replay(replay.replay_id)? || self.contains_stream(id)? {
                    return Err(StoreError::Duplicate);
                }
                // A disabled public page size must still permit copying the private staging data.
                let staging_limits = Limits {
                    page: self.limits.page.max(1),
                    ..self.limits
                };
                let staged = stage_import(staging_limits, source, replay, image)?;
                self.write(Operation::Replay(replay.replay_id), |usage| {
                    if self.contains_replay(replay.replay_id)? {
                        return Err(StoreError::Duplicate);
                    }
                    self.insert_stream(usage, id, &replay.header)?;
                    let mut offset = Revision(0);
                    while offset < replay.target {
                        for batch in staged.read_range(id, offset, replay.target)?.batches {
                            offset = self.insert_batch(usage, id, offset, &batch)?;
                        }
                    }
                    if let Some(snapshot) = image {
                        self.insert_snapshot(usage, snapshot)?;
                    }
                    self.insert_replay(usage, replay.replay_id, id, replay.target)
                })
            }
        }
    }
    mod schema {
        use super::{OpenMode, StoreError, Usage};
        use rusqlite::{Connection, OpenFlags, TransactionBehavior};
        use std::{fs, io::ErrorKind, path::Path, time::Duration};

        const APPLICATION_ID: i32 = i32::from_be_bytes(*b"VONK");
        const MIGRATIONS: &[&str] = &["CREATE INDEX replays_by_stream ON replays(stream_id);
     CREATE UNIQUE INDEX batches_by_tick ON batches(stream_id, tick);"];

        fn version(db: &Connection) -> Result<usize, StoreError> {
            let app: i32 = db.query_row("PRAGMA application_id", [], |row| row.get(0))?;
            let version: i32 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
            if app != APPLICATION_ID {
                return Err(StoreError::Incompatible);
            }
            usize::try_from(version)
                .ok()
                .filter(|&v| v <= MIGRATIONS.len())
                .ok_or(StoreError::Incompatible)
        }

        fn migrate(db: &mut Connection, mode: OpenMode) -> Result<(), StoreError> {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let start = match mode {
                OpenMode::CreateNew => {
                    tx.pragma_update(None, "application_id", APPLICATION_ID)?;
                    tx.execute_batch(include_str!("schema.sql"))?;
                    0
                }
                OpenMode::OpenExisting => version(&tx)?,
            };
            for (index, sql) in MIGRATIONS.iter().enumerate().skip(start) {
                tx.execute_batch(sql)?;
                let version = i32::try_from(index + 1).map_err(|_| StoreError::Incompatible)?;
                tx.pragma_update(None, "user_version", version)?;
            }
            verify(&tx)?;
            tx.commit()?;
            Ok(())
        }

        fn verify(db: &Connection) -> Result<(), StoreError> {
            Usage::load(db)?;
            db.prepare(
        "SELECT stream_id,header,header_crc,head,last_tick,prefix,events,bytes FROM streams",
    )?;
            db.prepare("SELECT stream_id,offset,tick,records,data,checksum,prefix FROM batches INDEXED BY batches_by_tick")?;
            db.prepare("SELECT stream_id,revision,tick,prefix,state_version,image FROM snapshots")?;
            db.prepare(
        "SELECT replay_id,stream_id,target,prefix FROM replays INDEXED BY replays_by_stream",
    )?;
            Ok(())
        }

        pub(super) fn open(path: &Path, mode: OpenMode) -> Result<Connection, StoreError> {
            match mode {
                OpenMode::CreateNew => {
                    fs::File::create_new(path).map_err(|e| match e.kind() {
                        ErrorKind::AlreadyExists => StoreError::Duplicate,
                        _ => e.into(),
                    })?;
                }
                OpenMode::OpenExisting => {
                    if fs::metadata(path)?.len() == 0 {
                        return Err(StoreError::Corrupt);
                    }
                }
            }
            let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            db.busy_timeout(Duration::from_millis(250))?;
            db.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = FULL;")?;
            if mode == OpenMode::OpenExisting && version(&db)? == MIGRATIONS.len() {
                verify(&db)?;
            } else {
                migrate(&mut db, mode)?;
            }
            // Changing the journal mode persists even when a subsequent migration rolls back.
            let journal: String =
                db.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
            let sync: i32 = db.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
            let keys: bool = db.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
            if journal != "wal" || sync != 2 || !keys {
                return Err(StoreError::Io(ErrorKind::Unsupported));
            }
            Ok(db)
        }
    }
    mod streams {
        use super::{SqliteEventStore, Usage, blob, change_one, charge, count, key, number};
        use crate::stream::*;
        use rusqlite::{OptionalExtension, Row, params};

        struct Tip {
            head: Revision,
            last_tick: Option<u64>,
            prefix: u32,
            initial: u32,
            events: usize,
            bytes: usize,
        }

        impl SqliteEventStore {
            pub(super) fn contains_stream(&self, id: StreamId) -> Result<bool, StoreError> {
                Ok(self.db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM streams WHERE stream_id=?)",
                    [key(id.0)],
                    |r| r.get(0),
                )?)
            }

            fn tip(&self, id: StreamId) -> Result<Tip, StoreError> {
                let mut stmt = self.db.prepare(
            "SELECT s.head,s.last_tick,s.prefix,s.header_crc,s.events,s.bytes,b.offset,b.tick,b.prefix
             FROM streams s LEFT JOIN batches b ON b.stream_id=s.stream_id AND b.offset=(
                SELECT max(offset) FROM batches WHERE stream_id=s.stream_id
             ) WHERE s.stream_id=?",
        )?;
                let mut rows = stmt.query([key(id.0)])?;
                let row = rows.next()?.ok_or(StoreError::StreamNotFound(id))?;
                let tip = Tip {
                    head: Revision(number(row, 0)?),
                    last_tick: row.get::<_, Option<[u8; 8]>>(1)?.map(u64::from_be_bytes),
                    prefix: row.get(2)?,
                    initial: row.get(3)?,
                    events: count(row, 4)?,
                    bytes: count(row, 5)?,
                };
                let offset = row.get::<_, Option<[u8; 8]>>(6)?.map(u64::from_be_bytes);
                let tick = row.get::<_, Option<[u8; 8]>>(7)?.map(u64::from_be_bytes);
                let prefix: Option<u32> = row.get(8)?;
                let expected = tip.head.0.checked_sub(1);
                if offset < expected {
                    return Err(StoreError::CorruptBatch(
                        id,
                        Revision(offset.map_or(0, |n| n + 1)),
                    ));
                }
                if offset != expected
                    || tick != tip.last_tick
                    || prefix.unwrap_or(tip.initial) != tip.prefix
                {
                    return Err(StoreError::Corrupt);
                }
                Ok(tip)
            }

            fn endpoint(
                &self,
                id: StreamId,
                at: Revision,
                tip: &Tip,
            ) -> Result<(Option<u64>, u32), StoreError> {
                if at > tip.head {
                    return Err(StoreError::Invalid("revision range or page size"));
                }
                if at == tip.head {
                    return Ok((tip.last_tick, tip.prefix));
                }
                if at.0 == 0 {
                    return Ok((None, tip.initial));
                }
                let offset = Revision(at.0 - 1);
                self.db
                    .query_row(
                        "SELECT tick,prefix FROM batches WHERE stream_id=? AND offset=?",
                        [key(id.0), key(offset.0)],
                        |r| Ok((Some(number(r, 0)?), r.get(1)?)),
                    )
                    .optional()?
                    .ok_or(StoreError::CorruptBatch(id, offset))
            }

            pub(super) fn insert_stream(
                &self,
                usage: &mut Usage,
                id: StreamId,
                header: &StreamHeader,
            ) -> Result<(), StoreError> {
                if self.contains_stream(id)? {
                    return Err(StoreError::Duplicate);
                }
                usage.streams = charge(usage.streams, 1, self.limits.streams)?;
                let size = header.validate(&self.limits)?;
                usage.bytes = charge(usage.bytes, size, self.limits.bytes)?;
                let bytes = header.encode();
                change_one(
            &self.db,
            "INSERT INTO streams(stream_id,header,header_crc,head,last_tick,prefix,events,bytes)
             VALUES (?1,?2,?3,zeroblob(8),NULL,?3,zeroblob(8),?4)",
            params![key(id.0), bytes, crc(0, &bytes), key(size as u64)],
        )?;
                Ok(())
            }

            pub(super) fn insert_batch(
                &self,
                usage: &mut Usage,
                id: StreamId,
                expected: Revision,
                batch: &TickBatch,
            ) -> Result<Revision, StoreError> {
                let tip = self.tip(id)?;
                if tip.head != expected {
                    return Err(StoreError::Conflict {
                        id,
                        expected,
                        actual: tip.head,
                    });
                }
                let next = expected.advance(tip.last_tick, batch)?;
                let size = batch.validate(&self.limits)?;
                usage.bytes = charge(usage.bytes, size, self.limits.bytes)?;
                usage.batches = charge(usage.batches, 1, self.limits.batches)?;
                usage.events = charge(usage.events, batch.events.len(), self.limits.events)?;
                let bytes = charge(tip.bytes, size, usage.bytes)?;
                let events = charge(tip.events, batch.events.len(), usage.events)?;
                let mut data = Vec::new();
                data.try_reserve_exact(size)
                    .map_err(|_| StoreError::Capacity)?;
                data.extend(((size - 8) as u64).to_le_bytes());
                batch.write_to(|bytes| data.extend_from_slice(bytes));
                let prefix = crc(tip.prefix, &data);
                change_one(
                    &self.db,
                    "INSERT INTO batches(stream_id,offset,tick,records,data,checksum,prefix)
             VALUES (?,?,?,?,?,?,?)",
                    params![
                        key(id.0),
                        key(expected.0),
                        key(batch.tick),
                        key(batch.events.len() as u64),
                        data,
                        crc(0, &data),
                        prefix
                    ],
                )?;
                change_one(
                    &self.db,
                    "UPDATE streams SET head=?,last_tick=?,prefix=?,events=?,bytes=? WHERE stream_id=?",
                    params![
                        key(next.0),
                        key(batch.tick),
                        prefix,
                        key(events as u64),
                        key(bytes as u64),
                        key(id.0)
                    ],
                )?;
                Ok(next)
            }
        }

        impl StreamAppender for SqliteEventStore {
            fn create_stream(
                &mut self,
                id: StreamId,
                header: StreamHeader,
            ) -> Result<(), StoreError> {
                self.write(Operation::Create(id), |usage| {
                    self.insert_stream(usage, id, &header)
                })
            }

            fn append(
                &mut self,
                id: StreamId,
                expected: Revision,
                batch: TickBatch,
            ) -> Result<Revision, AppendError> {
                self.write(Operation::Append(id, expected), |usage| {
                    self.insert_batch(usage, id, expected, &batch)
                })
                .map_err(|reason| AppendError { batch, reason })
            }
        }

        impl StreamReader for SqliteEventStore {
            fn limits(&self) -> Limits {
                self.limits
            }

            fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
                let mut query = self
                    .db
                    .prepare("SELECT header,header_crc FROM streams WHERE stream_id=?")?;
                let mut rows = query.query([key(id.0)])?;
                let row = rows.next()?.ok_or(StoreError::StreamNotFound(id))?;
                let data = blob(row, 0)?;
                if crc(0, data) != row.get::<_, u32>(1)? {
                    return Err(StoreError::Corrupt);
                }
                StreamHeader::decode(data, &self.limits)
            }

            fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
                Ok(self.tip(id)?.head)
            }

            fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError> {
                let tip = self.tip(id)?;
                Ok(self.endpoint(id, at, &tip)?.1)
            }

            fn read_range(
                &self,
                id: StreamId,
                from: Revision,
                to: Revision,
            ) -> Result<Page, StoreError> {
                let tip = self.tip(id)?;
                let end = tip.head.page(from, to, self.limits.page)?;
                let mut batches = Vec::new();
                let (mut last, mut prefix) = self.endpoint(id, from, &tip)?;
                let mut stmt = self.db.prepare(
                    "SELECT offset,tick,records,data,checksum,prefix FROM batches
             WHERE stream_id=? AND offset>=? AND offset<? ORDER BY offset",
                )?;
                let mut rows = stmt.query([key(id.0), key(from.0), key(end.0)])?;
                for offset in from.0..end.0 {
                    let corrupt = StoreError::CorruptBatch(id, Revision(offset));
                    let row = rows.next()?.ok_or_else(|| corrupt.clone())?;
                    let (batch, running) =
                        decode(row, &self.limits, Revision(offset), last, prefix)
                            .map_err(|_| corrupt)?;
                    last = Some(batch.tick);
                    prefix = running;
                    batches.push(batch);
                }
                if end == tip.head && (last, prefix) != (tip.last_tick, tip.prefix) {
                    return Err(StoreError::Corrupt);
                }
                Ok(Page {
                    batches,
                    next: (end < to).then_some(end),
                })
            }
        }

        fn decode(
            row: &Row<'_>,
            limits: &Limits,
            offset: Revision,
            last: Option<u64>,
            prior: u32,
        ) -> Result<(TickBatch, u32), StoreError> {
            let data = blob(row, 3)?;
            if data.len() > limits.bytes
                || number(row, 0)? != offset.0
                || crc(0, data) != row.get::<_, u32>(4)?
            {
                return Err(StoreError::Corrupt);
            }
            let mut decoder = Decoder(data);
            let batch = TickBatch::decode(decoder.bytes(limits.bytes)?, limits)?;
            decoder.finish()?;
            let prefix = crc(prior, data);
            if batch.tick != number(row, 1)?
                || batch.events.len() != count(row, 2)?
                || prefix != row.get::<_, u32>(5)?
            {
                return Err(StoreError::Corrupt);
            }
            offset.advance(last, &batch)?;
            Ok((batch, prefix))
        }
    }

    use super::{OpenMode, RecordingStore, charge, stage_import};
    use crate::stream::*;
    use rusqlite::{Connection, ErrorCode, Row, Transaction, TransactionBehavior, params};
    use std::{
        io::ErrorKind,
        path::{Path, PathBuf},
    };

    /// A durable local recording store with one SQLite connection per handle.
    ///
    /// Writers serialize across handles. A failed lock acquisition returns
    /// [`StoreError::Busy`] after a bounded wait. On [`StoreError::CommitUnknown`],
    /// reopen and compare the operation's saved contents before retrying.
    #[derive(Debug)]
    pub struct SqliteEventStore {
        db: Connection,
        path: PathBuf,
        limits: Limits,
    }

    impl SqliteEventStore {
        /// Creates a new local database or opens a compatible existing recording.
        ///
        /// Keep the database and its WAL sidecars together. Use portable exports
        /// to copy a save while a connection is active.
        ///
        /// # Examples
        /// ```
        /// use vonk_recording::store::{Limits, OpenMode, SqliteEventStore};
        /// # let dir = tempfile::TempDir::new()?;
        /// let path = dir.path().join("game.db");
        /// let store = SqliteEventStore::open(&path, OpenMode::CreateNew, Limits::default())?;
        /// drop(store);
        /// let store = SqliteEventStore::open(path, OpenMode::OpenExisting, Limits::default())?;
        /// # Ok::<(), vonk_recording::store::StoreError>(())
        /// ```
        ///
        /// # Errors
        /// Returns [`StoreError::Duplicate`] for an occupied creation path,
        /// [`StoreError::Incompatible`] for an unrelated or unsupported database,
        /// [`StoreError::Corrupt`] for malformed storage, or a lock or I/O error
        /// if the database cannot be opened, configured or migrated.
        pub fn open(
            path: impl AsRef<Path>,
            mode: OpenMode,
            limits: Limits,
        ) -> Result<Self, StoreError> {
            let path = std::path::absolute(path)?;
            let db = schema::open(&path, mode)?;
            Ok(Self { db, path, limits })
        }

        fn write<T>(
            &self,
            op: Operation,
            change: impl FnOnce(&mut Usage) -> Result<T, StoreError>,
        ) -> Result<T, StoreError> {
            // Snapshot validation reads through this same connection under the writer lock.
            let tx = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
            let mut usage = Usage::load(&tx)?;
            let result = change(&mut usage)?;
            usage.store(&tx)?;
            #[cfg(test)]
            interruption::stop_at(self, "before");
            tx.commit().map_err(|error| match StoreError::from(error) {
                StoreError::Busy => StoreError::Busy,
                _ => StoreError::CommitUnknown(op),
            })?;
            #[cfg(test)]
            interruption::stop_at(self, "after");
            Ok(result)
        }
    }

    // Fixed-width big-endian keys preserve unsigned order in SQLite's BLOB indexes.
    fn key(n: u64) -> [u8; 8] {
        n.to_be_bytes()
    }

    fn number(row: &Row<'_>, index: usize) -> rusqlite::Result<u64> {
        row.get(index).map(u64::from_be_bytes)
    }

    fn count(row: &Row<'_>, index: usize) -> rusqlite::Result<usize> {
        usize::try_from(number(row, index)?).map_err(|_| rusqlite::Error::InvalidQuery)
    }

    fn blob<'a>(row: &'a Row<'_>, index: usize) -> Result<&'a [u8], StoreError> {
        row.get_ref(index)?
            .as_blob()
            .map_err(|_| StoreError::Corrupt)
    }

    fn change_one(
        db: &Connection,
        sql: &str,
        values: impl rusqlite::Params,
    ) -> Result<(), StoreError> {
        if db.execute(sql, values)? != 1 {
            return Err(StoreError::Corrupt);
        }
        Ok(())
    }

    struct Usage {
        streams: usize,
        batches: usize,
        events: usize,
        replays: usize,
        bytes: usize,
    }

    impl Usage {
        fn load(db: &Connection) -> Result<Self, StoreError> {
            Ok(db.query_row(
                "SELECT streams,batches,events,replays,bytes FROM usage WHERE singleton=1",
                [],
                |r| {
                    Ok(Self {
                        streams: count(r, 0)?,
                        batches: count(r, 1)?,
                        events: count(r, 2)?,
                        replays: count(r, 3)?,
                        bytes: count(r, 4)?,
                    })
                },
            )?)
        }

        fn store(&self, db: &Connection) -> Result<(), StoreError> {
            change_one(
                db,
                "UPDATE usage SET streams=?,batches=?,events=?,replays=?,bytes=? WHERE singleton=1",
                params![
                    key(self.streams as u64),
                    key(self.batches as u64),
                    key(self.events as u64),
                    key(self.replays as u64),
                    key(self.bytes as u64)
                ],
            )
        }
    }

    #[doc(hidden)]
    impl From<rusqlite::Error> for StoreError {
        fn from(error: rusqlite::Error) -> Self {
            match error.sqlite_error_code() {
                Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Busy,
                Some(ErrorCode::OutOfMemory | ErrorCode::TooBig) => Self::Capacity,
                Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied) => {
                    Self::Io(ErrorKind::PermissionDenied)
                }
                Some(ErrorCode::DiskFull) => Self::Io(ErrorKind::StorageFull),
                Some(
                    ErrorCode::CannotOpen
                    | ErrorCode::SystemIoFailure
                    | ErrorCode::FileLockingProtocolFailed,
                ) => Self::Io(ErrorKind::Other),
                _ => Self::Corrupt,
            }
        }
    }
}
pub use crate::stream::{Limits, Operation, StoreError};
use crate::stream::{Page, StreamAppender, StreamReader};
pub use memory::InMemoryEventStore;
#[cfg(feature = "sqlite")]
pub use sqlite::SqliteEventStore;
use std::path::PathBuf;

/// Capabilities of a confirmed input journal.
pub trait EventStore: StreamReader + StreamAppender {}
impl<T: StreamReader + StreamAppender> EventStore for T {}
/// Complete recording backend.
pub trait RecordingStore:
    EventStore + crate::snapshot::SnapshotStore + crate::replay::ReplayStore
{
    /// Attaches one image to a matching confirmed prefix.
    ///
    /// # Errors
    /// Fails if the image does not validate against the destination stream,
    /// violates revision or retention limits, or cannot be persisted.
    fn import_snapshot(&mut self, snapshot: crate::snapshot::Snapshot) -> Result<(), StoreError> {
        self.save_snapshot(snapshot)
    }
    /// Atomically installs a new timeline, prefix, optional checkpoint and name.
    ///
    /// # Errors
    /// Rejects conflicting IDs, inconsistent source data, a checkpoint outside
    /// the replay or insufficient capacity. Source and destination errors propagate.
    fn import_replay(
        &mut self,
        source: &dyn StreamReader,
        replay: &crate::replay::Replay,
        snapshot: Option<&crate::snapshot::Snapshot>,
    ) -> Result<(), StoreError>;
    /// Database file to protect from accidental replacement during export.
    fn database_path(&self) -> Option<&std::path::Path> {
        None
    }
}
/// Prevents accidentally creating a new game while opening an existing save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// Fail if anything occupies the destination.
    CreateNew,
    /// Require a compatible database.
    OpenExisting,
}
/// Runtime selection. SQLite needs the `sqlite` build feature.
#[derive(Debug, Clone)]
pub enum StoreConfig {
    /// Ephemeral history.
    Memory,
    /// Persistent local history.
    Sqlite {
        /// Local database file.
        path: PathBuf,
        /// Explicit creation or reopening.
        mode: OpenMode,
    },
}
/// Opens the requested recording backend without falling back to memory.
///
/// # Errors
/// Selecting SQLite without the `sqlite` feature returns [`StoreError::BackendUnavailable`].
/// With the feature enabled, database access, open-mode and compatibility
/// failures propagate to the caller.
pub fn open_store(
    config: StoreConfig,
    limits: Limits,
) -> Result<Box<dyn RecordingStore>, StoreError> {
    match config {
        StoreConfig::Memory => Ok(Box::new(InMemoryEventStore::new(limits))),
        #[cfg(feature = "sqlite")]
        StoreConfig::Sqlite { path, mode } => {
            Ok(Box::new(SqliteEventStore::open(path, mode, limits)?))
        }
        #[cfg(not(feature = "sqlite"))]
        StoreConfig::Sqlite { path: _path, .. } => Err(StoreError::BackendUnavailable),
    }
}
pub(crate) fn stage_import(
    limits: Limits,
    source: &dyn StreamReader,
    r: &crate::replay::Replay,
    snapshot: Option<&crate::snapshot::Snapshot>,
) -> Result<InMemoryEventStore, StoreError> {
    use crate::{replay::ReplayStore, snapshot::SnapshotStore, stream::Revision};
    let id = r.stream_id;
    if r.target.0 > limits.batches as u64 {
        return Err(StoreError::Capacity);
    }
    if source.header(id)? != r.header || source.prefix(id, r.target)? != r.prefix {
        return Err(StoreError::Corrupt);
    }
    let mut stage = InMemoryEventStore::new(limits);
    stage.create_stream(id, r.header.clone())?;
    let mut offset = Revision(0);
    while offset < r.target {
        let page = Page::read_checked(source, id, offset, r.target)?;
        for b in page.batches {
            offset = stage.append(id, offset, b).map_err(|e| e.reason)?;
        }
    }
    if stage.prefix(id, r.target)? != r.prefix {
        return Err(StoreError::Corrupt);
    }
    if let Some(image) = snapshot {
        if image.stream_id != id || image.revision > r.target {
            return Err(StoreError::Corrupt);
        }
        stage.save_snapshot(image.clone())?;
    }
    stage.save_replay(r.replay_id, id, r.target)?;
    Ok(stage)
}
pub(crate) fn charge(used: usize, amount: usize, limit: usize) -> Result<usize, StoreError> {
    used.checked_add(amount)
        .filter(|n| *n <= limit)
        .ok_or(StoreError::Capacity)
}
