//! Uniform cells with dense or sparse storage.
//!
//! Each world position maps to a cell through the origin and cell width. The
//! lower face belongs to the cell and the upper face to its neighbor. Dense
//! storage varies X fastest.

use crate::{SpatialError, SpatialError::*};
use std::collections::HashMap;
use vonk_math::{Point2, Point3, Scalar};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Lattice<const D: usize> {
    origin: [f64; D],
    width: f64,
}

impl<const D: usize> Lattice<D> {
    /// Defines a lattice with a finite origin and positive finite cell width.
    ///
    /// # Errors
    ///
    /// Rejects nonfinite parameters or a nonpositive width.
    pub(crate) fn new(origin: [Scalar; D], width: Scalar) -> Result<Self, SpatialError> {
        if !origin.into_iter().all(Scalar::is_finite) || !width.is_finite() || width <= 0. {
            return Err(InvalidInput);
        }
        Ok(Self {
            origin: origin.map(f64::from),
            width: f64::from(width),
        })
    }

    /// Maps a finite position to half-open cell coordinates in the requested integer type.
    ///
    /// # Errors
    ///
    /// Rejects invalid coordinates and indices outside the requested type's range.
    fn cell<I: TryFrom<i128> + Default + Copy>(
        &self,
        point: [Scalar; D],
    ) -> Result<[I; D], SpatialError> {
        if !point.into_iter().all(Scalar::is_finite) {
            return Err(InvalidInput);
        }
        let mut cell = [I::default(); D];
        for (i, x) in point.into_iter().enumerate() {
            let index = floor_cell(f64::from(x), self.origin[i], self.width)?;
            cell[i] = I::try_from(index).map_err(|_| OutOfDomain)?;
        }
        Ok(cell)
    }

    /// Maps a position to the signed cell coordinates used by the spatial hash.
    ///
    /// # Errors
    ///
    /// Rejects nonfinite positions and coordinates outside the signed grid domain.
    pub(crate) fn signed(&self, point: [Scalar; D]) -> Result<[i32; D], SpatialError> {
        self.cell(point)
    }
}

/// Identifies the half-open cell owning a coordinate, including points on a lattice face.
///
/// # Errors
///
/// Reports out of domain when the cell index is outside the supported range.
fn floor_cell(x: f64, origin: f64, width: f64) -> Result<i128, SpatialError> {
    let offset = x - origin;
    let nearest = (offset / width).round();
    if nearest.abs() > (1u128 << usize::BITS.max(32)) as f64 {
        return Err(OutOfDomain);
    }
    // FastTwoSum recovers the part of x - origin lost when the face rounds
    // onto the point. Keep it separate until the final sign comparison.
    let error = if x.abs() >= origin.abs() {
        (x - offset) - origin
    } else {
        (-origin - offset) + x
    };
    let remainder = (-nearest).mul_add(width, offset);
    // Beyond 2^53 a single f64 spacing spans multiple dense cells. Recover
    // the low integer bits before deciding which side of the face owns x.
    let low = ((remainder + error) / width).round();
    let below = (-low).mul_add(width, remainder) < -error;
    Ok(nearest as i128 + low as i128 - i128::from(below))
}

/// Computes the storage length required by a nonempty dense grid.
///
/// # Errors
///
/// Rejects zero dimensions and a product that overflows the addressable size.
pub(crate) fn cell_count<const D: usize>(size: [usize; D]) -> Result<usize, SpatialError> {
    if size.contains(&0) {
        return Err(InvalidInput);
    }
    size.into_iter()
        .try_fold(1usize, usize::checked_mul)
        .ok_or(SizeOverflow)
}

/// Returns the flat cell index with the first dimension varying fastest.
///
/// # Errors
///
/// Reports an out-of-domain coordinate.
fn offset<const D: usize>(size: [usize; D], cell: [usize; D]) -> Result<usize, SpatialError> {
    let mut index = 0usize;
    for (length, coordinate) in size.into_iter().zip(cell).rev() {
        if coordinate >= length {
            return Err(OutOfDomain);
        }
        // The constructor checked the full product, which bounds every stride.
        index = index * length + coordinate;
    }
    Ok(index)
}

