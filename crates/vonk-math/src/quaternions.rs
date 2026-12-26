//! Quaternion arithmetic and normalized rotations in three dimensions.
//!
//! Use `Quaternion` for component arithmetic and `UnitQuaternion` to apply
//! rotations. Both use `[x, y, z, w]` order. Only the unit type defaults to the
//! identity rotation.

use crate::Vector4;
use std::ops::{Add, Div, Mul, Neg, Sub};

pub use unit_quaternion::UnitQuaternion;

/// A quaternion with imaginary components `x`, `y`, `z` and scalar component `w`.
///
/// Defaults to [`Quaternion::ZERO`]. Multiplication uses the Hamilton product,
/// so operand order matters. Use [`Self::try_normalize`] to obtain a rotation.
///
/// # Examples
///
/// ```
/// use vonk_math::{Quaternion, Vector3};
///
/// let q = Quaternion::new(0.0, 0.0, 2.0, 2.0);
/// assert_eq!(q * q.conjugate(), Quaternion::IDENTITY * 8.0);
/// let rotation = q.try_normalize().ok_or("invalid quaternion")?;
/// assert!((rotation * Vector3::X).abs_diff_eq(Vector3::Y, 1e-6));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[must_use]
pub struct Quaternion(Vector4);

impl Quaternion {
    /// All four components are zero. This value has no inverse.
    pub const ZERO: Self = Self(Vector4::ZERO);
    /// Multiplicative identity with scalar part one.
    pub const IDENTITY: Self = Self(Vector4::W);

    /// Creates a quaternion from its imaginary components and scalar part.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self(Vector4::new(x, y, z, w))
    }

    /// Reads components in `[x, y, z, w]` order.
    pub const fn from_array(values: [f32; 4]) -> Self {
        Self(Vector4::from_array(values))
    }

    /// Writes components in `[x, y, z, w]` order.
    pub const fn to_array(self) -> [f32; 4] {
        self.0.to_array()
    }

    /// Compares each component using an absolute tolerance.
    pub fn abs_diff_eq(self, other: Self, tolerance: f32) -> bool {
        self.0.abs_diff_eq(other.0, tolerance)
    }

    /// Negates the imaginary part and preserves the scalar part.
    pub const fn conjugate(self) -> Self {
        let [x, y, z, w] = self.to_array();
        Self::new(-x, -y, -z, w)
    }

    /// Returns the sum of all four corresponding component products.
    pub fn dot(self, other: Self) -> f32 {
        self.0.dot(other.0)
    }

    /// Returns the squared norm, which can round to zero or infinity.
    pub fn length_squared(self) -> f32 {
        self.0.length_squared()
    }

    /// Returns the norm, rounding to `f32` after taking the square root.
    pub fn length(self) -> f32 {
        self.0.length()
    }

    /// Normalizes a finite, nonzero quaternion to a [`UnitQuaternion`].
    ///
    /// Returns `None` for zero or nonfinite inputs. A finite input can
    /// still be normalized when [`Self::length_squared`] rounds to infinity.
    pub fn try_normalize(self) -> Option<UnitQuaternion> {
        UnitQuaternion::try_from_quaternion(self)
    }

    /// Divides the conjugate by the squared norm. Returns `None` for zero,
    /// non-finite inputs or a result outside the finite `f32` range.
    pub fn try_inverse(self) -> Option<Self> {
        let squared = self.0.dot_wide(self.0);
        if squared == 0.0 || !squared.is_finite() {
            return None;
        }
        let values = self
            .conjugate()
            .to_array()
            .map(|v| (f64::from(v) / squared) as f32);
        let inverse = Self::from_array(values);
        inverse.0.is_finite().then_some(inverse)
    }
}

impl Add for Quaternion {
    type Output = Self;

