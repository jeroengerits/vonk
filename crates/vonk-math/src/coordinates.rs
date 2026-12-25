//! Angular, homogeneous and barycentric representations of Cartesian positions.
//!
//! Use polar or spherical coordinates for directions, homogeneous coordinates
//! to distinguish points from directions during projection, and barycentric
//! weights to interpolate vertex data.

use crate::*;

/// A planar position measured by radius and counterclockwise angle from +X.
///
/// The radius is nonnegative. The angle lies in `[-π, π)` and is zero at
/// the origin, where every angle represents the same position.
///
/// # Examples
///
/// ```
/// use vonk_math::{Polar, Radians, Vector2};
///
/// let p = Polar::from_cartesian(3.0 * Vector2::X).ok_or("invalid radius")?;
/// assert_eq!(p.radius(), 3.0);
/// assert_eq!(p.angle(), Radians::ZERO);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Polar(f32, Radians);
impl Polar {
    /// Rejects negative radius or nonfinite inputs. Zero radius sets angle to zero.
    pub fn try_new(radius: f32, angle: Radians) -> Option<Self> {
        (radius >= 0. && radius.is_finite() && angle.to_radians().is_finite()).then(|| {
            Self(
                radius,
                if radius == 0. {
                    Radians::ZERO
                } else {
                    angle.normalize_angle()
                },
            )
        })
    }
    /// Rejects nonfinite or overflowing radii.
    pub fn from_cartesian(v: Vector2) -> Option<Self> {
        Self::try_new(v.length(), Radians::new(v.y.atan2(v.x)))
    }
    /// XY position.
    pub fn to_cartesian(self) -> Vector2 {
        let (s, c) = self.1.sin_cos();
        Vector2::new(c, s) * self.0
    }
    /// Distance to origin.
    pub const fn radius(self) -> f32 {
        self.0
    }
    /// Principal planar angle.
    pub const fn angle(self) -> Radians {
        self.1
    }
}
/// A polar position in the XY plane with a signed height along +Z.
///
/// # Examples
///
/// ```
/// use vonk_math::{Cylindrical, Vector3};
///
/// let p = Cylindrical::from_cartesian(-Vector3::Z).ok_or("invalid position")?;
/// assert_eq!(p.height(), -1.0);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Cylindrical(Polar, f32);
impl Cylindrical {
    /// Requires finite height.
    pub fn try_new(xy: Polar, z: f32) -> Option<Self> {
        z.is_finite().then_some(Self(xy, z))
    }
    /// Rejects unrepresentable or nonfinite coordinates.
    pub fn from_cartesian(v: Vector3) -> Option<Self> {
        Self::try_new(Polar::from_cartesian(Vector2::new(v.x, v.y))?, v.z)
    }
    /// XYZ position.
    pub fn to_cartesian(self) -> Vector3 {
        let p = self.0.to_cartesian();
        Vector3::new(p.x, p.y, self.1)
    }
    /// Planar projection.
    pub const fn planar(self) -> Polar {
        self.0
    }
    /// Signed Z component.
    pub const fn height(self) -> f32 {
        self.1
    }
}
/// A position specified by distance, azimuth and elevation above the XY plane.
///
/// Azimuth follows [`Polar`]. Elevation increases toward +Z.
///
/// # Examples
///
/// ```
/// use vonk_math::{Radians, Spherical, Vector3};
///
/// let pole = Spherical::from_cartesian(Vector3::Z).ok_or("invalid position")?;
/// assert_eq!(pole.azimuth(), Radians::ZERO);
/// assert_eq!(pole.to_cartesian(), Vector3::Z);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Spherical(Polar, Radians);
impl Spherical {
    /// Requires finite nonnegative radius, finite azimuth and elevation
    /// in `[-π/2,π/2]`. Azimuth is zero at poles; both angles vanish at zero.
    pub fn try_new(radius: f32, azimuth: Radians, elevation: Radians) -> Option<Self> {
        let mut p = Polar::try_new(radius, azimuth)?;
        let e = elevation.to_radians().abs();
        if !e.is_finite() || e > PI / 2. {
            return None;
        }
        if e == PI / 2. {
            p.1 = Radians::ZERO
        }
        Some(Self(
            p,
            if radius == 0. {
                Radians::ZERO
            } else {
                elevation
            },
        ))
    }
    /// Rejects nonfinite or overflowing radii.
    pub fn from_cartesian(v: Vector3) -> Option<Self> {
        let [x, y, z] = v.to_array().map(f64::from);
        Self::try_new(
            v.length(),
            Radians::new(v.y.atan2(v.x)),
            Radians::new(z.atan2(x.hypot(y)) as f32),
        )
    }
    /// XYZ position, with exact axial poles.
    pub fn to_cartesian(self) -> Vector3 {
        let xy = self.0.to_cartesian();
        let (s, c) = self.1.sin_cos();
        // The rounded value of π/2 has a nonzero cosine. At a pole that
        // residual would become a spurious XY offset proportional to radius.
        let c = if self.1.to_radians().abs() == PI / 2. {
            0.
        } else {
            c
        };
        Vector3::new(xy.x * c, xy.y * c, self.radius() * s)
    }
    /// Distance to origin.
    pub const fn radius(self) -> f32 {
        self.0.radius()
    }
    /// Principal planar angle.
    pub const fn azimuth(self) -> Radians {
        self.0.angle()
    }
    /// Signed elevation.
    pub const fn elevation(self) -> Radians {
        self.1
    }
}

