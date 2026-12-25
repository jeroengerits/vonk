//! Oriented planar frames, rigid motions and transforms with signed scale.
//!
//! A similarity applies the same signed scale along every local axis. Use an
//! isometry when distances must be preserved, or an affine map when the axes
//! need independent scales.

use crate::*;
use std::ops::Mul;

/// A planar frame with perpendicular unit axes and positive orientation.
///
/// # Examples
///
/// Swapping the two canonical axes would reflect the frame:
///
/// ```
/// use vonk_math::{OrthonormalBasis2, Vector2};
///
/// assert!(OrthonormalBasis2::try_new(Vector2::Y, Vector2::X).is_none());
/// assert!(OrthonormalBasis2::try_new(Vector2::Y, -Vector2::X).is_some());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[must_use]
pub struct OrthonormalBasis2(Rotation2);
impl OrthonormalBasis2 {
    /// Validates orthonormal, positively oriented columns.
    pub fn try_new(x: Vector2, y: Vector2) -> Option<Self> {
        Rotation2::try_from_matrix2(Matrix2::from_cols([x, y])).map(Self)
    }
    /// Rotates the canonical axes.
    pub const fn from_rotation(r: Rotation2) -> Self {
        Self(r)
    }
    /// Frame orientation.
    pub const fn to_rotation(self) -> Rotation2 {
        self.0
    }
    /// World X and Y directions of the local frame.
    pub fn axes(self) -> [Vector2; 2] {
        self.0.to_matrix2().transpose().rows
    }
    /// Expands local components.
    pub fn to_world(self, v: Vector2) -> Vector2 {
        self.0 * v
    }
    /// Resolves world components.
    pub fn to_local(self, v: Vector2) -> Vector2 {
        self.0.inverse() * v
    }
}

/// A rigid motion encoded as a unit dual quaternion `(r, d)`.
///
/// The real part `r` rotates directions. The dual part encodes translation
/// as `d = (translation, 0) * r / 2`. Negating both parts preserves the
/// motion, though equality compares the stored components.
///
/// # Examples
///
/// ```
/// use vonk_math::{DualQuaternion, Isometry3, Point3, Rotation3, Vector3};
///
/// let pose = Isometry3::new(Vector3::X, Rotation3::IDENTITY);
/// let motion = DualQuaternion::try_from_isometry(pose).ok_or("invalid pose")?;
/// assert_eq!(motion * Point3::ORIGIN, Point3::ORIGIN + Vector3::X);
/// assert_eq!(motion * Vector3::Z, Vector3::Z);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct DualQuaternion {
    rotation: Rotation3,
    dual: Quaternion,
}
impl DualQuaternion {
    /// Validates and re-encodes a representable rigid motion.
    ///
    /// The real length must be within `1e-5` of one. The absolute dot
    /// product of the parts must be at most `1e-5 * max(1, dual.length())`.
    pub fn try_new(real: Quaternion, dual: Quaternion) -> Option<Self> {
        let d = Vector4::from_array(dual.to_array());
        let r = Vector4::from_array(real.to_array());
        if !d.is_finite()
            || (real.length() - 1.).abs() > 1e-5
            || d.dot_wide(r).abs() > 1e-5 * d.dot_wide(d).sqrt().max(1.)
        {
            return None;
        }
        let rotation = real.try_normalize()?;
        Self::try_from_isometry(Self { rotation, dual }.to_isometry())
    }
    /// Rejects nonfinite or overflowing parts, including loss of a nonzero translation to zero.
    pub fn try_from_isometry(i: Isometry3) -> Option<Self> {
        let t = i.translation;
        let dual =
            Quaternion::new(t.x * 0.5, t.y * 0.5, t.z * 0.5, 0.) * i.rotation.to_quaternion();
        let a = Self {
            rotation: i.rotation,
            dual,
        };
        let out = a.to_isometry().translation;
        (out.is_finite() && (t == Vector3::ZERO || out != Vector3::ZERO)).then_some(a)
    }
    /// Real part.
    pub const fn real(self) -> Quaternion {
        self.rotation.to_quaternion()
    }
    /// Dual part.
    pub const fn dual(self) -> Quaternion {
        self.dual
    }
    /// Extracts translation from twice the vector part of d conjugate(r).
    pub fn to_isometry(self) -> Isometry3 {
        let v = Vector4::from_array((self.dual * self.real().conjugate()).to_array());
        Isometry3::new(Vector3::new(v.x, v.y, v.z) * 2., self.rotation)
    }
    /// Applies `b` first. Fails if the result cannot be encoded.
    pub fn try_compose(self, b: Self) -> Option<Self> {
        Self::try_from_isometry(self.to_isometry() * b.to_isometry())
    }
    /// Reverses the motion if representable.
    pub fn inverse(self) -> Option<Self> {
        Self::try_from_isometry(self.to_isometry().inverse())
    }
}
impl Default for DualQuaternion {
    /// Returns a rigid motion with identity orientation and zero displacement.
    fn default() -> Self {
        Self {
            rotation: Rotation3::IDENTITY,
            dual: Quaternion::default(),
        }
    }
}
impl Mul<Point3> for DualQuaternion {
    type Output = Point3;
    /// Applies both rotation and translation to the spatial position.
    fn mul(self, p: Point3) -> Point3 {
        self.to_isometry() * p
    }
}
impl Mul<Vector3> for DualQuaternion {
    type Output = Vector3;
    /// Applies only the rotation to the spatial direction.
    fn mul(self, v: Vector3) -> Vector3 {
        self.rotation * v
    }
}

