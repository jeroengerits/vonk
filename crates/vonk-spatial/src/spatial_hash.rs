//! Moving closed boxes indexed by the uniform cells they touch.
//!
//! Buckets narrow the search. Exact box tests exclude unrelated entries in a
//! shared bucket, and a box spanning several buckets still contributes its ID
//! only once.

use crate::grids::Lattice;
use crate::{SpatialError, SpatialError::*};
use std::collections::{HashMap, HashSet, hash_map::Entry as BucketEntry};
use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3, Scalar};

// Bound both per-object bucket storage and the work of enumerating empty space.
const BUCKET_LIMIT: i64 = 4096;

#[derive(Debug, Clone, Copy)]
struct Span<const D: usize> {
    min: [i32; D],
    max: [i32; D],
}

impl<const D: usize> Span<D> {
    /// Returns an inclusive cell range if its indices fit and it stays within the bucket budget.
    fn new(lattice: Lattice<D>, min: [Scalar; D], max: [Scalar; D]) -> Option<Self> {
        let min = lattice.signed(min).ok()?;
        let max = lattice.signed(max).ok()?;
        let mut budget = BUCKET_LIMIT;
        for (lo, hi) in min.into_iter().zip(max) {
            let length = i64::from(hi) - i64::from(lo) + 1;
            debug_assert!(length > 0);
            budget /= length;
            if budget == 0 {
                return None;
            }
        }
        Some(Self { min, max })
    }

    /// Visits every cell of the inclusive range once.
    fn for_each(self, mut visit: impl FnMut([i32; D])) {
        let mut cell = self.min;
        loop {
            visit(cell);
            let Some(axis) = (0..D).find(|&i| cell[i] < self.max[i]) else {
                return;
            };
            cell[..axis].copy_from_slice(&self.min[..axis]);
            cell[axis] += 1;
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Entry<const D: usize> {
    min: [Scalar; D],
    max: [Scalar; D],
    span: Option<Span<D>>,
}

impl<const D: usize> Entry<D> {
    /// Computes the squared distance from a center to the closed object bounds.
    fn distance_squared(&self, center: [f64; D]) -> f64 {
        center
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let nearest = x.clamp(f64::from(self.min[i]), f64::from(self.max[i]));
                (x - nearest).powi(2)
            })
            .sum()
    }
}

/// A mutable 2D or 3D index of closed boxes keyed by caller-assigned IDs.
///
/// Each box occupies every bucket from its minimum through its maximum cell.
/// Boxes spanning over 4096 buckets or exceeding signed `i32` coordinates are
/// checked on every query. Queries exceeding those limits scan all entries.
/// For shapes represented by boxes, check each candidate against the shape.
///
/// # Examples
///
/// ```
/// use vonk_geometry::BoundingVolume;
/// use vonk_math::Point2;
/// use vonk_spatial::SpatialHash;
/// let mut index = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.)?;
/// let point = Point2::new(3., 4.);
/// index.insert(7, point.bounding_volume().ok_or(vonk_spatial::SpatialError::InvalidInput)?)?;
/// assert_eq!(index.within_radius(Point2::ORIGIN, 5.)?, [7]);
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
///
/// ```compile_fail,E0599
/// let _ = vonk_spatial::SpatialHash::<1>::try_new(vonk_math::Point2::ORIGIN, 1.);
/// ```
///
/// ```
/// let index = vonk_spatial::SpatialHash::<3>::try_new(vonk_math::Point3::ORIGIN, 1.)?;
/// assert!(index.is_empty());
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
///
/// ```compile_fail,E0308
/// let index = vonk_spatial::SpatialHash::<2>::try_new(vonk_math::Point3::ORIGIN, 1.);
/// ```
#[derive(Debug, Clone)]
pub struct SpatialHash<const D: usize> {
    lattice: Lattice<D>,
    entries: HashMap<u64, Entry<D>>,
    buckets: HashMap<[i32; D], HashSet<u64>>,
    overflow: HashSet<u64>,
}

impl<const D: usize> SpatialHash<D> {
    /// Associates an object with the buckets intersecting its bounds or the overflow set.
    fn link(&mut self, id: u64, min: [Scalar; D], max: [Scalar; D]) {
        let span = Span::new(self.lattice, min, max);
        if let Some(span) = span {
            span.for_each(|key| {
                let inserted = self.buckets.entry(key).or_default().insert(id);
                debug_assert!(inserted);
            });
        } else {
            self.overflow.insert(id);
        }
        self.entries.insert(id, Entry { min, max, span });
    }

    /// Removes an object's bucket references and returns its stored entry.
    ///
    /// # Errors
    ///
    /// Reports a missing object ID.
    fn unlink(&mut self, id: u64) -> Result<Entry<D>, SpatialError> {
        let entry = self.entries.remove(&id).ok_or(MissingId)?;
        if let Some(span) = entry.span {
            span.for_each(|key| {
                let BucketEntry::Occupied(mut bucket) = self.buckets.entry(key) else {
                    unreachable!("live entry has a bucket");
                };
                let removed = bucket.get_mut().remove(&id);
                debug_assert!(removed);
                if bucket.get().is_empty() {
                    bucket.remove();
                }
            });
        } else {
            let removed = self.overflow.remove(&id);
            debug_assert!(removed);
        }
        debug_assert!(
            !self.entries.is_empty() || (self.buckets.is_empty() && self.overflow.is_empty())
        );
        Ok(entry)
    }