macro_rules! homogeneous{
 ($h:ident,$v:ident,$p:ident,$w:ident,$m:ident,$($axis:ident),+)=>{
 /// Homogeneous coordinates with a vector numerator and a trailing weight.
 ///
 /// A zero weight represents a direction. For a point, [`Self::try_point`]
 /// divides the numerator by the weight after the transformation.
 ///
 /// # Examples
 ///
 /// ```
 #[doc = concat!("use vonk_math::{", stringify!($h), ", ", stringify!($v), "};")]
 ///
 #[doc = concat!("let direction = ", stringify!($h), "::from_direction(", stringify!($v), "::X);")]
 /// assert!(direction.try_point().is_none());
 #[doc = concat!("assert_eq!(direction.try_direction(), Some(", stringify!($v), "::X));")]
 /// ```
 #[derive(Clone,Copy,Debug,PartialEq)]
 #[must_use]
 pub struct $h(pub $v,pub f32);
 impl $h{
 /// Numerator and weight, with IEEE propagation.
 pub const fn new(v:$v,w:f32)->Self{Self(v,w)}
 /// Embeds with unit weight.
 pub fn from_point(p:$p)->Self{Self(p.to_vector(),1.)}
 /// Embeds with zero weight.
 pub const fn from_direction(v:$v)->Self{Self(v,0.)}
 /// Returns a finite direction only for zero weight.
 pub fn try_direction(self)->Option<$v>{(self.1==0.&&self.0.is_finite()).then_some(self.0)}
 /// Perspective division rejects nonfinite inputs and outputs, and zero weight.
 pub fn try_point(self)->Option<$p>{
 if self.1==0.||!self.1.is_finite(){return None}
 let v=self.0/self.1;
 v.is_finite().then(||$p::from_vector(v))
 }
 /// Coordinates including weight.
 pub const fn to_vector(self)->$w{$w::new($(self.0.$axis,)+self.1)}
 }
 impl std::ops::Mul<$h> for $m{
 type Output=$h;
 /// Multiplies the full homogeneous column, preserving its computed weight without perspective division.
 fn mul(self,h:$h)->$h{let v=self*h.to_vector();$h($v::new($(v.$axis),+),v.to_array()[$v::ZERO.to_array().len()])}
 }
 crate::comparison::compare!($h,|x:$h|x.to_vector().to_array());
 };
}
homogeneous!(Homogeneous2, Vector2, Point2, Vector3, Matrix3, x, y);
homogeneous!(Homogeneous3, Vector3, Point3, Vector4, Matrix4, x, y, z);

