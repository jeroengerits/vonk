//! Planar faces with ordered vertices and ray queries.

use crate::Ray2;
use crate::paths::Widen;
use crate::paths::{Wide, orient, perimeter_hit};
use crate::traits::adapt;
use vonk_math::{Isometry2, Point2};
crate::traits::vertices!(
    Triangle2,
    Point2,
    crate::Aabb2,
    vertices,
    vonk_math::UnitVector2
);
crate::traits::vertices!(Quad2, Point2, crate::Aabb2, corners);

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
    (proximity $p:ident, $($face:ident),+) => {
        $(
            impl $face {
                /// Nearest point on the face, including its boundary.
                pub fn closest_point(self, p: $p) -> $p {
                    $p::from_array(self.closest(p).narrow())
                }
                /// Shortest distance to the finite face.
                pub fn distance(self, p: $p) -> f32 {
                    (p.wide() - self.closest(p)).length() as f32
                }
            }
        )+
    };
    ($tri:ident,$quad:ident,$p:ident,$ray:ident,$pose:ident,$n:literal,$description:literal) => {
        faces!(proximity $p, $tri, $quad);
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
        /// The filled triangle includes its edges and vertices.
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
            /// Returns the nearest forward ray hit across both component triangles.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                self.0.iter().filter_map(|t| t.ray_intersection(ray)).min_by(f32::total_cmp)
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
    Ray2,
    Isometry2,
    2,
    "A simple quadrilateral split along an interior diagonal."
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
}