    /// Collects matches directly from the object table for queries without a usable cell range.
    fn scan(&self, matches: impl Fn(&Entry<D>) -> bool) -> Vec<u64> {
        self.entries
            .iter()
            .filter_map(|(&id, entry)| matches(entry).then_some(id))
            .collect()
    }

    /// Filters bucket and overflow candidates and returns matching IDs without duplicates.
    fn query(
        &self,
        min: [Scalar; D],
        max: [Scalar; D],
        matches: impl Fn(&Entry<D>) -> bool,
    ) -> Vec<u64> {
        let Some(span) = Span::new(self.lattice, min, max) else {
            return self.scan(matches);
        };
        let mut candidates = HashSet::<u64>::new();
        span.for_each(|key| {
            if let Some(bucket) = self.buckets.get(&key) {
                candidates.extend(bucket);
            }
        });
        candidates
            .into_iter()
            .chain(self.overflow.iter().copied())
            .filter(|id| matches(&self.entries[id]))
            .collect()
    }
}

macro_rules! spatial_hash {
    ($d:literal, $point:ident, $bounds:ident) => {
        impl Entry<$d> {
            /// Reconstructs the exact stored box for filtering coarse bucket candidates.
            fn bounds(&self) -> $bounds {
                $bounds::try_new($point::from_array(self.min), $point::from_array(self.max))
                    .expect("stored corners come from a valid box")
            }
        }

        impl SpatialHash<$d> {
            /// Creates an empty index with `origin` at the lower corner of bucket zero.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for nonfinite data or nonpositive width.
            pub fn try_new(origin: $point, width: Scalar) -> Result<Self, SpatialError> {
                Ok(Self {
                    lattice: Lattice::new(origin.to_array(), width)?,
                    entries: HashMap::new(),
                    buckets: HashMap::new(),
                    overflow: HashSet::new(),
                })
            }

            /// Returns the number of live IDs, including oversized boxes.
            pub fn len(&self) -> usize {
                self.entries.len()
            }

            /// Returns whether the index has no live IDs.
            pub fn is_empty(&self) -> bool {
                self.entries.is_empty()
            }

            /// Returns the original box for `id`, or `None` for an unknown ID.
            pub fn bounds(&self, id: u64) -> Option<$bounds> {
                self.entries.get(&id).map(Entry::<$d>::bounds)
            }

            /// Adds a box, allowing coincident boxes with distinct IDs.
            ///
            /// # Errors
            /// Returns [`DuplicateId`] if the ID is already in use.
            pub fn insert(&mut self, id: u64, bounds: $bounds) -> Result<(), SpatialError> {
                if self.entries.contains_key(&id) {
                    return Err(DuplicateId);
                }
                self.link(id, bounds.min().to_array(), bounds.max().to_array());
                Ok(())
            }

            /// Replaces the box for a live ID, moving it between buckets as needed.
            ///
            /// # Errors
            /// Returns [`MissingId`] for an unknown ID.
            pub fn update(&mut self, id: u64, bounds: $bounds) -> Result<(), SpatialError> {
                self.unlink(id)?;
                self.link(id, bounds.min().to_array(), bounds.max().to_array());
                Ok(())
            }

            /// Removes and returns a box, freeing its ID for reuse.
            ///
            /// # Errors
            /// Returns [`MissingId`] for an unknown ID.
            pub fn remove(&mut self, id: u64) -> Result<$bounds, SpatialError> {
                Ok(self.unlink(id)?.bounds())
            }

            /// Returns each ID whose box touches or overlaps `query` once, in arbitrary order.
            pub fn query_aabb(&self, query: $bounds) -> Vec<u64> {
                self.query(query.min().to_array(), query.max().to_array(), |entry| {
                    entry.bounds().intersects(query)
                })
            }

            /// Returns IDs within `radius` of `center` once each, in arbitrary order.
            ///
            /// Compares squared distances to the closed boxes in `f64`, including equality.
            /// A zero radius finds every box containing the center. A query
            /// that extends beyond the indexable grid can require a full scan.
            ///
            /// # Errors
            /// Returns [`InvalidInput`] for nonfinite data or a negative radius.
            pub fn within_radius(
                &self,
                center: $point,
                radius: Scalar,
            ) -> Result<Vec<u64>, SpatialError> {
                if !center.to_vector().is_finite() || !radius.is_finite() || radius < 0. {
                    return Err(InvalidInput);
                }
                let point = $bounds::try_new(center, center).ok_or(InvalidInput)?;
                let center = center.to_array().map(f64::from);
                let radius = f64::from(radius);
                // A gap just beyond the radius can round to equality in f64.
                // Enclose that rounding interval before narrowing the search box.
                let extent = if radius == 0. { 0. } else { radius.next_up() };
                let matches = |entry: &Entry<$d>| entry.distance_squared(center) <= radius * radius;
                let Some(bounds) = point.try_expanded(extent) else {
                    return Ok(self.scan(matches));
                };
                Ok(self.query(bounds.min().to_array(), bounds.max().to_array(), matches))
            }
        }
    };
}
spatial_hash!(2, Point2, Aabb2);
spatial_hash!(3, Point3, Aabb3);
