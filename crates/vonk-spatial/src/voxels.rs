//! Integer voxel storage with half-open region queries.
//!
//! A stored zero occupies a cell. Clearing the cell removes the value. Region
//! visits skip empty cells and exclude the upper bound along each axis.

use crate::grids::cell_count;
use crate::{Grid3, SpatialError, SpatialError::*};
use vonk_math::Point3;

/// Validates a half-open voxel region and reports whether it contains any cells.
///
/// # Errors
///
/// Rejects reversed bounds and endpoints outside the grid.
fn nonempty_region(
    size: [usize; 3],
    min: [usize; 3],
    max: [usize; 3],
) -> Result<bool, SpatialError> {
    if (0..3).any(|i| min[i] > size[i] || max[i] > size[i]) {
        return Err(OutOfDomain);
    }
    if (0..3).any(|i| min[i] > max[i]) {
        return Err(InvalidInput);
    }
    Ok((0..3).all(|i| min[i] < max[i]))
}

/// A bounded 3D grid with independent occupancy for every voxel.
///
/// # Examples
///
/// ```
/// use vonk_spatial::VoxelGrid;
/// let mut grid = VoxelGrid::try_new([2, 4, 8])?;
/// grid.set([1, 0, 0], 0)?;
/// assert_eq!(grid.get([1, 0, 0])?, Some(&0));
/// assert_eq!(grid.get([0, 0, 0])?, None);
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
#[derive(Debug, Clone)]
pub struct VoxelGrid<T> {
    cells: Grid3<Option<T>>,
}

impl<T> VoxelGrid<T> {
    /// Allocates an empty volume with zero-based coordinates and the given axis lengths.
    ///
    /// # Errors
    /// Returns [`InvalidInput`] for a zero dimension or [`SizeOverflow`] if the
    /// volume cannot be represented or its storage cannot be reserved.
    pub fn try_new(size: [usize; 3]) -> Result<Self, SpatialError> {
        let count = cell_count(size)?;
        let mut values = Vec::new();
        values.try_reserve_exact(count).map_err(|_| SizeOverflow)?;
        values.resize_with(count, || None);
        Ok(Self {
            cells: Grid3::try_new(size, Point3::ORIGIN, 1., values)?,
        })
    }

    /// Borrows an occupied voxel or returns `None` for an empty voxel.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the volume.
    pub fn get(&self, cell: [usize; 3]) -> Result<Option<&T>, SpatialError> {
        Ok(self.cells.get(cell)?.as_ref())
    }

    /// Stores `value`, returning the displaced value if present.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the volume.
    pub fn set(&mut self, cell: [usize; 3], value: T) -> Result<Option<T>, SpatialError> {
        Ok(self.cells.get_mut(cell)?.replace(value))
    }

    /// Empties a voxel, returning its previous value if present.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the volume.
    pub fn clear(&mut self, cell: [usize; 3]) -> Result<Option<T>, SpatialError> {
        Ok(self.cells.get_mut(cell)?.take())
    }

