use crate::SpatialError;
use std::collections::{BTreeMap, btree_map::Entry};
use vonk_geometry::Aabb2;
use vonk_math::Point2;

/// A mutable set of closed boxes, sorted along X when pairs are requested.
///
/// Each query costs O(n log n + k + p log p) for k X-axis candidates
/// and p reported pairs.
#[derive(Clone, Debug, Default)]
pub struct SweepAndPrune<const D: usize>
where
    [(); D]: crate::spatial::Planar,
{
    bounds: BTreeMap<u64, [[f32; 2]; 2]>,
}

impl SweepAndPrune<2> {
    /// Associates a new ID with a closed box.
    ///
    /// # Errors
    /// Returns [`SpatialError::DuplicateId`] without replacing the old box.
    pub fn insert(&mut self, id: u64, bounds: Aabb2) -> Result<(), SpatialError> {
        let Entry::Vacant(slot) = self.bounds.entry(id) else {
            return Err(SpatialError::DuplicateId);
        };
        slot.insert([bounds.min().to_array(), bounds.max().to_array()]);
        Ok(())
    }
    /// Replaces the box for an existing ID.
    ///
    /// # Errors
    /// Returns [`SpatialError::MissingId`] for an unknown ID.
    pub fn update(&mut self, id: u64, bounds: Aabb2) -> Result<(), SpatialError> {
        *self.bounds.get_mut(&id).ok_or(SpatialError::MissingId)? =
            [bounds.min().to_array(), bounds.max().to_array()];
        Ok(())
    }
    /// Removes an ID and returns its previous box.
    ///
    /// # Errors
    /// Returns [`SpatialError::MissingId`] for an unknown ID.
    ///
    /// # Panics
    /// Panics if stored coordinates no longer form a valid box. Both insertion
    /// and replacement require a validated [`Aabb2`], preserving this invariant.
    pub fn remove(&mut self, id: u64) -> Result<Aabb2, SpatialError> {
        let [lo, hi] = self.bounds.remove(&id).ok_or(SpatialError::MissingId)?;
        Ok(
            Aabb2::try_new(Point2::from_array(lo), Point2::from_array(hi))
                .expect("stored bounds came from a valid AABB"),
        )
    }

    /// Returns touching and overlapping pairs in ascending ID order, smaller ID first.
    ///
    /// # Panics
    /// Panics if an endpoint cannot be ordered. The [`Aabb2`] inputs guarantee
    /// finite coordinates, including for boxes with zero width or height.
    #[must_use]
    pub fn overlapping_pairs(&self) -> Vec<(u64, u64)> {
        let mut events = Vec::with_capacity(self.bounds.len() * 2);
        for (&id, b) in &self.bounds {
            events.push((b[0][0], false, id));
            events.push((b[1][0], true, id));
        }
        // Starts precede ends at equal coordinates, including opposite signed zeros.
        events.sort_unstable_by(|a, b| a.partial_cmp(b).expect("AABB coordinates are finite"));
        let mut active = BTreeMap::<u64, &[[f32; 2]; 2]>::new();
        let mut pairs = Vec::new();
        for (_, end, id) in events {
            if end {
                active.remove(&id);
                continue;
            }
            let a = &self.bounds[&id];
            for (&other, b) in &active {
                if a[0][1] <= b[1][1] && b[0][1] <= a[1][1] {
                    pairs.push((id.min(other), id.max(other)));
                }
            }
            active.insert(id, a);
        }
        pairs.sort_unstable();
        pairs
    }
}