/// Barycentric weights for the three vertices of a triangle, in vertex order.
///
/// Negative weights allow extrapolation beyond the triangle.
///
/// # Examples
///
/// ```
/// use vonk_math::Barycentric;
///
/// let w = Barycentric::try_new(0.5, 0.25).ok_or("invalid weights")?;
/// assert_eq!(w.weights(), [0.5, 0.25, 0.25]);
/// assert_eq!(w.interpolate(0.0, 4.0, 8.0), 3.0);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Barycentric([f32; 3]);
impl Barycentric {
    /// Derives the third weight as `1 - (a + b)` using `f64` arithmetic.
    ///
    /// Returns `None` if any weight is nonfinite after conversion to `f32`.
    pub fn try_new(a: f32, b: f32) -> Option<Self> {
        // Cancel opposite exterior weights before subtracting them from one.
        let c = (1. - (a as f64 + b as f64)) as f32;
        c.is_finite().then_some(Self([a, b, c]))
    }
    /// Computes the weights of `p` relative to the vertices `a`, `b`, and `c`.
    ///
    /// Either winding is valid. A point outside the triangle can have
    /// negative weights, which are useful for extrapolation.
    ///
    /// Each weight is a ratio of signed areas computed in `f64`. Rounding
    /// the three ratios independently can leave their sum slightly off one.
    /// Returns `None` for zero computed area, nonfinite coordinates, or
    /// weights that overflow `f32`.
    pub fn try_from_triangle(p: Point2, a: Point2, b: Point2, c: Point2) -> Option<Self> {
        let diff = |q: Point2, origin: Point2| {
            [q.x as f64 - origin.x as f64, q.y as f64 - origin.y as f64]
        };
        let cross = |[x, y]: [f64; 2], [u, v]: [f64; 2]| x * v - y * u;
        let d = cross(diff(a, c), diff(b, c));
        // Evaluate all three areas before narrowing. A rounded pair can lose
        // the entire contribution from the third vertex near an edge.
        let (pa, pb, pc) = (diff(a, p), diff(b, p), diff(c, p));
        Self::try_from_signed_areas([cross(pb, pc), cross(pc, pa), cross(pa, pb)], d)
    }

    /// Computes vertex weights from three signed subareas and the signed total.
    ///
    /// For vertex order `ABC` and sample `P`, supply `PBC`, `PCA`, `PAB` and
    /// total `ABC` using the same orientation and scale (area or twice area).
    /// Exterior points may have negative weights. Each ratio rounds independently;
    /// the caller is responsible for consistency between subareas and total.
    /// Returns `None` for zero total, nonfinite inputs or weights overflowing `f32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::Barycentric;
    /// let weights = Barycentric::try_from_signed_areas([-2., -1., -1.], -4.);
    /// assert_eq!(weights.map(Barycentric::weights), Some([0.5, 0.25, 0.25]));
    /// ```
    pub fn try_from_signed_areas(areas: [f64; 3], total: f64) -> Option<Self> {
        if total == 0. || !total.is_finite() {
            return None;
        }
        let weights = areas.map(|area| (area / total) as f32);
        weights
            .into_iter()
            .all(f32::is_finite)
            .then_some(Self(weights))
    }
    /// Returns the weights in vertex order `[a, b, c]`.
    pub const fn weights(self) -> [f32; 3] {
        self.0
    }
    /// Blends the three vertex values with these weights, allowing extrapolation.
    pub fn interpolate(self, a: f32, b: f32, c: f32) -> f32 {
        let [x, y, z] = self.0.map(f64::from);
        (x * a as f64 + y * b as f64 + z * c as f64) as f32
    }
}
crate::comparison::compare!(Barycentric, Barycentric::weights);
