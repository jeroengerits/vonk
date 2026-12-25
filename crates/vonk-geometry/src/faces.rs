//! Finite faces with ordered vertices and two-sided ray queries.
//!
//! Keep vertex order when interpolating attributes. Reversing the winding
//! changes the orientation of a spatial triangle, while a ray can still hit
//! either side.

use crate::paths::Widen;
use crate::paths::{Wide, hit, orient, perimeter_hit};
use crate::traits::adapt;
use crate::{Ray2, Ray3};
use vonk_math::{Isometry2, Isometry3, Point2, Point3, Vector3};
impl crate::SampleSurface for Triangle3 {
    type Sample = [vonk_math::UnitInterval; 2];
    type Point = Point3;
    /// Maps two unit samples to an area-weighted point on the spatial triangle.
    fn sample_surface(&self, [area, edge]: Self::Sample) -> Option<Point3> {
        let [a, b, c] = self.0.map(Point3::wide);
        let u = f64::from(area.get()).sqrt();
        let v = f64::from(edge.get());
        Some(Point3::from_array(
            (a * (1. - u) + (b * (1. - v) + c * v) * u).narrow(),
        ))
    }
}
crate::traits::vertices!(
    Triangle2,
    Point2,
    crate::Aabb2,
    vertices,
    vonk_math::UnitVector2
);
crate::traits::vertices!(
    Triangle3,
    Point3,
    crate::Aabb3,
    vertices,
    vonk_math::UnitVector3
);
crate::traits::vertices!(Quad2, Point2, crate::Aabb2, corners);
crate::traits::vertices!(Quad3, Point3, crate::Aabb3, corners);

/// Computes the surface centroid from each triangle's vertex sum and relative area weight.
pub(crate) fn surface_center<const N: usize>(
    faces: impl Iterator<Item = (Wide<N>, f64)>,
) -> Wide<N> {
    let mut total = 0.;
    let mut sum = Wide([0.; N]);
    for (vertices, weight) in faces {
        sum = sum + vertices * weight;
        total += weight;
    }
    sum * (1. / (3. * total))
}
adapt!(copy Triangle2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Triangle2));
adapt!(copy Quad2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Quad2));
adapt!(copy Triangle3,point(Point3),area(),cast(Ray3),pose(Isometry3,Triangle3));
adapt!(copy Quad3,point(Point3),area(),cast(Ray3),pose(Isometry3,Quad3));

/// Returns the closer candidate, preferring the first on a tie.
pub(crate) fn nearer<const N: usize>(p: Wide<N>, a: Wide<N>, b: Wide<N>) -> Wide<N> {
    let u = p - a;
    let v = p - b;
    if u.dot(u) <= v.dot(v) { a } else { b }
}

/// Finds a closest point on the three closed edges of a triangle.
fn boundary<const N: usize>(p: Wide<N>, [a, b, c]: [Wide<N>; 3]) -> Wide<N> {
    nearer(
        p,
        p.segment(a, b),
        nearer(p, p.segment(b, c), p.segment(c, a)),
    )
}

