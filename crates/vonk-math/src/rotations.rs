//! Planar and spatial rotations, interpolation and conversion between conventions.
//!
//! Use a unit quaternion to compose spatial rotations. Euler angles need an
//! explicit axis order and can lose a degree of freedom at gimbal lock. Compare
//! orientations after conversion.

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

/// Right-handed rotation; identical to [`UnitQuaternion`].
pub type Rotation3 = UnitQuaternion;
impl Mul<Point3> for Rotation3 {
    type Output = Point3;
    /// Rotates a spatial position around the origin without translation.
    fn mul(self, p: Point3) -> Point3 {
        Point3::from_vector(self * p.to_vector())
    }
}
impl UnitQuaternion {
    /// Rejects nonfinite, reflected and nonorthogonal matrices (1e-5 absolute tolerance).
    pub fn try_from_matrix3(m: Matrix3) -> Option<Self> {
        if !(m.transpose() * m).abs_diff_eq(Matrix3::IDENTITY, 1e-5) || m.determinant() <= 0. {
            return None;
        }
        let a = m.to_array().map(|r| r.map(f64::from));
        let trace = a[0][0] + a[1][1] + a[2][2];
        // Choose the largest quaternion component to avoid division near zero.
        let mut q = [0.; 4];
        if trace > 0. {
            q[3] = 1. + trace;
            for (i, x) in q[..3].iter_mut().enumerate() {
                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                *x = a[k][j] - a[j][k];
            }
        } else {
            let mut i = 0;
            for j in 1..3 {
                if a[j][j] > a[i][i] {
                    i = j
                }
            }
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            q[i] = 1. + 2. * a[i][i] - trace;
            q[j] = a[i][j] + a[j][i];
            q[k] = a[i][k] + a[k][i];
            q[3] = a[k][j] - a[j][k];
        }
        Quaternion::from_array(q.map(|v| v as f32)).try_normalize()
    }
    /// Compares the components of `self` with both `b` and `-b` using `tol`.
    ///
    /// Opposite quaternion signs encode the same rotation. The tolerance
    /// bounds component error, so it has no angular unit.
    pub fn rotation_eq(self, b: Self, tol: f32) -> bool {
        let (a, b) = (self.to_quaternion(), b.to_quaternion());
        a.abs_diff_eq(b, tol) || a.abs_diff_eq(-b, tol)
    }
    /// Blends the closer pair of quaternion representatives and normalizes.
    ///
    /// Use [`Self::slerp`] for constant angular speed. Values outside `[0, 1]`
    /// extrapolate. Returns `None` if the blend cannot be normalized.
    pub fn nlerp(self, b: Self, t: f32) -> Option<Self> {
        let (a, b) = (self.to_quaternion(), b.to_quaternion());
        let b = if a.dot(b) < 0. { -b } else { b };
        Quaternion::from_array(
            Vector4::from_array(a.to_array())
                .lerp(Vector4::from_array(b.to_array()), t)
                .to_array(),
        )
        .try_normalize()
    }
    /// Constant-speed shortest rotation, extrapolating for factors outside `[0,1]`.
    /// Antipodal representatives describe the same pose. Nonfinite factors fail.
    pub fn slerp(self, b: Self, t: f32) -> Option<Self> {
        if !t.is_finite() {
            return None;
        }
        if t == 0. || self.rotation_eq(b, 0.) {
            return Some(self);
        }
        if t == 1. {
            return Some(b);
        }
        let d = AxisAngle::from_rotation(self.inverse() * b);
        let x = d.angle.to_radians() as f64 * t as f64;
        Some(
            self * Self::try_from_axis_angle(
                d.axis.into_inner(),
                Radians::new((x % std::f64::consts::TAU) as f32),
            )?,
        )
    }
    /// Finds the shortest rotation carrying the direction of `a` to that of `b`.
    ///
    /// Zero or nonfinite inputs return `None`. For opposite directions the
    /// rotation axis is ambiguous, so [`Vector3::orthogonal`] chooses one.
    pub fn rotation_between(a: Vector3, b: Vector3) -> Option<Self> {
        let (a, b) = (a.try_normalize()?, b.try_normalize()?);
        let n = a.cross(b);
        if n == Vector3::ZERO {
            if a.dot(b) > 0. {
                return Some(Self::IDENTITY);
            }
            return Self::try_from_axis_angle(a.orthogonal()?, Radians::new(PI));
        }
        Self::try_from_axis_angle(n, a.angle_between(b)?)
    }
    /// Advances at most `step` radians. Rejects negative or nonfinite steps.
    pub fn rotate_towards(self, b: Self, step: Radians) -> Option<Self> {
        let s = step.to_radians();
        if s < 0. || !s.is_finite() {
            return None;
        }
        let angle = AxisAngle::from_rotation(self.inverse() * b)
            .angle
            .to_radians();
        if s >= angle {
            Some(b)
        } else {
            self.slerp(b, s / angle)
        }
    }
}

