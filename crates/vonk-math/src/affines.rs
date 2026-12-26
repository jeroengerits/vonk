//! Affine maps retain shear when composing rotations with nonuniform scales.
//!
//! The last column of the homogeneous matrix holds the translation.
//! Points have homogeneous weight one and directions have weight zero.
//!
//! Use an affine map for a hierarchy of scaled objects. Rotating a child under
//! a stretched parent can skew its axes, which a single rotation and diagonal
//! scale cannot express.

use crate::{Matrix2, Matrix3, Matrix4, Vector2, Vector3, Vector4};
use std::ops::Mul;

/// A 2D linear map followed by a translation. Defaults to [`Affine2::IDENTITY`].
///
/// Convert a [`crate::Transform2`] to this form to compose it with other maps.
/// The product `a * b` applies `b` first and can include shear.
///
/// # Examples
///
/// ```
/// use vonk_math::{Affine2, Matrix2, Point2, Vector2};
///
/// let shear = Matrix2::new(Vector2::new(1.0, 2.0), Vector2::Y);
/// let map = Affine2::new(shear, Vector2::X);
/// assert_eq!(map.transform_point(Point2::new(0., 1.)), Point2::new(3., 1.));
/// assert_eq!(map.transform_vector(Vector2::Y), Vector2::new(2., 1.));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Affine2 {
    /// Linear part, including any rotation, scale or shear.
    pub linear: Matrix2,
    /// Position of the transformed origin.
    pub translation: Vector2,
}

/// A 3D linear map followed by a translation. Defaults to [`Affine3::IDENTITY`].
///
/// Convert a [`crate::Transform3`] to this form to compose it with other maps.
/// The product `a * b` applies `b` first and can include shear.
///
/// # Examples
///
/// ```
/// use vonk_math::{Affine3, Matrix3, Point3, Vector3};
///
/// let map = Affine3::new(Matrix3::from_diagonal(Vector3::splat(2.0)), Vector3::Z);
/// let start = Point3::new(1., 0., 0.);
/// let point = map.transform_point(start);
/// assert_eq!(point, Point3::new(2.0, 0.0, 1.0));
/// let inverse = map.try_inverse().ok_or("map is not invertible")?;
/// assert_eq!(inverse.transform_point(point), start);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Affine3 {
    /// Linear part, including any rotation, scale or shear.
    pub linear: Matrix3,
    /// Position of the transformed origin.
    pub translation: Vector3,
}

impl Affine2 {
    /// Returns the homogeneous matrix with translation in the last column.
    pub const fn to_matrix3(self) -> Matrix3 {
        let [x, y] = self.linear.rows;
        Matrix3::new(
            x.extend(self.translation.x),
            y.extend(self.translation.y),
            Vector3::Z,
        )
    }

    /// Applies the linear map and translation to a point.
    pub fn transform_point2(self, point: Vector2) -> Vector2 {
        self.to_matrix3().transform_point2(point)
    }
}

impl Affine3 {
    /// Returns the homogeneous matrix with translation in the last column.
    pub const fn to_matrix4(self) -> Matrix4 {
        let [x, y, z] = self.linear.rows;
        Matrix4::new(
            x.extend(self.translation.x),
            y.extend(self.translation.y),
            z.extend(self.translation.z),
            Vector4::W,
        )
    }

    /// Applies the linear map and translation to a point.
    pub fn transform_point3(self, point: Vector3) -> Vector3 {
        self.to_matrix4().transform_point3(point)
    }
}

/// Shares composition and inversion across both dimensions.
macro_rules! impl_affine {
    ($affine:ident, $matrix:ident, $vector:ident, $point:ident, $direction:ident) => {
        impl $affine {
            /// Leaves points and directions unchanged.
            pub const IDENTITY: Self = Self::new($matrix::IDENTITY, $vector::ZERO);

            /// Creates a map that applies `linear` first and `translation` last.
            pub const fn new(linear: $matrix, translation: $vector) -> Self {
                Self {
                    linear,
                    translation,
                }
            }

            /// Applies only the linear part to a direction.
            pub fn $direction(self, vector: $vector) -> $vector {
                self.linear * vector
            }

            /// Reverses the map, including its translation.
            ///
            /// For `p ↦ A p + t`, the inverse translation is `-A⁻¹ t`.
            /// Returns `None` if the linear part cannot be inverted or
            /// either translation is nonfinite.
            pub fn try_inverse(self) -> Option<Self> {
                if !self.translation.is_finite() {
                    return None;
                }
                let linear = self.linear.try_inverse()?;
                let translation = -(linear * self.translation);
                translation
                    .is_finite()
                    .then_some(Self::new(linear, translation))
            }
        }

        impl Default for $affine {
            /// Returns the identity linear map with no translation.
            fn default() -> Self {
                Self::IDENTITY
            }
        }

        impl Mul for $affine {
            type Output = Self;

            /// Composes affine maps, applying the right operand to the input first.
            fn mul(self, rhs: Self) -> Self {
                Self::new(self.linear * rhs.linear, self.$point(rhs.translation))
            }
        }
    };
}

impl_affine!(
    Affine2,
    Matrix2,
    Vector2,
    transform_point2,
    transform_vector2
);
impl_affine!(
    Affine3,
    Matrix3,
    Vector3,
    transform_point3,
    transform_vector3
);
