//! Cartesian positions whose differences are displacement vectors.
//!
//! Adding a vector translates a point. Subtracting two points gives a vector in
//! their shared frame. Converting a point to a vector makes the choice of the
//! origin explicit.

use crate::*;
use std::ops::{Add, Sub};

macro_rules! point {
    ($p:ident, $v:ident, $n:literal, $($x:ident),+) => {
        /// A Cartesian position that defaults to the origin.
        ///
        /// Add a vector to move a point. Subtract two points to obtain the
        /// displacement from the right point to the left.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use vonk_math::{", stringify!($p), ", ", stringify!($v), "};")]
        ///
        #[doc = concat!("let start = ", stringify!($p), "::ORIGIN;")]
        #[doc = concat!("let end = start + ", stringify!($v), "::X;")]
        #[doc = concat!("assert_eq!(end - start, ", stringify!($v), "::X);")]
        /// ```
        ///
        /// Adding two positions is undefined:
        ///
        /// ```compile_fail
        #[doc = concat!("let p = vonk_math::", stringify!($p), "::ORIGIN;")]
        /// let invalid = p + p;
        /// ```
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[must_use]
        pub struct $p {
            $(
                #[doc = concat!("Signed coordinate along the `", stringify!($x), "` axis.")]
                pub $x: f32,
            )+
        }

        impl $p {
            /// All coordinates zero.
            pub const ORIGIN: Self = Self::from_vector($v::ZERO);

            /// Coordinates in axis order.
            pub const fn new($($x: f32),+) -> Self {
                Self { $($x),+ }
            }

            /// Position displaced from the origin by `v`.
            pub const fn from_vector(v: $v) -> Self {
                Self::new($(v.$x),+)
            }

            /// Displacement from the origin.
            pub const fn to_vector(self) -> $v {
                $v::new($(self.$x),+)
            }

            /// Reads coordinates in axis order.
            pub const fn from_array(a: [f32; $n]) -> Self {
                Self::from_vector($v::from_array(a))
            }

            /// Coordinates in axis order.
            pub const fn to_array(self) -> [f32; $n] {
                self.to_vector().to_array()
            }

            /// Returns the Euclidean distance, rounding to `f32` after the square root.
            pub fn distance(self, b: Self) -> f32 {
                let squared = 0.0_f64 $(+ (f64::from(self.$x) - f64::from(b.$x)).powi(2))+;
                squared.sqrt() as f32
            }

            /// Interpolates toward `b`, extrapolating when `t` lies outside `[0, 1]`.
            pub fn lerp(self, b: Self, t: f32) -> Self {
                Self::from_vector(self.to_vector().lerp(b.to_vector(), t))
            }
        }

        impl Sub for $p {
            type Output = $v;
            /// Returns the displacement from the right-hand position to the left-hand position.
            fn sub(self, b: Self) -> $v {
                self.to_vector() - b.to_vector()
            }
        }
        impl Add<$v> for $p {
            type Output = Self;
            /// Translates the position by the supplied displacement.
            fn add(self, v: $v) -> Self {
                Self::from_vector(self.to_vector() + v)
            }
        }
        impl Sub<$v> for $p {
            type Output = Self;
            /// Translates the position by the negative of the supplied displacement.
            fn sub(self, v: $v) -> Self {
                Self::from_vector(self.to_vector() - v)
            }
        }
        crate::comparison::compare!($p, $p::to_array);
    };
}
point!(Point2, Vector2, 2, x, y);
point!(Point3, Vector3, 3, x, y, z);

macro_rules! apply {
    ($p:ident, $v:ident, $n:ident, $point:ident, $vector:ident,
     $t:ident, $a:ident, $m:ident, $compact:ident) => {
        apply!(@position $t, $p, $v, $point, $vector);
        apply!(@position $a, $p, $v, $point, $vector);
        apply!(@position $m, $p, $v, $point, $vector);

        impl $t {
            /// Applies the inverse transpose and normalizes, returning `None` for singular or invalid linear maps.
            pub fn transform_normal(self, normal: $n) -> Option<$n> {
                self.to_affine().transform_normal(normal)
            }
        }

        impl $a {
            /// Applies the inverse transpose and normalizes, returning `None` if either step fails.
            pub fn transform_normal(self, normal: $n) -> Option<$n> {
                self.try_transform_normal(normal)
            }
        }

        impl $m {
            /// Transforms a normal by the inverse transpose of the affine linear part.
            ///
            /// Returns `None` for a non-affine last row or failed inversion or normalization.
            pub fn transform_normal(self, normal: $n) -> Option<$n> {
                $a::from($compact::try_from(self).ok()?).transform_normal(normal)
            }
        }
    };
    (@position $ty:ident, $p:ident, $v:ident, $point:ident, $vector:ident) => {
        impl $ty {
            /// Applies the affine map including translation, without perspective division.
            pub fn transform_point(self, point: $p) -> $p {
                $p::from_vector(self.$point(point.to_vector()))
            }

            /// Applies only the linear part, leaving translation out of displacements.
            pub fn transform_vector(self, vector: $v) -> $v {
                self.$vector(vector)
            }
        }
    };
}
apply!(
    Point2,
    Vector2,
    Normal2,
    transform_point2,
    transform_vector2,
    Transform2,
    Affine2,
    Matrix3,
    Matrix2x3
);
apply!(
    Point3,
    Vector3,
    Normal3,
    transform_point3,
    transform_vector3,
    Transform3,
    Affine3,
    Matrix4,
    Matrix3x4
);