/// The order of intrinsic Euler rotations about successive local axes.
///
/// For angles `(a, b, c)`, [`Self::XYZ`] forms `Rx(a) * Ry(b) * Rz(c)`.
/// When this product acts on a column vector, `Rz(c)` acts first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EulerOrder {
    /// Rx(a) Ry(b) Rz(c).
    XYZ,
    /// Rx(a) Rz(b) Ry(c).
    XZY,
    /// Ry(a) Rx(b) Rz(c).
    YXZ,
    /// Ry(a) Rz(b) Rx(c).
    YZX,
    /// Rz(a) Rx(b) Ry(c).
    ZXY,
    /// Rz(a) Ry(b) Rx(c).
    ZYX,
}
impl EulerOrder {
    /// Returns axis indices in Euler order and the sign of their permutation.
    fn axes(self) -> ([usize; 3], f32) {
        match self {
            Self::XYZ => ([0, 1, 2], 1.),
            Self::XZY => ([0, 2, 1], -1.),
            Self::YXZ => ([1, 0, 2], -1.),
            Self::YZX => ([1, 2, 0], 1.),
            Self::ZXY => ([2, 0, 1], 1.),
            Self::ZYX => ([2, 1, 0], -1.),
        }
    }
}
/// Three finite angles stored in the sequence specified by [`EulerOrder`].
///
/// # Examples
///
/// ```
/// use vonk_math::{ApproxEq, EulerAngles, EulerOrder, Radians, Vector3};
///
/// let yaw = Radians::from_degrees(90.0);
/// let angles = EulerAngles::try_new(EulerOrder::ZYX, yaw, Radians::ZERO, Radians::ZERO)
///     .ok_or("invalid angles")?;
/// assert!((angles.to_rotation() * Vector3::X).approx_eq(Vector3::Y));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct EulerAngles {
    order: EulerOrder,
    angles: [Radians; 3],
}
impl EulerAngles {
    /// Rejects any nonfinite input.
    pub fn try_new(order: EulerOrder, a: Radians, b: Radians, c: Radians) -> Option<Self> {
        let angles = [a, b, c];
        angles
            .iter()
            .all(|v| v.to_radians().is_finite())
            .then_some(Self { order, angles })
    }
    /// Intrinsic sequence.
    pub const fn order(self) -> EulerOrder {
        self.order
    }
    /// Radians in sequence order.
    pub const fn angles(self) -> [Radians; 3] {
        self.angles
    }
    /// Composes the three intrinsic rotations.
    pub fn to_rotation(self) -> Rotation3 {
        let r = [
            Rotation3::from_rotation_x,
            Rotation3::from_rotation_y,
            Rotation3::from_rotation_z,
        ];
        let [i, j, k] = self.order.axes().0;
        let [a, b, c] = self.angles;
        r[i](a) * r[j](b) * r[k](c)
    }
    /// Equivalent rotation matrix.
    pub fn to_matrix3(self) -> Matrix3 {
        self.to_rotation().to_matrix3()
    }
    /// Extracts an equivalent sequence with outer angles in `[-π, π]`
    /// and the middle angle in `[-π/2, π/2]`.
    ///
    /// At gimbal lock (`|cos(middle)| ≤ 1e-6`), the outer angles cannot
    /// be recovered independently. The last angle is set to zero.
    pub fn from_rotation(order: EulerOrder, q: Rotation3) -> Self {
        let m = q.to_matrix3().to_array();
        let ([i, j, k], s) = order.axes();
        let cos = m[i][i].hypot(m[i][j]);
        let b = (s * m[i][k]).atan2(cos);
        let (a, c) = if cos <= 1e-6 {
            ((s * m[k][j]).atan2(m[j][j]), 0.)
        } else {
            ((-s * m[j][k]).atan2(m[k][k]), (-s * m[i][j]).atan2(m[i][i]))
        };
        Self {
            order,
            angles: [a, b, c].map(Radians::new),
        }
    }
    /// Validates the matrix before extraction.
    pub fn try_from_matrix3(order: EulerOrder, m: Matrix3) -> Option<Self> {
        Some(Self::from_rotation(order, Rotation3::try_from_matrix3(m)?))
    }
}

