//! Sparse tile layers sharing a tileset of atlas frame indices.
//!
//! Store tile IDs in the map and resolve the frame at draw time. A neighbor edit
//! can change the visible frame even when the tile itself keeps its ID.
//!
//! ```
//! use vonk_tilemap::{Tile, TileMap};
//! let mut map = TileMap::new(10, 5, 2).ok_or("invalid dimensions")?;
//! let tile = map.define(Tile::Static(42));
//! assert!(map.set(0, 3, 2, Some(tile)));
//! assert_eq!(map.frame(0, 3, 2, 0), Some(42));
//! # Ok::<(), &'static str>(())
//! ```
#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use vonk_animation::{Mode, frame};

/// Frame selection rule for a single tileset entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tile {
    /// One atlas index for every tick.
    Static(usize),
    /// Loop using the simulation tick. A zero period holds the first frame.
    Animated {
        /// Atlas indices in playback order. Empty sequences draw nothing.
        frames: Vec<usize>,
        /// Ticks spent on each frame.
        period: u64,
    },
    /// Selects an atlas frame by matching tile IDs on the same layer.
    ///
    /// Add north `1`, east `2`, south `4` and west `8` for matching neighbors.
    /// An isolated tile uses index `0`; a fully surrounded tile uses `15`.
    /// Separate definitions with identical artwork do not connect.
    Auto([usize; 16]),
}

/// Bounded grid with zero-based columns and rows, increasing right and down.
#[derive(Clone, Debug)]
pub struct TileMap {
    width: u32,
    height: u32,
    layers: u32,
    tiles: Vec<Tile>,
    cells: BTreeMap<(u32, u32, u32), usize>,
}

impl TileMap {
    /// Creates an empty map, rejecting zero dimensions or layer count.
    pub fn new(width: u32, height: u32, layers: u32) -> Option<Self> {
        (width > 0 && height > 0 && layers > 0).then(|| Self {
            width,
            height,
            layers,
            tiles: Vec::new(),
            cells: BTreeMap::new(),
        })
    }

    /// Appends a tileset entry and returns its map-local index.
    pub fn define(&mut self, tile: Tile) -> usize {
        let id = self.tiles.len();
        self.tiles.push(tile);
        id
    }

    /// Places or clears a tile. Invalid indices and coordinates leave the map unchanged.
    pub fn set(&mut self, layer: u32, x: u32, y: u32, id: Option<usize>) -> bool {
        if layer >= self.layers || x >= self.width || y >= self.height {
            return false;
        }
        let key = (layer, y, x);
        if let Some(id) = id {
            if id >= self.tiles.len() {
                return false;
            }
            self.cells.insert(key, id);
        } else {
            self.cells.remove(&key);
        }
        true
    }

    /// Visits occupied cells as `(layer, x, y, tile_id)` in layer then row-major order.
    pub fn cells(&self) -> impl Iterator<Item = (u32, u32, u32, usize)> {
        self.cells
            .iter()
            .map(|(&(layer, y, x), &id)| (layer, x, y, id))
    }

    /// Resolves an atlas frame at `tick`, returning `None` for absent or empty tiles.
    ///
    /// Autotiles reflect edits immediately. All instances of an animated tile
    /// use the same tick, so placing another copy does not restart its animation.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_tilemap::{Tile, TileMap};
    ///
    /// let mut map = TileMap::new(2, 1, 1).expect("positive dimensions");
    /// let path = map.define(Tile::Auto(std::array::from_fn(|mask| 100 + mask)));
    /// assert!(map.set(0, 0, 0, Some(path)));
    /// assert_eq!(map.frame(0, 0, 0, 0), Some(100));
    /// assert!(map.set(0, 1, 0, Some(path)));
    /// assert_eq!(map.frame(0, 0, 0, 0), Some(102));
    /// assert_eq!(map.frame(0, 1, 0, 0), Some(108));
    /// ```
    pub fn frame(&self, layer: u32, x: u32, y: u32, tick: u64) -> Option<usize> {
        let id = *self.cells.get(&(layer, y, x))?;
        match &self.tiles[id] {
            Tile::Static(index) => Some(*index),
            Tile::Animated { frames, period } => {
                let count = u32::try_from(frames.len()).ok()?;
                frames
                    .get(frame(tick, *period, count, Mode::Repeat) as usize)
                    .copied()
            }
            Tile::Auto(indices) => {
                let mut mask = 0;
                for (bit, dx, dy) in [(1, 0, -1), (2, 1, 0), (4, 0, 1), (8, -1, 0)] {
                    if let (Some(nx), Some(ny)) =
                        (x.checked_add_signed(dx), y.checked_add_signed(dy))
                        && self.cells.get(&(layer, ny, nx)) == Some(&id)
                    {
                        mask |= bit;
                    }
                }
                Some(indices[mask])
            }
        }
    }
}
