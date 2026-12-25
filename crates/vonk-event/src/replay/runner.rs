use super::Replay;
use crate::{
    snapshot::{Snapshot, SnapshotReader},
    stream::*,
};
use std::fmt;

/// Drivers must withhold recording and external effects outside confirmed live play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Simulate for admission. Expose effects only after durable confirmation.
    Live,
    /// Reconstruct privately, suppressing presentation and recording.
    Replay,
    /// Buffer speculative effects pending confirmation.
    Prediction,
}
/// Game-side failures without state or input bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverError {
    /// Unsupported game, rules or codec.
    Incompatible,
    /// The decoded world failed validation.
    InvalidState,
    /// Bad schema or bytes for one input.
    Decode {
        /// Position within this tick, starting at zero.
        index: usize,
    },
    /// Critical simulation work could not complete.
    Simulation,
}
impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "game driver: {self:?}")
    }
}
impl std::error::Error for DriverError {}
/// Game-owned codec and tick execution. Never retain handles across restoration.
pub trait GameDriver: Sized {
    /// Whether this image version can be restored. Only unsupported versions allow fallback.
    fn supports(version: u32) -> bool;
    /// Create a private world with fresh readers. Validate rules, image and logical clock.
    fn restore(header: &StreamHeader, at: Option<&Snapshot>) -> Result<Self, DriverError>;
    /// Execute a whole tick, including empty input, with explicit effect policy.
    fn tick(&mut self, batch: &TickBatch, mode: ExecutionMode) -> Result<(), DriverError>;
}
/// Stage-specific reconstruction error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayError {
    /// Source, quota, integrity or range error.
    Store(StoreError),
    /// A specific batch or restoration point failed.
    Driver {
        /// Timeline being reconstructed.
        id: StreamId,
        /// Failing batch offset or checkpoint revision.
        offset: Revision,
        /// Game-level diagnosis.
        reason: DriverError,
    },
}
impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "reconstruction failed: {self:?}")
    }
}
impl std::error::Error for ReplayError {}
impl From<StoreError> for ReplayError {
    fn from(value: StoreError) -> Self {
        Self::Store(value)
    }
}
/// Private result, ready to swap into the active game only after success.
pub struct Reconstruction<G> {
    /// Game after the requested prefix.
    pub game: G,
    /// First batch simulated, or the target for an exact match.
    pub from: Revision,
    /// Unsupported checkpoints skipped newest first.
    pub skipped: Vec<Revision>,
}
/// Read-only capabilities required to seek.
pub trait ReplaySource: StreamReader + SnapshotReader {}
impl<T: StreamReader + SnapshotReader + ?Sized> ReplaySource for T {}
/// Reconstructs one page at a time in linear suffix time.
pub struct ReplayRunner;
impl ReplayRunner {
    /// Simulates the entire saved prefix with no checkpoint lookups. Useful for trace comparison.
    pub fn from_start<G: GameDriver>(
        s: &(impl StreamReader + ?Sized),
        r: &Replay,
    ) -> Result<Reconstruction<G>, ReplayError> {
        s.head(r.stream_id)?
            .page(Revision(0), r.target, s.limits().page)?;
        Self::verify(s, r)?;
        r.header.validate(&s.limits())?;
        Self::simulate(s, r.stream_id, r.target, &r.header, None, vec![])
    }
    fn verify(s: &(impl StreamReader + ?Sized), r: &Replay) -> Result<(), ReplayError> {
        if s.header(r.stream_id)? != r.header || s.prefix(r.stream_id, r.target)? != r.prefix {
            return Err(StoreError::Corrupt.into());
        }
        Ok(())
    }
    /// Uses the saved endpoint unless an earlier position is requested.
    pub fn play<G: GameDriver>(
        s: &(impl ReplaySource + ?Sized),
        r: &Replay,
        at: Option<Revision>,
    ) -> Result<Reconstruction<G>, ReplayError> {
        let target = at.unwrap_or(r.target);
        r.target.page(target, target, s.limits().page)?;
        Self::verify(s, r)?;
        Self::seek(s, r.stream_id, target)
    }
    /// Seeks within the confirmed journal. Rejects broken links, malformed pages and driver failures.
    pub fn seek<G: GameDriver>(
        s: &(impl ReplaySource + ?Sized),
        id: StreamId,
        target: Revision,
    ) -> Result<Reconstruction<G>, ReplayError> {
        let limits = s.limits();
        s.head(id)?.page(target, target, limits.page)?;
        let header = s.header(id)?;
        header.validate(&limits)?;
        let mut skipped = vec![];
        let mut bound = target;
        let image = loop {
            let Some(image) = s.latest_at_or_before(id, bound)? else {
                break None;
            };
            if image.stream_id != id || image.revision > bound {
                return Err(StoreError::Corrupt.into());
            }
            image.validate(s)?;
            if G::supports(image.state_version) {
                break Some(image);
            }
            skipped.push(image.revision);
            bound = Revision(image.revision.0 - 1);
        };
        Self::simulate(s, id, target, &header, image.as_ref(), skipped)
    }
    fn simulate<G: GameDriver>(
        s: &(impl StreamReader + ?Sized),
        id: StreamId,
        target: Revision,
        header: &StreamHeader,
        image: Option<&Snapshot>,
        skipped: Vec<Revision>,
    ) -> Result<Reconstruction<G>, ReplayError> {
        let limits = s.limits();
        let from = image.map_or(Revision(0), |i| i.revision);
        if image.is_none() && !G::supports(header.state_version) {
            return Err(ReplayError::Driver {
                id,
                offset: from,
                reason: DriverError::Incompatible,
            });
        }
        let mut game = G::restore(header, image).map_err(|reason| ReplayError::Driver {
            id,
            offset: from,
            reason,
        })?;
        let mut last = image.map(|i| i.last_tick);
        let mut prefix = image.map_or_else(|| header.prefix(), |i| i.prefix);
        let mut offset = from;
        while offset < target {
            let page = s.read_range(id, offset, target)?;
            if page.batches.is_empty() || page.batches.len() > limits.page {
                return Err(StoreError::CorruptBatch(id, offset).into());
            }
            for b in page.batches {
                if offset >= target {
                    return Err(StoreError::CorruptBatch(id, offset).into());
                }
                let next = offset
                    .advance(last, &b)
                    .map_err(|_| StoreError::CorruptBatch(id, offset))?;
                b.validate(&limits)?;
                prefix = b.prefix(prefix);
                game.tick(&b, ExecutionMode::Replay)
                    .map_err(|reason| ReplayError::Driver { id, offset, reason })?;
                last = Some(b.tick);
                offset = next;
            }
            if page.next != (offset < target).then_some(offset) {
                return Err(StoreError::CorruptBatch(id, offset).into());
            }
        }
        if s.prefix(id, target)? != prefix {
            return Err(StoreError::CorruptBatch(id, target).into());
        }
        Ok(Reconstruction {
            game,
            from,
            skipped,
        })
    }
}
