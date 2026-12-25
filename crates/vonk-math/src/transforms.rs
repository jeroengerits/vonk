//! Local scale, rotation and translation, applied in that order.
//!
//! Local scale acts along the original axes. Translation is expressed in
//! the destination frame, so neither the scale nor the rotation affects it.
//!
//! Use `then` to describe operations in application order. The resulting affine
//! map retains shear when a rotation mixes axes with different scales.

use crate::{Affine2, Affine3, Matrix2, Matrix3, Radians, UnitQuaternion, Vector2, Vector3};

/// A 2D transform with independent local axis scales. Defaults to [`Transform2::IDENTITY`].
///
/// [`Self::then`] returns an affine map. Rotating a nonuniform
/// scale before applying another scale can introduce shear.
///
/// # Examples
///
/// ```
/// use vonk_math::{Point2, Radians, Transform2, Vector2};
///
/// let turn = Radians::from_degrees(90.0);
/// let transform = Transform2::new(Vector2::X, turn, Vector2::new(2.0, 3.0));
/// let point = transform.transform_point(Point2::new(1.0, 0.0));
/// assert!(point.to_vector().abs_diff_eq(Vector2::new(1.0, 2.0), 1e-6));
/// let direction = transform.transform_vector(Vector2::X);
/// assert!(direction.abs_diff_eq(2.0 * Vector2::Y, 1e-6));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Transform2 {
    /// Position of the transformed origin.
    pub translation: Vector2,
    /// Counterclockwise rotation about the local origin.
    pub rotation: Radians,
    /// Local scale factors. Negative values reflect the corresponding axes.
    pub scale: Vector2,
}

impl Transform2 {
    /// Returns the equivalent affine map, with scale applied before rotation.
    pub fn to_affine(self) -> Affine2 {
        let rotation = Matrix2::from_angle(self.rotation);
        Affine2::new(
            rotation * Matrix2::from_diagonal(self.scale),
            self.translation,
        )
    }
}

/// A 3D transform with independent local axis scales. Defaults to [`Transform3::IDENTITY`].
///
/// [`Self::then`] returns an affine map. Rotating a nonuniform
/// scale before applying another scale can introduce shear.
///
/// # Examples
///
/// ```
/// use vonk_math::{Point3, Radians, Transform3, UnitQuaternion, Vector3};
///
/// let turn = UnitQuaternion::from_rotation_y(Radians::from_degrees(90.0));
/// let transform = Transform3::new(Vector3::Y, turn, Vector3::ONE);
/// let direction = transform.transform_vector(Vector3::Z);
/// assert!(direction.abs_diff_eq(Vector3::X, 1e-6));
/// let point = transform.transform_point(Point3::new(0., 0., 1.));
/// assert!(point.to_vector().abs_diff_eq(Vector3::X + Vector3::Y, 1e-6));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Transform3 {
    /// Position of the transformed origin.
    pub translation: Vector3,
    /// Right-handed rotation about the local origin.
    pub rotation: UnitQuaternion,
    /// Local scale factors. Negative values reflect the corresponding axes.
    pub scale: Vector3,
}

impl Transform3 {
    /// Returns the equivalent affine map, with scale applied before rotation.
    pub fn to_affine(self) -> Affine3 {
        let rotation = self.rotation.to_matrix3();
        Affine3::new(
            rotation * Matrix3::from_diagonal(self.scale),
            self.translation,
        )
    }
}

macro_rules! composition {
    ($map:ident, $transform:ident, $affine:ident, $matrix:ident, $vector:ident, $rotation:ident) => {
        impl $map {
            /// Applies this map first, then `next`, retaining any resulting shear.
            ///
            /// For affine maps `a.then(b)` equals `b * a`.
            pub fn then(self, next: impl Into<$affine>) -> $affine {
                next.into() * $affine::from(self)
            }

            /// Translates in output coordinates after this map.
            pub fn then_translate(self, offset: $vector) -> $affine {
                self.then($affine::new($matrix::IDENTITY, offset))
            }

            /// Translates in input coordinates before this map.
            pub fn pre_translate(self, offset: $vector) -> $affine {
                $affine::new($matrix::IDENTITY, offset).then(self)
            }

            /// Rotates about the output origin after this map.
            pub fn then_rotate(self, rotation: $rotation) -> $affine {
                self.then($transform::new($vector::ZERO, rotation, $vector::ONE))
            }

            /// Rotates about the input origin before this map.
            pub fn pre_rotate(self, rotation: $rotation) -> $affine {
                $transform::new($vector::ZERO, rotation, $vector::ONE).then(self)
            }

            /// Scales along the output axes after this map.
            pub fn then_scale(self, scale: $vector) -> $affine {
                self.then($affine::new($matrix::from_diagonal(scale), $vector::ZERO))
            }

            /// Scales along the input axes before this map.
            pub fn pre_scale(self, scale: $vector) -> $affine {
                $affine::new($matrix::from_diagonal(scale), $vector::ZERO).then(self)
            }
        }
    };
}

/// Shares construction and application of local transforms.
macro_rules! impl_transform {
    ($transform:ident, $affine:ident, $matrix:ident, $vector:ident, $rotation:ident,
     $neutral:ident, $point:ident, $direction:ident) => {
        impl From<$transform> for $affine {
            /// Converts local scale, rotation and translation into a single affine map.
            fn from(value: $transform) -> Self {
                value.to_affine()
            }
        }

        composition!($transform, $transform, $affine, $matrix, $vector, $rotation);
        composition!($affine, $transform, $affine, $matrix, $vector, $rotation);

        impl $transform {
            /// No translation or rotation and unit scale on every axis.
            pub const IDENTITY: Self = Self::new($vector::ZERO, $rotation::$neutral, $vector::ONE);

            /// Stores translation, rotation and scale. Zero scale collapses an axis.
            pub const fn new(translation: $vector, rotation: $rotation, scale: $vector) -> Self {
                Self {
                    translation,
                    rotation,
                    scale,
                }
            }

            /// Scales and rotates a point, then adds the translation.
            pub fn $point(self, point: $vector) -> $vector {
                self.to_affine().$point(point)
            }

            /// Scales and rotates a direction, ignoring translation.
            pub fn $direction(self, vector: $vector) -> $vector {
                self.to_affine().$direction(vector)
            }
        }

        impl Default for $transform {
            /// Returns unit scale and identity rotation with zero translation.
            fn default() -> Self {
                Self::IDENTITY
            }
        }
    };
}

impl_transform!(
    Transform2,
    Affine2,
    Matrix2,
    Vector2,
    Radians,
    ZERO,
    transform_point2,
    transform_vector2
);
impl_transform!(
    Transform3,
    Affine3,
    Matrix3,
    Vector3,
    UnitQuaternion,
    IDENTITY,
    transform_point3,
    transform_vector3
);
