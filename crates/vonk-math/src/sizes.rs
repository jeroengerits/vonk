//! Width, height and depth for pixel grids and continuous geometry.
//!
//! Dimensions follow X, Y, Z order. Construction preserves the supplied values,
//! including negative extents. Check `is_empty` before using a size as a
//! region.

use crate::{Vector2, Vector3};

/// Planar dimensions, in width and height order.
///
/// # Examples
///
/// ```
/// use vonk_math::Size2;
/// let resolution = Size2::new(1920_u32, 1080);
/// assert_eq!(resolution.to_array(), [1920, 1080]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Size2<T = f32> {
    /// Extent along X.
    pub width: T,
    /// Extent along Y.
    pub height: T,
}

/// Spatial dimensions, in width, height and depth order.
///
/// # Examples
///
/// ```
/// use vonk_math::Size3;
/// let grid = Size3::new(64, 32, 0);
/// assert!(grid.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Size3<T = f32> {
    /// Extent along X.
    pub width: T,
    /// Extent along Y.
    pub height: T,
    /// Extent along Z.
    pub depth: T,
}

macro_rules! dimensions {
    ($size:ident, $vector:ident, $count:literal, $($field:ident: $axis:ident),+) => {
        impl<T> $size<T> {
            /// Preserves all dimensions, including negative values.
            pub const fn new($($field: T),+) -> Self {
                Self { $($field),+ }
            }

            /// Reads dimensions in axis order.
            pub fn from_array(values: [T; $count]) -> Self {
                let [$($field),+] = values;
                Self::new($($field),+)
            }

            /// Returns dimensions in axis order.
            pub fn to_array(self) -> [T; $count] {
                [$(self.$field),+]
            }

            /// A size is empty if any dimension is zero, negative or NaN.
            ///
            /// Uses `T::default()` as zero. Positive infinity counts as positive.
            pub fn is_empty(&self) -> bool
            where
                T: Default + PartialOrd,
            {
                let zero = T::default();
                !($(self.$field > zero)&&+)
            }
        }

        impl $size<f32> {
            /// Uses the signed vector components as dimensions without taking absolute values.
            pub const fn from_vector(vector: $vector) -> Self {
                Self::new($(vector.$axis),+)
            }

            /// Expresses the dimensions as an offset from one corner to the opposite corner.
            pub const fn to_vector(self) -> $vector {
                $vector::new($(self.$field),+)
            }
        }
    };
}

dimensions!(Size2, Vector2, 2, width: x, height: y);
dimensions!(Size3, Vector3, 3, width: x, height: y, depth: z);
