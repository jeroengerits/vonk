use super::{
    RecordingStore, SqliteEventStore, Usage, blob, change_one, charge, key, number, stage_import,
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

    fn insert_snapshot(&self, usage: &mut Usage, image: &Snapshot) -> Result<(), StoreError> {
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
