//! Compare points or times and persist personal records.
//!
//! Use `Order::Lowest` for elapsed time and `Order::Highest` for points. Keep
//! the same order when recording a personal best and displaying its rank.
//!
//! ```
//! use vonk_score::{rank,Order};
//! assert_eq!(rank(&[10,20,20],Order::Highest,15),3);
//! ```
#![forbid(unsafe_code)]
#[cfg(feature = "persistence")]
pub use persistence::{load, record};
/// Direction of improvement for a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// More points win.
    Highest,
    /// Shorter times win.
    Lowest,
}
impl Order {
    fn better(self, a: u64, b: u64) -> bool {
        match self {
            Self::Highest => a > b,
            Self::Lowest => a < b,
        }
    }
}
/// Computes one-based competition rank. Equal scores share a place.
pub fn rank(scores: &[u64], order: Order, value: u64) -> usize {
    1 + scores.iter().filter(|&&s| order.better(s, value)).count()
}
#[cfg(feature = "persistence")]
mod persistence {
    use super::Order;
    use std::{io, path::Path};
    /// Loads a version-one 64-bit record for this game, if present.
    ///
    /// # Errors
    /// Rejects foreign or malformed records and propagates read errors.
    pub fn load(path: &Path, tag: [u8; 4]) -> io::Result<Option<u64>> {
        let limit = vonk_serialization::encoded_size(size_of::<u64>())
            .ok_or(io::ErrorKind::InvalidInput)?;
        let Some(bytes) = vonk_storage::read(path, limit as u64)? else {
            return Ok(None);
        };
        let payload = vonk_serialization::decode(&bytes, tag, 8)
            .and_then(|f| f.upgrade(1, &[], 8))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let value = payload
            .as_ref()
            .try_into()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid score length"))?;
        Ok(Some(u64::from_le_bytes(value)))
    }
    /// Stores the first score or a strict improvement under a file lock.
    ///
    /// # Errors
    /// Propagates [`load`], encoding, locking and replacement errors.
    pub fn record(path: &Path, tag: [u8; 4], order: Order, value: u64) -> io::Result<()> {
        vonk_storage::update(path, || {
            if load(path, tag)?.is_some_and(|best| !order.better(value, best)) {
                return Ok(None);
            }
            vonk_serialization::encode(tag, 1, &value.to_le_bytes(), 8)
                .map(Some)
                .map_err(io::Error::other)
        })
    }
}
