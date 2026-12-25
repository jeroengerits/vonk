//! Rigid motion, surface normals and right-handed camera projections.
//!
//! The camera looks along local negative Z. Projection maps the near and far
//! planes to depths zero and one. A surface normal follows the inverse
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
rigid!(
    Isometry3,
    Normal3,
    UnitVector3,
    Vector3,
    Point3,
    Rotation3,
    Affine3,
    to_matrix3
);

/// A right-handed frame whose axes are the columns of a rotation matrix.
///
/// # Examples
///
/// ```
/// use vonk_math::{OrthonormalBasis3, Vector3};
///
/// let frame = OrthonormalBasis3::look_at(Vector3::X, Vector3::Y)
///     .ok_or("invalid camera axes")?;
/// assert!(frame.to_world(-Vector3::Z).abs_diff_eq(Vector3::X, 1e-6));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use]
pub struct OrthonormalBasis3(Rotation3);
impl OrthonormalBasis3 {
    /// Validates the columns using [`Rotation3::try_from_matrix3`].
    pub fn try_new(x: Vector3, y: Vector3, z: Vector3) -> Option<Self> {
        Rotation3::try_from_matrix3(Matrix3::from_cols([x, y, z])).map(Self)
    }
    /// Local -Z follows `forward`; local Y is closest to `up`.
    /// Rejects undefined and nearly parallel hints.
    pub fn look_at(forward: Vector3, up: Vector3) -> Option<Self> {
        let [z, y] = (-forward).orthonormalize(up)?;
        let x = y.cross(z).try_normalize()?;
        Self::try_new(x, z.cross(x), z)
    }
    /// Rotated Cartesian axes.
    pub const fn from_rotation(q: Rotation3) -> Self {
        Self(q)
    }
    /// Local-to-world orientation.
    pub const fn to_rotation(self) -> Rotation3 {
        self.0
    }
    /// World-space X, Y, Z directions.
    pub fn axes(self) -> [Vector3; 3] {
        self.0.to_matrix3().transpose().rows
    }
    /// Expands local components.
    pub fn to_world(self, v: Vector3) -> Vector3 {
        self.0 * v
    }
    /// Coordinates in this frame.
    pub fn to_local(self, v: Vector3) -> Vector3 {
        self.0.inverse() * v
    }
}
impl UnitQuaternion {
    /// Orientation taking local -Z to `forward`, with Y toward `up`.
    /// This is a local-to-world rotation. Degenerate hints fail.
    pub fn look_at(forward: Vector3, up: Vector3) -> Option<Self> {
        Some(OrthonormalBasis3::look_at(forward, up)?.to_rotation())
    }
}

/// A right-handed camera projection looking down the negative Z axis.
///
/// The near plane maps to depth zero and the far plane to one. Projection
/// performs no clipping. Construction requires finite bounds and a finite
/// projection matrix with a representable inverse.
///
/// # Examples
///
/// ```
/// use vonk_math::{Point3, Projection3};
///
/// let camera = Projection3::orthographic(-1.0, 1.0, -1.0, 1.0, 1.0, 2.0)
///     .ok_or("invalid view volume")?;
/// let near = Point3::new(0.0, 0.0, -1.0);
/// assert_eq!(camera.project(near), Some(Point3::ORIGIN));
/// assert_eq!(camera.unproject(Point3::ORIGIN), Some(near));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Projection3 {
    matrix: Matrix4,
    inverse: Matrix4,
}
impl Projection3 {
    /// Narrows projection coefficients and retains the inverse only for an invertible result.
    fn build(rows: [[f64; 4]; 4]) -> Option<Self> {
        let matrix = Matrix4::from_array(rows.map(|r| r.map(|x| x as f32)));
        Some(Self {
            matrix,
            inverse: matrix.try_inverse()?,
        })
    }
    /// Builds a perspective projection from a vertical field of view.
    ///
    /// Requires `0 < fov < π` radians, `aspect = width / height > 0` and
    /// positive plane distances satisfying `near < far`.
    pub fn perspective(fov: Radians, aspect: f32, near: f32, far: f32) -> Option<Self> {
        let a = fov.to_radians();
        if !(a > 0. && a < PI && aspect > 0. && near > 0. && far > near && far.is_finite()) {
            return None;
        }
        let y = 1. / (a as f64 / 2.).tan();
        let z = far as f64 / (near as f64 - far as f64);
        Self::build([
            [y / aspect as f64, 0., 0., 0.],
            [0., y, 0., 0.],
            [0., 0., z, z * near as f64],
            [0., 0., -1., 0.],
        ])
    }
    /// Builds an orthographic projection from increasing horizontal and
    /// vertical bounds and plane distances satisfying `0 ≤ near < far`.
    pub fn orthographic(
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        near: f32,
        far: f32,
    ) -> Option<Self> {
        let [l, r, b, t, n, f] = [left, right, bottom, top, near, far].map(f64::from);
        if !(r > l && t > b && n >= 0. && f > n) {
            return None;
        }
        Self::build([
            [2. / (r - l), 0., 0., -(r + l) / (r - l)],
            [0., 2. / (t - b), 0., -(t + b) / (t - b)],
            [0., 0., 1. / (n - f), n / (n - f)],
            [0., 0., 0., 1.],
        ])
    }
    /// Homogeneous clip transform.
    pub const fn to_matrix4(self) -> Matrix4 {
        self.matrix
    }
    /// Transforms a position and divides by homogeneous weight when the result is finite.
    fn apply(m: Matrix4, p: Point3) -> Option<Point3> {
        let v = p.to_vector().extend(1.);
        let [x, y, z, w] = m.rows.map(|r| r.dot_wide(v));
        if w == 0. || !w.is_finite() {
            return None;
        }
        let v = Vector3::from_array([x, y, z].map(|a| (a / w) as f32));
        v.is_finite().then_some(Point3::from_vector(v))
    }
    /// Divides clip xyz by w. Zero/nonfinite w or nonfinite output fails.
    pub fn project(self, p: Point3) -> Option<Point3> {
        Self::apply(self.matrix, p)
    }
    /// Reverses normalized coordinates with the same division checks.
    pub fn unproject(self, p: Point3) -> Option<Point3> {
        Self::apply(self.inverse, p)
    }
}
