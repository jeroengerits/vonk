use vonk_checksum::crc32c;
use vonk_session::{Playback, Simulation};

fn header<S: Simulation>(p: &Playback<S>) -> Vec<u8> {
    let (seed, batches) = p.recording();
    let mut bytes = b"VDG1".to_vec();
    for n in [
        S::GAME,
        S::SCHEMA,
        u64::from(S::RULES),
        u64::from(S::RATE),
        seed,
        p.progress().1 as u64,
    ] {
        bytes.extend(n.to_le_bytes());
    }
    let mut crc = 0;
    for batch in batches {
        crc = crc32c(crc, &[batch.len() as u8]);
        for cmd in batch {
            crc = crc32c(crc, &[S::encode(cmd)]);
        }
    }
    bytes.extend(crc.to_le_bytes());
    bytes
}
/// Encodes one canonical state digest per completed tick, or `None` for a count mismatch.
pub fn diagnostics<S: Simulation>(p: &Playback<S>, digests: &[u64]) -> Option<Vec<u8>> {
    if p.progress().1 != digests.len() {
        return None;
    }
    let mut bytes = header(p);
    for d in digests {
        bytes.extend(d.to_le_bytes());
    }
    Some(bytes)
}
/// First difference in the inspected prefix.
#[derive(Debug, PartialEq, Eq)]
pub struct Mismatch {
    /// One-based completed tick.
    pub tick: usize,
    /// Encoded commands in recorded order.
    pub commands: Vec<u8>,
    /// Recorded state digest.
    pub expected: u64,
    /// Reproduced state digest.
    pub actual: u64,
}
/// Independent, cancellable playback with optional per-tick comparison.
pub struct Inspector<S: Simulation> {
    playback: Playback<S>,
    target: usize,
    expected: Option<Vec<u64>>,
    digest: fn(&S::Game) -> u64,
    mismatch: Option<Mismatch>,
}
impl<S: Simulation> Inspector<S> {
    /// Starts at zero. Missing, truncated or unrelated diagnostics disable comparison.
    pub fn new(
        mut playback: Playback<S>,
        bytes: Option<&[u8]>,
        digest: fn(&S::Game) -> u64,
    ) -> Self {
        playback.rewind();
        let expected = bytes.and_then(|b| {
            let data = b.strip_prefix(header(&playback).as_slice())?;
            if data.len() != playback.progress().1.checked_mul(8)? {
                return None;
            }
            Some(
                data.as_chunks::<8>()
                    .0
                    .iter()
                    .copied()
                    .map(u64::from_le_bytes)
                    .collect(),
            )
        });
        Self {
            playback,
            target: 0,
            expected,
            digest,
            mismatch: None,
        }
    }
    /// Whether a complete matching diagnostic stream is available.
    pub fn comparing(&self) -> bool {
        self.expected.is_some()
    }
    /// Borrows the inspected state without affecting the live session.
    pub fn game(&self) -> &S::Game {
        self.playback.game()
    }
    /// Completed ticks and recording length.
    pub fn progress(&self) -> (usize, usize) {
        self.playback.progress()
    }
    /// Stops pending work at the current tick.
    pub fn cancel(&mut self) {
        self.target = self.progress().0;
    }
    /// Requests a prefix, clamping to the recording length. Backward seeks restart at zero.
    pub fn seek(&mut self, tick: usize) {
        let (current, total) = self.progress();
        self.target = tick.min(total);
        if tick < current {
            self.playback.rewind();
            self.mismatch = None;
        }
    }
    /// Applies at most `budget` batches and stops at the first discrepancy.
    pub fn advance(&mut self, budget: usize) {
        for _ in 0..budget {
            let tick = self.progress().0;
            if tick >= self.target || self.mismatch.is_some() {
                break;
            }
            self.playback.step();
            if let Some(values) = &self.expected {
                let expected = values[tick];
                let actual = (self.digest)(self.game());
                if expected != actual {
                    let commands = self
                        .playback
                        .recording()
                        .1
                        .nth(tick)
                        .unwrap_or_default()
                        .iter()
                        .map(S::encode)
                        .collect();
                    self.mismatch = Some(Mismatch {
                        tick: tick + 1,
                        commands,
                        expected,
                        actual,
                    });
                }
            }
        }
    }
    /// Failure that halted playback, cleared by seeking before it.
    pub fn mismatch(&self) -> Option<&Mismatch> {
        self.mismatch.as_ref()
    }
}
