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