/// A right-handed rotation specified by a unit axis and a finite angle.
///
/// # Examples
///
/// ```
/// use vonk_math::{AxisAngle, Radians, Vector3};
///
/// assert!(AxisAngle::try_new(Vector3::ZERO, Radians::ZERO).is_none());
/// let turn = AxisAngle::try_new(Vector3::Z, Radians::from_degrees(90.0))
///     .ok_or("invalid rotation")?;
/// assert!((turn.to_rotation() * Vector3::X).abs_diff_eq(Vector3::Y, 1e-6));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct AxisAngle {
    axis: UnitVector3,
    angle: Radians,
}
impl AxisAngle {
    /// Normalizes the axis and preserves the supplied angle, including whole turns.
    ///
    /// Returns `None` for a zero or nonfinite axis or a nonfinite angle.
    pub fn try_new(axis: Vector3, angle: Radians) -> Option<Self> {
        let axis = UnitVector3::try_new(axis)?;
        angle
            .to_radians()
            .is_finite()
            .then_some(Self { axis, angle })
    }
    /// Returns the unit direction about which positive angles turn by the right-hand rule.
    pub const fn axis(self) -> UnitVector3 {
        self.axis
    }
    /// Returns the stored angle without wrapping it to a principal range.
    pub const fn angle(self) -> Radians {
        self.angle
    }
    /// Chooses a canonical axis and an angle in `[0, π]`.
    ///
    /// Identity uses +X. At exactly half a turn the first nonzero axis
    /// component is positive. Opposite quaternion signs give the same result.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::{AxisAngle, Radians, Rotation3, Vector3};
    ///
    /// let pose = AxisAngle::from_rotation(Rotation3::IDENTITY);
    /// assert_eq!(pose.axis().into_inner(), Vector3::X);
    /// assert_eq!(pose.angle(), Radians::ZERO);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics only if the unit quaternion invariant is violated and the
    /// resulting axis cannot be normalized.
    pub fn from_rotation(q: Rotation3) -> Self {
        let [x, y, z, w] = q.to_quaternion().to_array();
        let mut v = Vector3::new(x, y, z);
        if w < 0.
            || (w == 0.
                && [x, y, z]
                    .into_iter()
                    .find(|&a| a != 0.)
                    .is_some_and(|a| a < 0.))
        {
            v = -v
        }
        let angle = Radians::new(2. * v.length().atan2(w.abs()));
        if v == Vector3::ZERO {
            v = Vector3::X
        }
        Self {
            axis: UnitVector3::try_new(v).expect("finite nonzero canonical axis"),
            angle,
        }
    }
    /// Converts this axis and angle to a unit quaternion.
    ///
    /// Converting back with [`Self::from_rotation`] discards whole turns.
    ///
    /// # Panics
    ///
    /// Panics only if the stored axis or angle violates the invariants
    /// established by [`Self::try_new`].
    pub fn to_rotation(self) -> Rotation3 {
        Rotation3::try_from_axis_angle(self.axis.into_inner(), self.angle)
            .expect("validated axis and angle")
    }
}