    /// Adds all four raw components without normalizing the result.
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Quaternion {
    type Output = Self;

    /// Subtracts all four raw components in operand order.
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Neg for Quaternion {
    type Output = Self;

    /// Reverses all component signs; this differs from conjugation.
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f32> for Quaternion {
    type Output = Self;

    /// Scales all four components, including the scalar part.
    fn mul(self, rhs: f32) -> Self {
        Self(self.0 * rhs)
    }
}

impl Div<f32> for Quaternion {
    type Output = Self;

    /// Divides all four components without imposing unit length.
    fn div(self, rhs: f32) -> Self {
        Self(self.0 / rhs)
    }
}

impl Mul for Quaternion {
    type Output = Self;

    /// Computes the ordered Hamilton product of the raw quaternions.
    fn mul(self, rhs: Self) -> Self {
        let [x, y, z, w] = self.to_array().map(f64::from);
        let [a, b, c, d] = rhs.to_array().map(f64::from);
        Self::new(
            (w * a + x * d + y * c - z * b) as f32,
            (w * b + y * d + z * a - x * c) as f32,
            (w * c + z * d + x * b - y * a) as f32,
            (w * d - x * a - y * b - z * c) as f32,
        )
    }
}

mod unit_quaternion {
    //! Right-handed rotations with a normalized quaternion representation.

    use super::Quaternion;
    use crate::{Matrix3, Radians, Vector3};
    use std::ops::Mul;

    /// A three-dimensional rotation represented by a unit-length quaternion.
    ///
    /// Defaults to [`UnitQuaternion::IDENTITY`]. `a * b` applies `b` first.
    /// Multiplying by a [`Vector3`] rotates it about the origin. Equality compares
    /// components, so opposite quaternions can be unequal and still rotate vectors
    /// identically. Use [`Self::rotation_eq`] to accept either sign and
    /// [`Quaternion::try_normalize`] to convert raw components.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::{Radians, UnitQuaternion, Vector3};
    ///
    /// let angle = Radians::from_degrees(90.0);
    /// let turn = UnitQuaternion::try_from_axis_angle(2.0 * Vector3::Z, angle)
    ///     .ok_or("invalid axis or angle")?;
    /// assert!((turn * Vector3::X).abs_diff_eq(Vector3::Y, 1e-6));
    /// assert!((turn.inverse() * Vector3::Y).abs_diff_eq(Vector3::X, 1e-6));
    /// # Ok::<(), &'static str>(())
    /// ```
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[must_use]
    pub struct UnitQuaternion(Quaternion);

    impl UnitQuaternion {
        /// The rotation that leaves every vector unchanged.
        pub const IDENTITY: Self = Self(Quaternion::IDENTITY);

        /// Normalizes a raw quaternion, rejecting zero length and nonfinite components.
        pub(super) fn try_from_quaternion(value: Quaternion) -> Option<Self> {
            value.0.try_normalize().map(|unit| Self(Quaternion(unit)))
        }

        /// Creates a right-handed rotation around an axis of any finite nonzero
        /// length. Returns `None` for a zero axis or any non-finite input.
        pub fn try_from_axis_angle(axis: Vector3, angle: Radians) -> Option<Self> {
            let axis = axis.try_normalize()?;
            let (sin, cos) = (angle * 0.5).sin_cos();
            Quaternion((axis * sin).extend(cos)).try_normalize()
        }

        /// Rotates about the x-axis, taking positive y toward positive z.
        ///
        /// # Panics
        ///
        /// Panics for a non-finite angle. Use [`Self::try_from_axis_angle`] for unchecked input.
        pub fn from_rotation_x(angle: Radians) -> Self {
            Self::try_from_axis_angle(Vector3::X, angle).expect("rotation angle must be finite")
        }

        /// Rotates about the y-axis, taking positive z toward positive x.
        ///
        /// # Panics
        ///
        /// Panics for a non-finite angle. Use [`Self::try_from_axis_angle`] for unchecked input.
        pub fn from_rotation_y(angle: Radians) -> Self {
            Self::try_from_axis_angle(Vector3::Y, angle).expect("rotation angle must be finite")
        }

        /// Rotates about the z-axis, taking positive x toward positive y.
        ///
        /// # Panics
        ///
        /// Panics for a non-finite angle. Use [`Self::try_from_axis_angle`] for unchecked input.
        pub fn from_rotation_z(angle: Radians) -> Self {
            Self::try_from_axis_angle(Vector3::Z, angle).expect("rotation angle must be finite")
        }

        /// Returns the underlying quaternion in its current sign convention.
        pub const fn to_quaternion(self) -> Quaternion {
            self.0
        }

        /// Reverses the rotation by conjugating the unit quaternion.
        pub const fn inverse(self) -> Self {
            Self(self.0.conjugate())
        }

        /// Returns the rotation matrix acting on column vectors.
        pub fn to_matrix3(self) -> Matrix3 {
            let Quaternion(q) = self.0;
            let [x, y, z, w] = q.to_array().map(f64::from);
            // Account for rounding when the normalized components were stored as f32.
            let s = 2.0 / q.dot_wide(q);
            Matrix3::from_array([
                [
                    (1.0 - s * (y * y + z * z)) as f32,
                    (s * (x * y - w * z)) as f32,
                    (s * (x * z + w * y)) as f32,
                ],
                [
                    (s * (x * y + w * z)) as f32,
                    (1.0 - s * (x * x + z * z)) as f32,
                    (s * (y * z - w * x)) as f32,
                ],
                [
                    (s * (x * z - w * y)) as f32,
                    (s * (y * z + w * x)) as f32,
                    (1.0 - s * (x * x + y * y)) as f32,
                ],
            ])
        }
    }

    impl Default for UnitQuaternion {
        /// Returns the identity spatial rotation.
        fn default() -> Self {
            Self::IDENTITY
        }
    }

    impl Mul for UnitQuaternion {
        type Output = Self;

        /// Composes right operand first and restores the unit-length invariant.
        fn mul(self, rhs: Self) -> Self {
            // Renormalize to keep repeated compositions from accumulating scale.
            (self.0 * rhs.0)
                .try_normalize()
                .expect("the product of two unit quaternions is finite and nonzero")
        }
    }

    impl Mul<Vector3> for UnitQuaternion {
        type Output = Vector3;

        /// Rotates a spatial direction without translating it.
        fn mul(self, rhs: Vector3) -> Vector3 {
            self.to_matrix3() * rhs
        }
    }
}