    /// Visits occupied voxels in `[min, max)` with X varying fastest, then Y, then Z.
    ///
    /// Empty ranges visit nothing. The exclusive maximum can equal the volume size.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for endpoints beyond the size or [`InvalidInput`]
    /// for a reversed range. Validation precedes all callbacks.
    pub fn visit<'a>(
        &'a self,
        min: [usize; 3],
        max: [usize; 3],
        mut callback: impl FnMut([usize; 3], &'a T),
    ) -> Result<(), SpatialError> {
        if nonempty_region(self.cells.size, min, max)? {
            for z in min[2]..max[2] {
                for y in min[1]..max[1] {
                    for x in min[0]..max[0] {
                        let cell = [x, y, z];
                        if let Some(value) = self.get(cell)? {
                            callback(cell, value);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// A sparse cube of side length `2^depth`, with storage along occupied paths.
///
/// # Examples
///
/// ```
/// use vonk_spatial::SparseVoxelOctree;
/// let mut cube = SparseVoxelOctree::try_new(20)?;
/// cube.set([1_000_000, 2, 0], "ore")?;
/// let mut hits = Vec::new();
/// cube.visit([0; 3], [1 << 20; 3], |p, &value| hits.push((p, value)))?;
/// assert_eq!(hits, [([1_000_000, 2, 0], "ore")]);
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
#[derive(Debug, Clone)]
pub struct SparseVoxelOctree<T> {
    side: usize,
    root: Node<T>,
}

#[derive(Debug, Clone)]
enum Node<T> {
    Empty,
    Branch(Box<[Self; 8]>),
    Occupied(Box<T>),
}

/// Packs the selected bit of each coordinate into its child index.
fn octant([x, y, z]: [usize; 3], bit: usize) -> usize {
    usize::from(x & bit != 0) | (usize::from(y & bit != 0) << 1) | (usize::from(z & bit != 0) << 2)
}

impl<T> Node<T> {
    /// Replaces or clears one voxel and returns its previous value, pruning empty branches.
    fn replace(&mut self, cell: [usize; 3], side: usize, value: Option<T>) -> Option<T> {
        if side == 1 {
            let next = value.map_or(Self::Empty, |v| Self::Occupied(Box::new(v)));
            return match std::mem::replace(self, next) {
                Self::Occupied(v) => Some(*v),
                Self::Empty => None,
                Self::Branch(_) => unreachable!("a unit voxel cannot have children"),
            };
        }
        if matches!(self, Self::Empty) {
            value.as_ref()?;
            *self = Self::Branch(Box::new([const { Self::Empty }; 8]));
        }
        let Self::Branch(children) = self else {
            unreachable!("only a unit voxel can store a value");
        };
        let half = side / 2;
        let previous = children[octant(cell, half)].replace(cell, half, value);
        if children.iter().all(|node| matches!(node, Self::Empty)) {
            *self = Self::Empty;
        }
        previous
    }

    /// Tests whether any occupied voxel remains beneath this node.
    fn has_value(&self) -> bool {
        match self {
            Self::Empty => false,
            Self::Occupied(_) => true,
            Self::Branch(children) => children.iter().any(Self::has_value),
        }
    }

    /// Reports occupied cells within the query region using absolute grid coordinates.
    fn visit<'a>(
        &'a self,
        origin: [usize; 3],
        side: usize,
        min: [usize; 3],
        max: [usize; 3],
        callback: &mut impl FnMut([usize; 3], &'a T),
    ) {
        match self {
            Self::Empty => {}
            Self::Occupied(value) => callback(origin, value),
            Self::Branch(children) => {
                let half = side / 2;
                for (index, child) in children.iter().enumerate() {
                    if matches!(child, Self::Empty) {
                        continue;
                    }
                    let lower = std::array::from_fn(|i| origin[i] + ((index >> i) & 1) * half);
                    if (0..3).all(|i| lower[i] < max[i] && min[i] < lower[i] + half) {
                        child.visit(lower, half, min, max, callback);
                    }
                }
            }
        }
    }
}

impl<T> SparseVoxelOctree<T> {
    /// Creates an empty zero-based cube. Depth zero holds a single voxel.
    ///
    /// # Errors
    /// Returns [`SizeOverflow`] if `depth` reaches or exceeds `usize::BITS`.
    pub fn try_new(depth: u32) -> Result<Self, SpatialError> {
        let side = 1usize.checked_shl(depth).ok_or(SizeOverflow)?;
        Ok(Self {
            side,
            root: Node::Empty,
        })
    }

    /// Checks that the requested coordinate lies inside the octree's root cube.
    ///
    /// # Errors
    ///
    /// Reports an out-of-domain cell.
    fn validate(&self, cell: [usize; 3]) -> Result<(), SpatialError> {
        if cell.into_iter().any(|x| x >= self.side) {
            return Err(OutOfDomain);
        }
        Ok(())
    }

    /// Borrows an occupied voxel or returns `None` for an empty voxel.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the cube.
    pub fn get(&self, cell: [usize; 3]) -> Result<Option<&T>, SpatialError> {
        self.validate(cell)?;
        let mut node = &self.root;
        let mut side = self.side;
        loop {
            match node {
                Node::Empty => return Ok(None),
                Node::Occupied(value) => return Ok(Some(value)),
                Node::Branch(children) => {
                    side /= 2;
                    node = &children[octant(cell, side)];
                }
            }
        }
    }

    /// Stores `value`, returning the displaced value if present.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the cube.
    pub fn set(&mut self, cell: [usize; 3], value: T) -> Result<Option<T>, SpatialError> {
        self.validate(cell)?;
        Ok(self.root.replace(cell, self.side, Some(value)))
    }

    /// Removes a voxel and prunes empty branches, returning its previous value if present.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for a coordinate outside the cube.
    pub fn clear(&mut self, cell: [usize; 3]) -> Result<Option<T>, SpatialError> {
        self.validate(cell)?;
        let previous = self.root.replace(cell, self.side, None);
        debug_assert_eq!(matches!(self.root, Node::Empty), !self.root.has_value());
        Ok(previous)
    }

    /// Visits each occupied voxel in `[min, max)` once in unspecified order.
    ///
    /// Empty ranges visit nothing. The exclusive maximum can equal the side length.
    ///
    /// # Errors
    /// Returns [`OutOfDomain`] for endpoints beyond the cube or [`InvalidInput`]
    /// for a reversed range. Validation precedes all callbacks.
    pub fn visit<'a>(
        &'a self,
        min: [usize; 3],
        max: [usize; 3],
        mut callback: impl FnMut([usize; 3], &'a T),
    ) -> Result<(), SpatialError> {
        if nonempty_region([self.side; 3], min, max)? {
            self.root.visit([0; 3], self.side, min, max, &mut callback);
        }
        Ok(())
    }
}
