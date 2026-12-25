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
    fn read_range(&self, id: StreamId, from: Revision, to: Revision) -> Result<Page, StoreError> {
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