/// Uniform grid storing only occupied signed cells, in two or three dimensions.
///
/// # Examples
///
/// ```
/// use vonk_math::Point2;
/// use vonk_spatial::SparseGrid;
/// let mut grid = SparseGrid::<_, 2>::try_new(Point2::ORIGIN, 2.)?;
/// grid.insert(grid.cell(Point2::new(-0.5, 0.))?, "rock");
/// assert_eq!(grid.get([-1, 0]), Some(&"rock"));
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
///
/// ```
/// let grid = vonk_spatial::SparseGrid::<u8, 3>::try_new(vonk_math::Point3::ORIGIN, 1.)?;
/// assert_eq!(grid.cell(vonk_math::Point3::ORIGIN)?, [0; 3]);
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
///
/// ```compile_fail,E0599
/// let _ = vonk_spatial::SparseGrid::<u8, 4>::try_new(vonk_math::Point3::ORIGIN, 1.);
/// ```
#[derive(Debug, Clone)]
pub struct SparseGrid<T, const D: usize> {
    lattice: Lattice<D>,
    values: HashMap<[i32; D], T>,
}

macro_rules! grids {
    ($grid:ident, $point:ident, $d:literal) => {
        /// A bounded uniform grid with X varying fastest in storage.
        #[derive(Debug, Clone)]
        pub struct $grid<T> {
            pub(crate) size: [usize; $d],
            lattice: Lattice<$d>,
            values: Vec<T>,
        }

        impl<T> $grid<T> {
            /// Takes ownership of one value per cell, starting at the lower corner `origin`.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for a zero dimension, wrong value count, nonfinite
            /// origin or nonpositive or nonfinite width. A size product exceeding `usize`
            /// returns [`SizeOverflow`].
            pub fn try_new(
                size: [usize; $d],
                origin: $point,
                width: Scalar,
                values: Vec<T>,
            ) -> Result<Self, SpatialError> {
                if cell_count(size)? != values.len() {
                    return Err(InvalidInput);
                }
                let lattice = Lattice::new(origin.to_array(), width)?;
                Ok(Self {
                    size,
                    lattice,
                    values,
                })
            }

            /// Finds the zero-based cell containing `point`, including lower faces only.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for a nonfinite point and [`OutOfDomain`] outside
            /// the grid, including its outer upper faces.
            pub fn cell(&self, point: $point) -> Result<[usize; $d], SpatialError> {
                let cell = self.lattice.cell(point.to_array())?;
                offset(self.size, cell)?;
                Ok(cell)
            }

            /// Borrows the value at `cell`.
            ///
            /// # Errors
            /// Returns [`OutOfDomain`] if any coordinate reaches or exceeds its dimension.
            pub fn get(&self, cell: [usize; $d]) -> Result<&T, SpatialError> {
                let index = offset(self.size, cell)?;
                debug_assert!(index < self.values.len());
                Ok(&self.values[index])
            }

            /// Borrows the value at `cell` for modification.
            ///
            /// # Errors
            /// Returns [`OutOfDomain`] if any coordinate reaches or exceeds its dimension.
            pub fn get_mut(&mut self, cell: [usize; $d]) -> Result<&mut T, SpatialError> {
                let index = offset(self.size, cell)?;
                Ok(&mut self.values[index])
            }

            /// Borrows all values in storage order, with X varying fastest.
            pub fn iter(&self) -> std::slice::Iter<'_, T> {
                self.values.iter()
            }
        }

        impl<T> SparseGrid<T, $d> {
            /// Creates an empty grid with `origin` at the lower corner of cell zero.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for nonfinite data or nonpositive width.
            pub fn try_new(origin: $point, width: Scalar) -> Result<Self, SpatialError> {
                let lattice = Lattice::new(origin.to_array(), width)?;
                Ok(Self {
                    lattice,
                    values: HashMap::new(),
                })
            }

            /// Finds the signed cell containing `point`, including lower faces only.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for a nonfinite point and [`OutOfDomain`] if
            /// any resulting coordinate lies outside the `i32` range.
            pub fn cell(&self, point: $point) -> Result<[i32; $d], SpatialError> {
                self.lattice.signed(point.to_array())
            }

            /// Borrows the value at `cell`, or returns `None` for an empty cell.
            pub fn get(&self, cell: [i32; $d]) -> Option<&T> {
                self.values.get(&cell)
            }

            /// Borrows an occupied cell for modification without inserting on a miss.
            pub fn get_mut(&mut self, cell: [i32; $d]) -> Option<&mut T> {
                self.values.get_mut(&cell)
            }

            /// Stores `value`, returning the displaced value if present.
            pub fn insert(&mut self, cell: [i32; $d], value: T) -> Option<T> {
                self.values.insert(cell, value)
            }

            /// Empties `cell`, returning its previous value if present.
            pub fn remove(&mut self, cell: [i32; $d]) -> Option<T> {
                self.values.remove(&cell)
            }

            /// Borrows occupied values with their cell coordinates in arbitrary order.
            pub fn iter(&self) -> impl Iterator<Item = ([i32; $d], &T)> {
                self.values.iter().map(|(&cell, value)| (cell, value))
            }
        }
    };
}
grids!(Grid2, Point2, 2);
grids!(Grid3, Point3, 3);
