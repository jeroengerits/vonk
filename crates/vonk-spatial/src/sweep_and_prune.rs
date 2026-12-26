use crate::SpatialError;
use std::collections::{BTreeMap, btree_map::Entry};
use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};

/// A mutable set of closed boxes, sorted along X when pairs are requested.
///
/// Each query costs O(n log n + k + p log p) for k X-axis candidates
/// and p reported pairs. Use dimensions 2 or 3.
#[derive(Clone, Debug, Default)]
pub struct SweepAndPrune<const D: usize> {
    bounds: BTreeMap<u64, [[f32; D]; 2]>,
}

macro_rules! sweep {
    ($d:literal,$a:ident,$p:ident) => {
        impl SweepAndPrune<$d> {
            /// Associates a new ID with a closed box.
            ///
            /// # Errors
            /// Returns [`SpatialError::DuplicateId`] without replacing the old box.
            pub fn insert(&mut self, id: u64, bounds: $a) -> Result<(), SpatialError> {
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
            pub fn update(&mut self, id: u64, bounds: $a) -> Result<(), SpatialError> {
                *self.bounds.get_mut(&id).ok_or(SpatialError::MissingId)? =
                    [bounds.min().to_array(), bounds.max().to_array()];
                Ok(())
            }
            /// Removes an ID and returns its previous box.
            ///
            /// # Errors
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn remove(&mut self, id: u64) -> Result<$a, SpatialError> {
                let [lo, hi] = self.bounds.remove(&id).ok_or(SpatialError::MissingId)?;
                Ok($a::try_new($p::from_array(lo), $p::from_array(hi))
                    .expect("stored bounds came from a valid AABB"))
            }

            /// Returns touching and overlapping pairs in ascending ID order, smaller ID first.
            #[must_use]
            pub fn overlapping_pairs(&self) -> Vec<(u64, u64)> {
                let mut events = Vec::with_capacity(self.bounds.len() * 2);
                for (&id, b) in &self.bounds {
                    events.push((b[0][0], false, id));
                    events.push((b[1][0], true, id));
                }
                // Starts precede ends at equal coordinates, including opposite signed zeros.
                events.sort_unstable_by(|a, b| {
                    a.partial_cmp(b).expect("AABB coordinates are finite")
                });
                let mut active = BTreeMap::<u64, &[[f32; $d]; 2]>::new();
                let mut pairs = Vec::new();
                for (_, end, id) in events {
                    if end {
                        active.remove(&id);
                        continue;
                    }
                    let a = &self.bounds[&id];
                    for (&other, b) in &active {
                        if (1..$d).all(|i| a[0][i] <= b[1][i] && b[0][i] <= a[1][i]) {
                            pairs.push((id.min(other), id.max(other)));
                        }
                    }
                    active.insert(id, a);
                }
                pairs.sort_unstable();
                pairs
            }
        }
    };
}
sweep!(2, Aabb2, Point2);
sweep!(3, Aabb3, Point3);