macro_rules! faces {
    ($tri:ident,$quad:ident,$p:ident,$pose:ident,$n:literal,$description:literal) => {
        impl $tri {
            /// Sums the three vertices before narrowing so centroid weights can be applied later.
            pub(crate) fn vertex_sum(self) -> Wide<$n> {
                let [a, b, c] = self.0.map($p::wide);
                a + b + c
            }
        }
        impl $quad {
            /// Returns triangle vertices in face order, retaining the shared diagonal endpoints twice.
            fn corners(self) -> [$p; 6] {
                let [[a, b, c], [d, e, f]] = self.0.map($tri::vertices);
                [a, b, c, d, e, f]
            }
        }
        impl crate::Centroid for $tri {
            type Point = $p;
            /// Returns the arithmetic mean of the three triangle vertices.
            fn centroid(&self) -> $p {
                $p::from_array((self.vertex_sum() * (1. / 3.)).narrow())
            }
        }
        impl crate::Centroid for $quad {
            type Point = $p;
            /// Weights the two triangle centers by their respective areas.
            fn centroid(&self) -> $p {
                $p::from_array(
                    surface_center(self.0.iter().map(|t| (t.vertex_sum(), t.double_area())))
                        .narrow(),
                )
            }
        }
        /// A nondegenerate triangular face with either winding.
        ///
        /// The face includes its edges and vertices. In 2D the triangle is
        /// filled. In 3D a ray can hit either side of the surface.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $tri(pub(crate) [$p; 3]);
        impl $tri {
            /// Rejects nonfinite, repeated and collinear vertices.
            pub fn try_new(a: $p, b: $p, c: $p) -> Option<Self> {
                let face = Self([a, b, c]);
                (face.0.iter().all(|p| p.to_vector().is_finite()) && face.double_area() > 0.)
                    .then_some(face)
            }
            /// Vertices in the supplied winding order.
            pub const fn vertices(self) -> [$p; 3] {
                self.0
            }
            /// Unsigned area in square units.
            pub fn area(self) -> f32 {
                (self.double_area() * 0.5) as f32
            }
            /// Nearest point on the face, including its boundary.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(self.closest(p).narrow())
            }
            /// Shortest distance to the finite face.
            pub fn distance(self, p: $p) -> f32 {
                (p.wide() - self.closest(p)).length() as f32
            }
            /// Applies a rigid motion, rejecting overflow and collapsed faces.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                let [a, b, c] = self.0.map(|p| pose * p);
                Self::try_new(a, b, c)
            }
        }
        #[doc=$description]
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $quad([$tri; 2]);
        impl $quad {
            /// Two faces sharing the internal diagonal.
            pub const fn triangles(self) -> [$tri; 2] {
                self.0
            }
            /// Sum of both face areas.
            pub fn area(self) -> f32 {
                ((self.0[0].double_area() + self.0[1].double_area()) * 0.5) as f32
            }
            /// Compares the witnesses on both component triangles before narrowing either point.
            fn closest(self, p: $p) -> Wide<$n> {
                nearer(p.wide(), self.0[0].closest(p), self.0[1].closest(p))
            }
            /// Nearest point on either face.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(self.closest(p).narrow())
            }
            /// Shortest distance to either face.
            pub fn distance(self, p: $p) -> f32 {
                (p.wide() - self.closest(p)).length() as f32
            }
            /// Applies a rigid motion, rejecting overflow and collapsed faces.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                let [a, b, c] = self.0[0].vertices();
                let d = self.0[1].vertices()[2];
                Self::try_new(pose * a, pose * b, pose * c, pose * d)
            }
        }
    };
}
faces!(
    Triangle2,
    Quad2,
    Point2,
    Isometry2,
    2,
    "A simple quadrilateral split along an interior diagonal."
);
faces!(
    Triangle3,
    Quad3,
    Point3,
    Isometry3,
    3,
    "Two triangular faces sharing the first-to-third diagonal, possibly nonplanar."
);

