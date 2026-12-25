//! Portable checkpoints at completed, confirmed ticks.
pub mod portable;
use crate::stream::format::{HEADER_FIELDS, HeaderRef};
use crate::stream::*;

const SNAPSHOT_FIELDS: usize = 32;

/// Complete state image. Logical deadlines, RNG state and trace counters belong in `state`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Originating timeline.
    pub stream_id: StreamId,
    /// Positive confirmed batch count.
    pub revision: Revision,
    /// Tick at revision minus one.
    pub last_tick: u64,
    /// CRC-32C of the complete originating prefix.
    pub prefix: u32,
    /// Game identifier.
    pub game: u64,
    /// Game rules version.
    pub rules: u32,
    /// Simulation rate.
    pub tick_rate: u32,
    /// Original seed.
    pub seed: u64,
    /// Deterministic settings.
    pub config: Vec<u8>,
    /// Checkpoint codec version.
    pub state_version: u32,
    /// Owned state at the end of `last_tick`.
    pub state: Vec<u8>,
    checksum: u32,
}
impl Snapshot {
    /// Captures an already drained, confirmed image. The game must finish all phases first.
    pub fn capture<S: StreamReader + ?Sized>(
        s: &S,
        id: StreamId,
        at: Revision,
        version: u32,
        state: Vec<u8>,
    ) -> Result<Self, StoreError> {
        let header = s.header(id)?;
        let tick = last_tick(s, id, at)?;
        let mut value = Self {
            stream_id: id,
            revision: at,
            last_tick: tick,
            prefix: s.prefix(id, at)?,
            game: header.game,
            rules: header.rules,
            tick_rate: header.tick_rate,
            seed: header.seed,
            config: header.config,
            state_version: version,
            state,
            checksum: 0,
        };
        value.size(&s.limits())?;
        value.checksum = value.body_checksum();
        Ok(value)
    }
    /// Starts a new timeline at this image. Continue after `last_tick`; earlier inputs are absent.
    pub fn branch(&self) -> StreamHeader {
        StreamHeader {
            game: self.game,
            rules: self.rules,
            tick_rate: self.tick_rate,
            state_version: self.state_version,
            seed: self.seed,
            config: self.config.clone(),
            initial: self.state.clone(),
        }
    }
    fn header(&self) -> HeaderRef<'_> {
        HeaderRef {
            game: self.game,
            rules: self.rules,
            tick_rate: self.tick_rate,
            state_version: self.state_version,
            seed: self.seed,
            config: &self.config,
            initial: &self.state,
        }
    }

    pub(crate) fn size(&self, l: &Limits) -> Result<usize, StoreError> {
        if self.revision.0 == 0 {
            return Err(StoreError::Invalid("zero snapshot revision"));
        }
        if self.config.len().max(self.state.len()) > l.payload {
            return Err(StoreError::Capacity);
        }
        self.header()
            .validate(l)?
            .checked_add(SNAPSHOT_FIELDS)
            .filter(|n| *n <= l.bytes)
            .ok_or(StoreError::Capacity)
    }
    fn write_body(&self, mut put: impl FnMut(&[u8])) {
        put(&self.stream_id.0.to_le_bytes());
        put(&self.revision.0.to_le_bytes());
        put(&self.last_tick.to_le_bytes());
        put(&self.prefix.to_le_bytes());
        self.header().write_to(put);
    }

    fn body_checksum(&self) -> u32 {
        let mut checksum = 0;
        self.write_body(|bytes| checksum = crc(checksum, bytes));
        checksum
    }
    /// Canonical snapshot including its checksum.
    pub fn encode(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(
            HEADER_FIELDS + SNAPSHOT_FIELDS + self.config.len() + self.state.len(),
        );
        self.write_body(|bytes| data.extend_from_slice(bytes));
        data.extend(self.checksum.to_le_bytes());
        data
    }
    /// Validates a bounded standalone image before returning it.
    pub fn decode(data: &[u8], l: &Limits) -> Result<Self, StoreError> {
        if data.len() > l.bytes {
            return Err(StoreError::Capacity);
        }
        let (body, trailer) = data
            .split_at_checked(data.len().saturating_sub(4))
            .ok_or(StoreError::Corrupt)?;
        let checksum = Decoder(trailer).u32()?;
        if crc(0, body) != checksum {
            return Err(StoreError::Corrupt);
        }
        let mut d = Decoder(body);
        let stream_id = StreamId(d.u64()?);
        let revision = Revision(d.u64()?);
        let last_tick = d.u64()?;
        let prefix = d.u32()?;
        let h = StreamHeader::decode(d.0, l)?;
        let value = Self {
            stream_id,
            revision,
            last_tick,
            prefix,
            game: h.game,
            rules: h.rules,
            tick_rate: h.tick_rate,
            seed: h.seed,
            config: h.config,
            state_version: h.state_version,
            state: h.initial,
            checksum,
        };
        value.size(l)?;
        Ok(value)
    }
    /// Verifies image integrity and exact timeline linkage, returning the logical byte charge.
    pub fn validate<S: StreamReader + ?Sized>(&self, s: &S) -> Result<usize, StoreError> {
        let size = self.size(&s.limits())?;
        if self.body_checksum() != self.checksum {
            return Err(StoreError::Corrupt);
        }
        let id = self.stream_id;
        let h = s.header(id)?;
        if (
            self.game,
            self.rules,
            self.tick_rate,
            self.seed,
            &self.config,
        ) != (h.game, h.rules, h.tick_rate, h.seed, &h.config)
        {
            return Err(StoreError::Incompatible);
        }
        if self.prefix != s.prefix(id, self.revision)?
            || self.last_tick != last_tick(s, id, self.revision)?
        {
            return Err(StoreError::Corrupt);
        }
        Ok(size)
    }
}
fn last_tick<S: StreamReader + ?Sized>(
    s: &S,
    id: StreamId,
    at: Revision,
) -> Result<u64, StoreError> {
    let from = Revision(
        at.0.checked_sub(1)
            .ok_or(StoreError::Invalid("zero snapshot revision"))?,
    );
    Page::read_checked(s, id, from, at)?
        .batches
        .first()
        .map(|b| b.tick)
        .ok_or(StoreError::CorruptBatch(id, from))
}
/// Checkpoint lookup independent of mutation.
pub trait SnapshotReader {
    /// Exact match only. Missing and evicted images return `SnapshotNotFound`.
    fn load_snapshot(&self, id: StreamId, at: Revision) -> Result<Snapshot, StoreError>;
    /// Latest image at or before `target` on this stream, or none.
    fn latest_at_or_before(
        &self,
        id: StreamId,
        target: Revision,
    ) -> Result<Option<Snapshot>, StoreError>;
}
/// Increasing checkpoint writes with per-stream retention.
pub trait SnapshotStore: SnapshotReader {
    /// Validates the new image before atomically retiring any old image.
    fn save_snapshot(&mut self, snapshot: Snapshot) -> Result<(), StoreError>;
}
