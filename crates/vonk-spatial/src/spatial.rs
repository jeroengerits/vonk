//! Shared interfaces and failure modes for spatial storage and queries.
//!
//! A failed update preserves the existing entry. Distinguish invalid inputs
//! from a missing ID before deciding whether to correct a query or insert a new
//! object.

use crate::{BspTree, Bvh, DynamicAabbTree, Octree, QuadTree, RTree, SpatialHash};
use vonk_geometry::{Aabb2, Aabb3};

/// Searches closed bounding boxes independently of the index implementation.
///
/// ```
/// use vonk_geometry::Aabb2;
/// use vonk_math::Point2;
/// use vonk_spatial::{AabbQuery, Bvh, RTree};
///
/// fn nearby(index: &impl AabbQuery<Aabb2>, area: Aabb2) -> Vec<u64> {
///     index.query_aabb(area)
/// }
/// let area = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
/// let fixed = Bvh::<2>::try_new(&[(7, area)])?;
/// let mut moving = RTree::<2>::new();
/// moving.insert(7, area)?;
/// assert_eq!(nearby(&fixed, area), nearby(&moving, area));
/// # Ok::<(), vonk_spatial::SpatialError>(())
/// ```
pub trait AabbQuery<B> {
    /// Returns each ID whose box touches or overlaps `query` once, in unspecified order.
    ///
    /// Test the underlying shapes separately for exact contact.
    #[must_use]
    fn query_aabb(&self, query: B) -> Vec<u64>;
}

/// A searchable box index with unique IDs. Failed mutations leave the index unchanged.
pub trait MutableSpatialIndex<B>: AabbQuery<B> {
    /// Registers a new object.
    ///
    /// # Errors
    /// Returns [`SpatialError::DuplicateId`] for an existing ID or an index-specific
    /// error if the bounds cannot be stored.
    fn insert(&mut self, id: u64, bounds: B) -> Result<(), SpatialError>;

    /// Replaces the box for an existing object.
    ///
    /// # Errors
    /// Returns [`SpatialError::MissingId`] for an unknown ID or an index-specific
    /// error if the bounds cannot be stored.
    fn update(&mut self, id: u64, bounds: B) -> Result<(), SpatialError>;

    /// Removes an object and returns its last box.
    ///
    /// # Errors
    /// Returns [`SpatialError::MissingId`] for an unknown ID.
    fn remove(&mut self, id: u64) -> Result<B, SpatialError>;
}

macro_rules! searchable {
    ($index:ty, $bounds:ty) => {
        impl AabbQuery<$bounds> for $index {
            /// Returns IDs whose stored bounds overlap the closed query box.
            fn query_aabb(&self, query: $bounds) -> Vec<u64> {
                <$index>::query_aabb(self, query)
            }
        }
    };
}

macro_rules! mutable_indexes {
    ($bounds:ty, $($index:ty),+) => {
        $(
            searchable!($index, $bounds);
            impl MutableSpatialIndex<$bounds> for $index {
                /// Adds a new ID and its bounds, preserving duplicate-ID rejection by the underlying index.
                fn insert(&mut self, id: u64, bounds: $bounds) -> Result<(), SpatialError> {
                    <$index>::insert(self, id, bounds)
                }
                /// Replaces bounds for an existing ID using the underlying index's update rules.
                fn update(&mut self, id: u64, bounds: $bounds) -> Result<(), SpatialError> {
                    <$index>::update(self, id, bounds)
                }
                /// Removes an existing ID and returns its last stored object bounds.
                fn remove(&mut self, id: u64) -> Result<$bounds, SpatialError> {
                    <$index>::remove(self, id)
                }
            }
        )+
    };
}

searchable!(Bvh<2>, Aabb2);
searchable!(Bvh<3>, Aabb3);
searchable!(BspTree, Aabb3);
mutable_indexes!(
    Aabb2,
    QuadTree,
    DynamicAabbTree<2>,
    RTree<2>,
    SpatialHash<2>
);
mutable_indexes!(Aabb3, Octree, DynamicAabbTree<3>, RTree<3>, SpatialHash<3>);

/// A spatial operation failed without changing the index.
///
/// Match the variant to distinguish invalid geometry from an ID conflict.
/// The same ID can be used in separate indexes.
///
/// # Examples
///
/// ```
/// use vonk_math::Point2;
/// use vonk_spatial::{KdTree, SpatialError};
///
/// let entries = [(7, Point2::ORIGIN), (7, Point2::new(1., 0.))];
/// assert!(matches!(KdTree::<2>::try_new(&entries), Err(SpatialError::DuplicateId)));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpatialError {
    /// Invalid configuration, partition, nonfinite point or invalid radius.
    InvalidInput,
    /// A coordinate or box lies outside the supported domain.
    OutOfDomain,
    /// A storage or address calculation would overflow.
    SizeOverflow,
    /// An ID is already in use in this index or partition.
    DuplicateId,
    /// No entry has the requested ID.
    MissingId,
}

impl std::fmt::Display for SpatialError {
    /// Describes the rejected spatial input, index operation or capacity requirement.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid spatial configuration or input",
            Self::OutOfDomain => "coordinate or bounds outside the spatial domain",
            Self::SizeOverflow => "spatial storage exceeds the supported range",
            Self::DuplicateId => "spatial ID already in use",
            Self::MissingId => "unknown spatial ID",
        })
    }
}

impl std::error::Error for SpatialError {}