macro_rules! scaling{
 ($sim:ident,$s:ident,$v:ident,$p:ident,$r:ident,$a:ident,$m:ident,$matrix:ident)=>{
 /// Scales each axis independently about the origin.
 ///
 /// Negative factors reflect an axis. A zero factor collapses it, so
 /// [`Self::try_inverse`] cannot recover the original position.
 ///
 /// # Examples
 ///
 /// ```
 #[doc = concat!("use vonk_math::{", stringify!($s), ", ", stringify!($v), "};")]
 ///
 #[doc = concat!("let flat = ", stringify!($s), "::new(", stringify!($v), "::X);")]
 /// assert!(flat.try_inverse().is_none());
 /// ```
 #[derive(Clone,Copy,Debug,PartialEq)]
 #[must_use]
 pub struct $s(pub $v);
 impl $s{
 /// Unrestricted axis factors. Arithmetic uses IEEE propagation.
 pub const fn new(v:$v)->Self{Self(v)}
 /// Diagonal linear map.
 pub const fn to_affine(self)->$a{$a::new($m::from_diagonal(self.0),$v::ZERO)}
 /// Rejects zero, nonfinite and overflowing reciprocal factors.
 pub fn try_inverse(self)->Option<Self>{let v=self.0.recip();(self.0.is_finite()&&v.is_finite()).then_some(Self(v))}
 }
 impl Default for $s {
     /// Returns unit scale on every axis.
     fn default() -> Self { Self($v::ONE) }
 }
 impl Mul for $s {
     type Output = Self;
     /// Composes scales independently on each axis.
     fn mul(self, b: Self) -> Self { Self(self.0.component_mul(b.0)) }
 }
 impl Mul<$v> for $s {
     type Output = $v;
     /// Scales each direction component along its corresponding axis.
     fn mul(self, v: $v) -> $v { self.0.component_mul(v) }
 }
 impl Mul<$p> for $s {
     type Output = $p;
     /// Scales the position about the origin without translating it.
     fn mul(self, p: $p) -> $p { $p::from_vector(self * p.to_vector()) }
 }
 /// Applies uniform signed scale, then rotation, then translation.
 ///
 /// Products act right to left. Applying the map to a point or vector
 /// accumulates each output component in `f64` before rounding to `f32`.
 /// At zero scale every finite point maps to the translation, and the
 /// map has no inverse.
 ///
 /// # Examples
 ///
 /// ```
 #[doc = concat!("use vonk_math::{", stringify!($sim), ", ", stringify!($p), ", ", stringify!($v), "};")]
 ///
 #[doc = concat!("let map = ", stringify!($sim), "::new(", stringify!($v), "::Y, Default::default(), 0.0);")]
 #[doc = concat!("let p = ", stringify!($p), "::ORIGIN;")]
 #[doc = concat!("assert_eq!(map * (p + ", stringify!($v), "::X), p + ", stringify!($v), "::Y);")]
 /// assert!(map.try_inverse().is_none());
 /// ```
 #[derive(Clone,Copy,Debug,PartialEq)]
 #[must_use]
 pub struct $sim{
 /// World displacement.
 pub translation:$v,
 /// Proper rotation.
 pub rotation:$r,
 /// Unrestricted signed uniform factor.
 pub scale:f32,
 }
 impl $sim{
 /// Constructs a similarity or collapsed map. Nonfinite values propagate.
 pub const fn new(translation:$v,rotation:$r,scale:f32)->Self{Self{translation,rotation,scale}}
 /// Converts without discarding reflection.
 pub fn to_affine(self)->$a{$a::new(self.rotation.$matrix()*self.scale,self.translation)}
    /// Undoes translation, rotation, and scaling in reverse order.
    ///
    /// Returns `None` for zero or nonfinite scale, or if the reciprocal
    /// scale or inverse translation is nonfinite.
    pub fn try_inverse(self) -> Option<Self> {
        let scale = self.scale.recip();
        let rotation = self.rotation.inverse();
        let translation = Self::new($v::ZERO, rotation, scale) * -self.translation;
        (self.scale.is_finite() && scale.is_finite() && translation.is_finite())
            .then_some(Self::new(translation, rotation, scale))
    }

    /// Applies uniform scale and rotation with an explicit translation for point or vector use.
    fn apply(self, v: $v, offset: $v) -> $v {
        // Either scaled or rotated components can overflow before the final sum.
        let rows = self.rotation.$matrix().rows;
        let offset = offset.to_array();
        $v::from_array(std::array::from_fn(|i| {
            (rows[i].dot_wide(v) * self.scale as f64 + offset[i] as f64) as f32
        }))
    }
 }
 impl Default for $sim {
    /// Returns a unit-scale similarity with identity pose.
    fn default() -> Self {
        Self::new($v::ZERO, $r::IDENTITY, 1.)
    }
 }
 impl Mul for $sim {
    type Output = Self;
    /// Composes similarities with the right operand acting first.
    fn mul(self, b: Self) -> Self {
        Self::new(
            self.apply(b.translation, self.translation),
            self.rotation * b.rotation,
            self.scale * b.scale,
        )
    }
 }
 impl Mul<$v> for $sim {
    type Output = $v;
    /// Applies uniform scale and rotation to a direction without translation.
    fn mul(self, v: $v) -> $v {
        self.apply(v, $v::ZERO)
    }
 }
 impl Mul<$p> for $sim {
    type Output = $p;
    /// Applies uniform scale, rotation and translation to a position.
    fn mul(self, p: $p) -> $p {
        $p::from_vector(self.apply(p.to_vector(), self.translation))
    }
 }
 };
}
scaling!(
    Similarity2,
    Scale2,
    Vector2,
    Point2,
    Rotation2,
    Affine2,
    Matrix2,
    to_matrix2
);
scaling!(
    Similarity3,
    Scale3,
    Vector3,
    Point3,
    Rotation3,
    Affine3,
    Matrix3,
    to_matrix3
);
