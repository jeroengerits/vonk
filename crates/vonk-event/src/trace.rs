//! Compare observations from two deterministic event runs.
use crate::{Sequence, Step};
use std::collections::BTreeMap;

/// One game-encoded observation. Exclude runtime identity and wall time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceEntry {
    /// Stable game topic number.
    pub topic: u64,
    /// Visibility boundary.
    pub step: Step,
    /// Topic-local sequence including the checkpoint's prefix count.
    pub sequence: Sequence,
    /// Canonical game bytes.
    pub payload: Vec<u8>,
}
/// First discrepancy in stable topic order, including a length mismatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Difference {
    /// Stable topic.
    pub topic: u64,
    /// Zero-based index within that topic in the compared slice.
    pub index: usize,
}
/// Compares FIFO order independently per type, ignoring cross-type interleaving.
pub fn first_difference(expected: &[TraceEntry], actual: &[TraceEntry]) -> Option<Difference> {
    let mut groups = BTreeMap::<_, [Vec<_>; 2]>::new();
    for (side, records) in [expected, actual].into_iter().enumerate() {
        for r in records {
            groups.entry(r.topic).or_default()[side].push(r)
        }
    }
    for (topic, [a, b]) in groups {
        if let Some(index) = a.iter().zip(&b).position(|(x, y)| x != y) {
            return Some(Difference { topic, index });
        }
        if a.len() != b.len() {
            return Some(Difference {
                topic,
                index: a.len().min(b.len()),
            });
        }
    }
    None
}
