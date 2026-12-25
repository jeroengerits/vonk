//! Planar rigid motion and surface normals.
//!
//! A surface normal follows the inverse
//! transpose of the linear map, so translations leave it unchanged.

use crate::*;
use std::ops::Mul;

macro_rules! rigid{
 ($iso:ident,$n:ident,$u:ident,$v:ident,$p:ident,$r:ident,$a:ident,$matrix:ident)=>{
 /// A unit vector perpendicular to a surface.
 ///
 #[doc = concat!("Use [`", stringify!($a), "::try_transform_normal`] under nonuniform scaling or shear.")]
 #[derive(Clone,Copy,Debug,PartialEq)]
 #[must_use]
 pub struct $n($u);
 impl $n{
 /// Rejects zero or nonfinite directions.
 pub fn try_new(v:$v)->Option<Self>{$u::try_new(v).map(Self)}
 /// Unit direction.
 pub const fn to_vector(self)->$v{self.0.into_inner()}
 }
 crate::comparison::compare!($n,|x:$n|[x.0]);
 impl $a{
 /// Applies the inverse transpose of the linear part and normalizes the result.
 ///
 /// This keeps the normal perpendicular to transformed tangents even under
 /// shear. Returns `None` if the inverse cannot be represented or the
 /// transformed normal cannot be normalized. Translation has no effect.
 pub fn try_transform_normal(self,n:$n)->Option<$n>{
 let m=self.linear.try_inverse()?.transpose();
 let v=m.rows.map(|r|r.dot_wide(n.to_vector()));
 let length=v.iter().map(|x|x*x).sum::<f64>().sqrt();
 $n::try_new($v::from_array(v.map(|x|(x/length) as f32)))
 }
 }
 /// A rigid motion that rotates about the origin, then translates points.
 ///
 /// Directions only rotate. The default is the identity, and `a * b`
 /// applies `b` first.
 ///
 /// # Examples
 ///
 /// ```
 #[doc = concat!("use vonk_math::{", stringify!($iso), ", ", stringify!($p), ", ", stringify!($v), "};")]
 ///
 #[doc = concat!("let pose = ", stringify!($iso), "::new(", stringify!($v), "::Y, Default::default());")]
 #[doc = concat!("let origin = ", stringify!($p), "::ORIGIN;")]
 #[doc = concat!("assert_eq!(pose * origin, origin + ", stringify!($v), "::Y);")]
 #[doc = concat!("assert_eq!(pose * ", stringify!($v), "::X, ", stringify!($v), "::X);")]
 /// ```
 #[derive(Clone,Copy,Debug,PartialEq,Default)]
 #[must_use]
 pub struct $iso{
 /// World displacement. Arithmetic propagates nonfinite values.
 pub translation:$v,
 /// Proper rotation.
 pub rotation:$r,
 }
 impl $iso{
 /// No displacement or rotation.
 pub const IDENTITY:Self=Self::new($v::ZERO,$r::IDENTITY);
 /// Rotation followed by world displacement.
 pub const fn new(translation:$v,rotation:$r)->Self{Self{translation,rotation}}
 /// Reverses the map. Overflow follows IEEE arithmetic.
 pub fn inverse(self)->Self{let r=self.rotation.inverse();Self::new(r*(-self.translation),r)}
 /// Equivalent affine representation.
 pub fn to_affine(self)->$a{$a::new(self.rotation.$matrix(),self.translation)}
 }
 impl Mul<$p> for $iso {
     type Output = $p;
     /// Rotates the position before adding the translation.
     fn mul(self, p: $p) -> $p { self.rotation * p + self.translation }
 }
 impl Mul<$v> for $iso {
     type Output = $v;
     /// Rotates a direction without adding the positional offset.
     fn mul(self, v: $v) -> $v { self.rotation * v }
 }
 impl Mul for $iso {
     type Output = Self;
     /// Composes rigid maps with the right operand applied first.
     fn mul(self, b: Self) -> Self {
         Self::new(self.rotation * b.translation + self.translation, self.rotation * b.rotation)
     }
 }
 };
}
rigid!(
    Isometry2,
    Normal2,
    UnitVector2,
    Vector2,
    Point2,
    Rotation2,
    Affine2,
    to_matrix2
);
