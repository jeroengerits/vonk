//! Component comparisons for values affected by floating-point rounding.
//!
//! Use an absolute tolerance for quantities near zero, a relative bound for
//! values spanning several scales, and ULPs to compare adjacent
//! representations. Quaternion components can differ in sign for the same
//! rotation.

use crate::*;

/// Compares corresponding components within a floating-point tolerance.
///
/// NaNs never match. Infinities match only themselves, and signed zeros
/// compare equal. Use a finite, nonnegative tolerance for each bound.
///
/// # Examples
///
/// ```
/// use vonk_math::{ApproxEq, Vector2};
///
/// let measured = Vector2::new(1_000.1, 0.000_001);
/// let expected = Vector2::new(1_000.0, 0.0);
/// assert!(measured.relative_eq(expected, 1e-5, 1e-3));
/// assert!(!measured.abs_diff_eq(expected, 1e-5));
/// ```
pub trait ApproxEq: Copy {
    /// Uses `1e-6` for both absolute and relative tolerances.
    #[must_use]
    fn approx_eq(self, rhs: Self) -> bool {
        self.relative_eq(rhs, 1e-6, 1e-6)
    }
    /// Checks that each absolute difference is at most `tol`.
    #[must_use]
    fn abs_diff_eq(self, rhs: Self, tol: f32) -> bool {
        self.relative_eq(rhs, tol, 0.)
    }
    /// Accepts each error up to `max(abs, rel * max(|a|, |b|))`.
    #[must_use]
    fn relative_eq(self, rhs: Self, abs: f32, rel: f32) -> bool;
    /// Allows at most `steps` representable values' worth of distance per component.
    ///
    /// The smallest positive and negative subnormals are two steps apart.
    #[must_use]
    fn ulps_eq(self, rhs: Self, steps: u32) -> bool;
}
impl ApproxEq for f32 {
    /// Compares scalar values using absolute or relative error and rejects invalid tolerances.
    fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
        if !a.is_finite() || !r.is_finite() || a < 0. || r < 0. {
            return false;
        }
        self == b
            || (self.is_finite()
                && b.is_finite()
                && ((self - b).abs() <= a
                    || (self as f64 - b as f64).abs() <= r as f64 * self.abs().max(b.abs()) as f64))
    }
    /// Measures representable steps with both signed zeros sharing one position.
    fn ulps_eq(self, b: Self, n: u32) -> bool {
        // Signed magnitudes put both zeros at the same position while
        // preserving one step between adjacent finite values.
        let key = |v: f32| {
            let k = v.abs().to_bits() as i32;
            if v.is_sign_negative() { -k } else { k }
        };
        self == b || (self.is_finite() && b.is_finite() && key(self).abs_diff(key(b)) <= n)
    }
}
macro_rules! compare {
    ($ty:ty,$parts:expr) => {
        impl ApproxEq for $ty {
            /// Checks every represented component using the scalar tolerance contract.
            fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
                ($parts)(self)
                    .into_iter()
                    .zip(($parts)(b))
                    .all(|(x, y)| x.relative_eq(y, a, r))
            }
            /// Requires each represented component to meet the ULP bound independently.
            fn ulps_eq(self, b: Self, n: u32) -> bool {
                ($parts)(self)
                    .into_iter()
                    .zip(($parts)(b))
                    .all(|(x, y)| x.ulps_eq(y, n))
            }
        }
    };
}
pub(crate) use compare;
compare!(Vector2, Vector2::to_array);
compare!(Vector3, Vector3::to_array);
compare!(Vector4, Vector4::to_array);
compare!(Matrix2, |x: Matrix2| x.rows);
compare!(Matrix3, |x: Matrix3| x.rows);
compare!(Matrix4, |x: Matrix4| x.rows);
compare!(Quaternion, Quaternion::to_array);
compare!(UnitQuaternion, |x: UnitQuaternion| [x.to_quaternion()]);
compare!(Radians, |x: Radians| [x.to_radians()]);
compare!(Scale2, |x: Scale2| [x.0]);
compare!(Scale3, |x: Scale3| [x.0]);
compare!(Polar, |x: Polar| [x.radius(), x.angle().to_radians()]);
compare!(Spherical, |x: Spherical| [
    x.radius(),
    x.azimuth().to_radians(),
    x.elevation().to_radians()
]);
compare!(Cylindrical, |x: Cylindrical| [
    x.planar().radius(),
    x.planar().angle().to_radians(),
    x.height()
]);
compare!(DualQuaternion, |x: DualQuaternion| [x.real(), x.dual()]);
compare!(OrthonormalBasis2, OrthonormalBasis2::axes);
compare!(OrthonormalBasis3, OrthonormalBasis3::axes);
compare!(Projection3, |x: Projection3| [x.to_matrix4()]);
compare!(AxisAngle, |x: AxisAngle| x
    .axis()
    .into_inner()
    .extend(x.angle().to_radians())
    .to_array());
compare!(Isometry2, |x: Isometry2| x
    .translation
    .extend(x.rotation.angle().to_radians())
    .to_array());
compare!(Isometry3, |x: Isometry3| [
    x.translation.extend(0.),
    Vector4::from_array(x.rotation.to_quaternion().to_array())
]);
compare!(Similarity2, |x: Similarity2| [
    x.translation.x,
    x.translation.y,
    x.rotation.angle().to_radians(),
    x.scale
]);
compare!(Similarity3, |x: Similarity3| [
    x.translation.extend(x.scale),
    Vector4::from_array(x.rotation.to_quaternion().to_array())
]);
impl ApproxEq for EulerAngles {
    /// Requires matching Euler order before comparing the three angles by tolerance.
    fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
        self.order() == b.order()
            && self
                .angles()
                .into_iter()
                .zip(b.angles())
                .all(|(x, y)| x.relative_eq(y, a, r))
    }
    /// Requires matching Euler order and checks the ULP distance for each angle.
    fn ulps_eq(self, b: Self, n: u32) -> bool {
        self.order() == b.order()
            && self
                .angles()
                .into_iter()
                .zip(b.angles())
                .all(|(x, y)| x.ulps_eq(y, n))
    }
}
compare!(Affine2, |x: Affine2| [x.to_matrix3()]);
compare!(Affine3, |x: Affine3| [x.to_matrix4()]);
compare!(Transform2, |x: Transform2| [
    x.translation.x,
    x.translation.y,
    x.rotation.to_radians(),
    x.scale.x,
    x.scale.y
]);
compare!(Transform3, |x: Transform3| [
    x.translation.extend(0.),
    Vector4::from_array(x.rotation.to_quaternion().to_array()),
    x.scale.extend(0.)
]);
