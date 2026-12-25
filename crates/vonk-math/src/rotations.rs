//! Planar rotations and interpolation.

use crate::*;
use std::ops::Mul;

/// A planar rotation with positive angles measured counterclockwise.
///
/// Unlike [`Radians`], a rotation discards complete revolutions.
/// Products apply the right operand first.
///
/// # Examples
///
/// ```
/// use vonk_math::{ApproxEq, Radians, Rotation2, Vector2};
///
/// let turn = Rotation2::try_new(Radians::from_degrees(90.0)).ok_or("invalid angle")?;
/// assert!((turn * Vector2::X).approx_eq(Vector2::Y));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[must_use]
pub struct Rotation2(Radians);
impl Rotation2 {
    /// Default rotation.
    pub const IDENTITY: Self = Self(Radians::ZERO);
    /// Rejects nonfinite angles. Reduces large inputs via sine and cosine.
    pub fn try_new(a: Radians) -> Option<Self> {
        let x = a.to_radians();
        if !x.is_finite() {
            return None;
        }
        let (s, c) = a.sin_cos();
        Some(Self(if x.abs() <= PI {
            a.normalize_angle()
        } else {
            Radians::new(s.atan2(c)).normalize_angle()
        }))
    }
    /// Signed principal angle.
    pub const fn angle(self) -> Radians {
        self.0
    }
    /// Reverses this rotation.
    pub fn inverse(self) -> Self {
        Self((-self.0).normalize_angle())
    }
    /// Row-stored matrix acting on column vectors.
    pub fn to_matrix2(self) -> Matrix2 {
        Matrix2::from_angle(self.0)
    }
    /// Accepts proper orthogonal matrices to absolute tolerance 1e-5.
    pub fn try_from_matrix2(m: Matrix2) -> Option<Self> {
        let a = Self::rotation_between(Vector2::X, m.transpose().rows[0])?;
        m.abs_diff_eq(a.to_matrix2(), 1e-5).then_some(a)
    }
    /// Shortest rotation between nonzero finite directions, choosing −π for opposites.
    pub fn rotation_between(a: Vector2, b: Vector2) -> Option<Self> {
        let (a, b) = (a.try_normalize()?, b.try_normalize()?);
        // A rounded atan2 at the branch cut can select the opposite arc.
        if a == -b {
            return Some(Self(Radians::new(-PI)));
        }
        Self::try_new(Radians::new(a.perp_dot(b).atan2(a.dot(b))))
    }
    /// Shortest arc, with extrapolation. Nonfinite factors fail.
    pub fn slerp(self, b: Self, t: f32) -> Option<Self> {
        Self::try_new(self.0.lerp_angle(b.0, t))
    }
    /// Advances at most `step` radians; rejects negative or nonfinite steps.
    pub fn rotate_towards(self, b: Self, step: Radians) -> Option<Self> {
        let x = step.to_radians();
        if x < 0. || !x.is_finite() {
            return None;
        }
        let d = self.0.shortest_angle_delta(b.0).to_radians();
        if x >= d.abs() {
            Some(b)
        } else {
            Self::try_new(self.0 + Radians::new(x.copysign(d)))
        }
    }
}
#[expect(
    clippy::suspicious_arithmetic_impl,
    reason = "Composing planar rotations adds their angles"
)]
impl Mul for Rotation2 {
    type Output = Self;
    /// Composes planar rotations and normalizes the representative angle.
    fn mul(self, b: Self) -> Self {
        Self((self.0 + b.0).normalize_angle())
    }
}
impl Mul<Vector2> for Rotation2 {
    type Output = Vector2;
    /// Rotates a planar direction around the origin.
    fn mul(self, v: Vector2) -> Vector2 {
        self.to_matrix2() * v
    }
}
impl Mul<Point2> for Rotation2 {
    type Output = Point2;
    /// Rotates a planar position around the origin without translation.
    fn mul(self, p: Point2) -> Point2 {
        Point2::from_vector(self * p.to_vector())
    }
}
crate::comparison::compare!(Rotation2, |x: Rotation2| [x.0]);