impl Triangle2 {
    /// Returns unsigned twice-area regardless of planar winding.
    fn double_area(self) -> f64 {
        let [a, b, c] = self.0;
        orient(a, b, c).abs()
    }
    /// Includes all three edges for either winding.
    pub fn contains(self, p: Point2) -> bool {
        let [a, b, c] = self.0;
        let sides = [orient(a, b, p), orient(b, c, p), orient(c, a, p)];
        sides.iter().all(|&s| s >= 0.) || sides.iter().all(|&s| s <= 0.)
    }
    /// Returns the query itself inside the triangle and the nearest boundary point outside.
    fn closest(self, p: Point2) -> Wide<2> {
        if self.contains(p) {
            p.wide()
        } else {
            boundary(p.wide(), self.0.map(Point2::wide))
        }
    }
    /// First forward hit distance, including zero for an inside start.
    pub fn ray_intersection(self, ray: Ray2) -> Option<f32> {
        if self.contains(ray.origin()) {
            return Some(0.);
        }
        let [a, b, c] = self.0;
        perimeter_hit([(a, b), (b, c), (c, a)].into_iter(), ray)
    }
}
impl Quad2 {
    /// Requires a simple perimeter in cyclic order with four noncollinear corners.
    pub fn try_new(a: Point2, b: Point2, c: Point2, d: Point2) -> Option<Self> {
        let turns = [
            orient(a, b, c),
            orient(b, c, d),
            orient(c, d, a),
            orient(d, a, b),
        ];
        if turns.contains(&0.) {
            return None;
        }
        let [a, b, c, d] = if turns[0] * turns[2] > 0. {
            [a, b, c, d]
        } else if turns[1] * turns[3] > 0. {
            [b, c, d, a]
        } else {
            return None;
        };
        Some(Self([
            Triangle2::try_new(a, b, c)?,
            Triangle2::try_new(a, c, d)?,
        ]))
    }
    /// Includes the perimeter and internal diagonal.
    pub fn contains(self, p: Point2) -> bool {
        self.0.iter().any(|t| t.contains(p))
    }
    /// First forward hit distance across both filled triangles.
    pub fn ray_intersection(self, ray: Ray2) -> Option<f32> {
        self.0
            .iter()
            .filter_map(|t| t.ray_intersection(ray))
            .min_by(f32::total_cmp)
    }
}
impl Triangle3 {
    /// Returns the winding-oriented area vector with magnitude equal to twice the triangle area.
    pub(crate) fn cross(self) -> Wide<3> {
        let vertices = self.0.map(Point3::wide);
        Wide([(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
            let [a, b, c] = vertices.map(|p| [p.0[i], p.0[j]]);
            crate::algorithms::orient_wide(a, b, c)
        }))
    }
    /// Returns twice the spatial triangle area in working precision.
    pub(crate) fn double_area(self) -> f64 {
        self.cross().length()
    }
    /// Unit normal following the right-hand winding rule.
    ///
    /// # Examples
    ///
    /// Reversing the vertex order flips the normal and preserves the area.
    ///
    /// ```
    /// use vonk_math::{Point3, Vector3};
    /// use vonk_geometry::Triangle3;
    ///
    /// let a = Point3::ORIGIN;
    /// let b = a + Vector3::X;
    /// let c = a + Vector3::Y;
    /// let front = Triangle3::try_new(a, b, c).ok_or("triangle")?;
    /// let back = Triangle3::try_new(a, c, b).ok_or("triangle")?;
    /// assert_eq!(front.normal(), Vector3::Z);
    /// assert_eq!(back.normal(), -front.normal());
    /// assert_eq!(front.area(), back.area());
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn normal(self) -> Vector3 {
        let n = self.cross();
        Vector3::from_array((n * (1. / n.length())).narrow())
    }
    /// Projects onto the closed triangle, including its edges and vertices.
    pub(crate) fn closest(self, p: Point3) -> Wide<3> {
        let [a, b, c] = self.0.map(Point3::wide);
        let p = p.wide();
        let n = self.cross();
        if [(a, b), (b, c), (c, a)]
            .into_iter()
            .all(|(u, v)| (v - u).cross(p - u).dot(n) >= 0.)
        {
            p - n * ((p - a).dot(n) / n.dot(n))
        } else {
            boundary(p, [a, b, c])
        }
    }
    /// Returns the first transverse hit on either side, including edges.
    ///
    /// Returns `None` for a miss, an unrepresentable distance or a ray
    /// parallel to the face, including one lying in its plane.
    pub fn ray_intersection(self, ray: Ray3) -> Option<f32> {
        self.ray_hit(ray).map(|(distance, _)| distance)
    }

    /// Returns transverse hit distance and weights in [`Self::vertices`] order.
    ///
    /// Either winding includes edges and the ray origin. Parallel or coplanar
    /// rays, misses and distances outside the finite scalar range return `None`.
    /// Each weight rounds independently. Uses constant time and storage.
    pub fn ray_hit(self, ray: Ray3) -> Option<(vonk_math::Scalar, vonk_math::Barycentric)> {
        use crate::algorithms::{orient3, projected_area};
        let o = ray.origin();
        let d = ray.direction().wide();
        let [a, b, c] = self.0;
        let denom = projected_area(a, b, c, d);
        if denom == 0. {
            return None;
        }
        // Evaluate all three Möller–Trumbore numerators relative to the ray.
        // Reversing a shared edge then negates the same determinant, even if
        // subtracting the first two weights from one would erase the third.
        let signs = [(b, c), (c, a), (a, b)].map(|(p, q)| projected_area(o, p, q, d));
        if signs.iter().any(|&v| v * denom < 0.) {
            return None;
        }
        let distance = hit(-orient3(a, b, c, o) / denom)?;
        Some((
            distance,
            vonk_math::Barycentric::try_from_signed_areas(signs, denom)?,
        ))
    }
}
impl Quad3 {
    /// Splits `abcd` into `abc` and `acd`; both must be valid triangles.
    pub fn try_new(a: Point3, b: Point3, c: Point3, d: Point3) -> Option<Self> {
        if b == d {
            return None;
        }
        let left = Triangle3::try_new(a, b, c)?;
        let right = Triangle3::try_new(a, c, d)?;
        if left.cross().dot(d.wide() - a.wide()) == 0. && left.cross().dot(right.cross()) < 0. {
            return None;
        }
        Some(Self([left, right]))
    }
    /// Nearest transverse ray hit across both faces.
    pub fn ray_intersection(self, ray: Ray3) -> Option<f32> {
        self.0
            .iter()
            .filter_map(|t| t.ray_intersection(ray))
            .min_by(f32::total_cmp)
    }
}
