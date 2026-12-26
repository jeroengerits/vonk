#![doc = include_str!("../README.md")]

use std::collections::{BTreeMap, BTreeSet};

/// Signed `(x, y)` coordinates measured in whole chunks.
pub type ChunkKey = (i32, i32);

/// A sparse grid of square chunks with one payload per loaded key.
#[derive(Debug, Clone)]
pub struct ChunkMap<T> {
    side: i32,
    loaded: BTreeMap<ChunkKey, T>,
    dirty: BTreeSet<ChunkKey>,
}

impl<T> ChunkMap<T> {
    /// Creates an empty map, returning `None` for zero or negative side lengths in cells.
    pub fn new(side: i32) -> Option<Self> {
        (side > 0).then(|| Self {
            side,
            loaded: BTreeMap::new(),
            dirty: BTreeSet::new(),
        })
    }

    /// Splits a world cell into its chunk key and local `(x, y)` offset.
    ///
    /// Each offset lies in `0..side`, even for negative cells. The chunk may be unloaded.
    #[must_use]
    pub fn locate(&self, (x, y): (i32, i32)) -> (ChunkKey, (i32, i32)) {
        (
            (x.div_euclid(self.side), y.div_euclid(self.side)),
            (x.rem_euclid(self.side), y.rem_euclid(self.side)),
        )
    }

    /// Marks `key` dirty and stores `payload`, returning any previous payload.
    pub fn load(&mut self, key: ChunkKey, payload: T) -> Option<T> {
        self.dirty.insert(key);
        self.loaded.insert(key, payload)
    }

    /// Borrows a loaded payload without marking it dirty, or returns `None`.
    pub fn get(&self, key: ChunkKey) -> Option<&T> {
        self.loaded.get(&key)
    }

    /// Marks a loaded key dirty even if the caller never writes through the borrow.
    ///
    /// An unloaded key returns `None` and leaves pending changes intact.
    pub fn get_mut(&mut self, key: ChunkKey) -> Option<&mut T> {
        let payload = self.loaded.get_mut(&key)?;
        self.dirty.insert(key);
        Some(payload)
    }

    /// Removes a loaded payload and marks its key dirty for cache eviction.
    ///
    /// Returns `None` without changing the map if the chunk was already absent.
    pub fn unload(&mut self, key: ChunkKey) -> Option<T> {
        let payload = self.loaded.remove(&key)?;
        self.dirty.insert(key);
        Some(payload)
    }

    /// Clears pending changes and returns each affected key once, sorted by x then y.
    ///
    /// Loaded payloads remain available through [`Self::get`]. An unload followed by
    /// a reload before this call yields a single key with the latest payload available.
    pub fn drain_dirty(&mut self) -> Vec<ChunkKey> {
        std::mem::take(&mut self.dirty).into_iter().collect()
    }
}
