//! Cartesian vectors with component-wise arithmetic and `f32` scaling.
//!
//! Components stay in Cartesian order for array conversions. Geometric
//! calculations use wider intermediates where squaring can overflow `f32`.
//!
//! Use a point for a location and a vector for the difference between
//! locations. When an operation requires a direction, decide how to handle a
//! zero displacement before normalizing.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub use vector2::Vector2;
pub use vector3::Vector3;
pub use vector4::Vector4;

/// Implements the same arithmetic for each vector dimension.
/// Assignment delegates to the corresponding binary operator.
macro_rules! impl_vector_ops {
    ($vector:ident, $($component:ident),+) => {
        /// Adds corresponding components of two vectors.
        impl Add for $vector {
            type Output = Self;

            /// Adds components along corresponding axes.
            fn add(self, rhs: Self) -> Self {
                Self { $($component: self.$component + rhs.$component),+ }
            }
        }

        /// Subtracts each right-hand component from its left-hand counterpart.
        impl Sub for $vector {
            type Output = Self;

            /// Returns the directed component difference, left operand minus right.
            fn sub(self, rhs: Self) -> Self {
                Self { $($component: self.$component - rhs.$component),+ }
            }
        }

        /// Scales every component by the same factor.
        impl Mul<f32> for $vector {
            type Output = Self;

            /// Scales each coordinate by the scalar on the right.
            fn mul(self, rhs: f32) -> Self {
                Self { $($component: self.$component * rhs),+ }
            }
        }

        /// Allows the scalar factor on either side of the vector.
        impl Mul<$vector> for f32 {
            type Output = $vector;

            /// Scales the right-hand vector without changing its axis order.
            fn mul(self, rhs: $vector) -> $vector {
                rhs * self
            }
        }

        /// Divides each component by the scalar using `f32` division.
        /// A zero divisor can produce infinities or `NaN`.
        impl Div<f32> for $vector {
            type Output = Self;

            /// Divides each component by the same floating-point scalar.
            fn div(self, rhs: f32) -> Self {
                Self { $($component: self.$component / rhs),+ }
            }
        }

        /// Negates every component, reversing the vector's direction.
        impl Neg for $vector {
            type Output = Self;

            /// Reverses the sign of every coordinate.
            fn neg(self) -> Self {
                Self { $($component: -self.$component),+ }
            }
        }

        /// Adds another vector in place.
        impl AddAssign for $vector {
            /// Accumulates the right-hand displacement into the stored components.
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        /// Subtracts another vector in place.
        impl SubAssign for $vector {
            /// Subtracts the right-hand displacement from the stored components.
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        /// Scales the vector in place.
        impl MulAssign<f32> for $vector {
            /// Scales the stored coordinates in place by a common factor.
            fn mul_assign(&mut self, rhs: f32) {
                *self = *self * rhs;
            }
        }

        /// Divides each component in place using the same rules as `/`.
        impl DivAssign<f32> for $vector {
            /// Divides the stored coordinates in place by a common divisor.
            fn div_assign(&mut self, rhs: f32) {
                *self = *self / rhs;
            }
        }
    };
}

/// Defines array conversions and operations that act independently on each axis.
macro_rules! impl_vector_components {
    ($vector:ident, $size:literal, $($component:ident),+) => {
        impl $vector {
            /// A vector with every component equal to one.
            pub const ONE: Self = Self::splat(1.0);

            /// Sets every component to `value`.
            pub const fn splat(value: f32) -> Self {
                Self { $($component: value),+ }
            }

            /// Reads components in Cartesian order, starting with x and y.
            pub const fn from_array(values: [f32; $size]) -> Self {
                let [$($component),+] = values;
                Self { $($component),+ }
            }

            /// Writes components in Cartesian order, starting with x and y.
            pub const fn to_array(self) -> [f32; $size] {
                [$(self.$component),+]
            }

            /// Returns whether all components are finite.
            pub const fn is_finite(self) -> bool {
                $(self.$component.is_finite())&&+
            }

            /// Returns whether any component is NaN.
            pub const fn is_nan(self) -> bool {
                $(self.$component.is_nan())||+
            }

            /// Compares each component using an inclusive absolute tolerance.
            /// Equal infinities match. NaNs and invalid (negative or non-finite)
            /// tolerances never match.
            pub fn abs_diff_eq(self, other: Self, tolerance: f32) -> bool {
                tolerance.is_finite() && tolerance >= 0.0
                    $(&& (self.$component == other.$component
                        || (self.$component - other.$component).abs() <= tolerance))+
            }

            /// Returns the absolute value of each component.
            pub fn abs(self) -> Self {
                Self { $($component: self.$component.abs()),+ }
            }

            /// Takes the smaller value on each axis using [`f32::min`].
            pub fn min(self, other: Self) -> Self {
                Self { $($component: self.$component.min(other.$component)),+ }
            }

            /// Takes the larger value on each axis using [`f32::max`].
            pub fn max(self, other: Self) -> Self {
                Self { $($component: self.$component.max(other.$component)),+ }
            }

            /// Restricts each component to its inclusive bounds.
            ///
            /// # Panics
            ///
            /// Panics if any lower bound exceeds its upper bound or a bound is NaN.
            pub fn clamp(self, min: Self, max: Self) -> Self {
                Self { $($component: self.$component.clamp(min.$component, max.$component)),+ }
            }

            /// Multiplies corresponding components.
            pub fn component_mul(self, other: Self) -> Self {
                Self { $($component: self.$component * other.$component),+ }
            }

            /// Divides corresponding components using `f32` division.
            pub fn component_div(self, other: Self) -> Self {
                Self { $($component: self.$component / other.$component),+ }
            }

            /// Rounds each component toward negative infinity.
            pub fn floor(self) -> Self {
                Self { $($component: self.$component.floor()),+ }
            }

            /// Rounds each component toward positive infinity.
            pub fn ceil(self) -> Self {
                Self { $($component: self.$component.ceil()),+ }
            }

            /// Rounds to the nearest integer on each axis, with ties away from zero.
            pub fn round(self) -> Self {
                Self { $($component: self.$component.round()),+ }
            }
        }

        impl From<[f32; $size]> for $vector {
            /// Constructs a vector from components supplied in axis order.
            fn from(values: [f32; $size]) -> Self {
                Self::from_array(values)
            }
        }

        impl From<$vector> for [f32; $size] {
            /// Returns the components in axis order without normalization or conversion.
            fn from(vector: $vector) -> Self {
                vector.to_array()
            }
        }
    };
}

macro_rules! impl_vector_math {
    ($vector:ident, $($component:ident),+) => {
        impl $vector {
            /// Returns each signed fractional part using [`f32::fract`].
            pub fn fract(self)->Self{Self::new($(self.$component.fract()),+)}
            /// Takes each reciprocal, mapping signed zeros to signed infinities.
            pub fn recip(self)->Self{Self::new($(self.$component.recip()),+)}
            /// Takes the reciprocal square root of each component using [`crate::rsqrt`].
            pub fn rsqrt(self)->Self{Self::new($(crate::rsqrt(self.$component)),+)}
            /// Tests whether each component is within `tol` of zero.
            ///
            /// Negative or nonfinite tolerances always fail.
            pub fn is_near_zero(self,tol:f32)->bool{self.abs_diff_eq(Self::ZERO,tol)}
            /// Removes the projection onto `axis`, leaving the perpendicular component.
            ///
            /// The axis need not have unit length. A zero or nonfinite axis
            /// produces all NaNs, as in [`Self::project_onto`].
            pub fn reject(self,axis:Self)->Self{
                let k=self.projection_scale(axis);
                Self::new($((self.$component as f64-k*axis.$component as f64) as f32),+)
            }
            /// Returns the unsigned angle in `[0, π]` between two directions.
            ///
            /// A zero or nonfinite vector has no direction and gives `None`.
            pub fn angle_between(self,b:Self)->Option<crate::Radians>{
                let a=self.try_normalize()?;
                let b=b.try_normalize()?;
                // The half-angle formula retains small separations even when
                // the dot product would round to 1 or -1.
                Some(crate::Radians::new(2.*(a-b).length().atan2((a+b).length())))
            }
            /// Blends normalized directions linearly and normalizes the result.
            ///
            /// Returns `None` if an input or the blend has no direction, as
            /// happens halfway between opposite directions.
            pub fn nlerp(self,b:Self,t:f32)->Option<Self>{
                self.try_normalize()?.lerp(b.try_normalize()?,t).try_normalize()
            }
            /// Interpolates along the shortest great-circle arc at constant angular speed.
            ///
            /// Values outside `[0, 1]` extrapolate. Returns `None` for a nonfinite
            /// factor, an undefined direction, or opposite directions, which
            /// have no unique shortest arc.
            pub fn slerp(self,b:Self,t:f32)->Option<Self>{
                let a=self.try_normalize()?;
                let b=b.try_normalize()?;
                if !t.is_finite()||a == -b{return None}
                if a==b || t==0.{return Some(a)}
                if t==1.{return Some(b)}
                let tangent=b.reject(a).try_normalize()?;
                let angle=a.angle_between(b)?.to_radians() as f64*t as f64;
                let (s,c)=angle.sin_cos();
                (a*c as f32+tangent*s as f32).try_normalize()
            }
            /// Deterministic perpendicular unit direction, or `None` for zero/nonfinite input.
            pub fn orthogonal(self)->Option<Self>{
                let a=self.try_normalize()?;
                let axis=[$(Self{ $component:1., ..Self::ZERO }),+].into_iter()
                    .min_by(|x,y|x.dot_wide(a).abs().total_cmp(&y.dot_wide(a).abs()))?;
                axis.reject(a).try_normalize()
            }
            /// Builds an orthonormal pair preserving the direction of `self`.
            ///
            /// Uses the same independence threshold as [`Self::gram_schmidt`].
            pub fn orthonormalize(self,b:Self)->Option<[Self;2]>{Self::gram_schmidt([self,b])}
            /// Builds orthonormal directions in input order using modified Gram–Schmidt.
            ///
            /// Returns `None` if there are more inputs than dimensions, any
            /// direction is invalid, or a normalized input has residual length
            /// at most `1e-6` after two passes against the preceding axes.
            pub fn gram_schmidt<const N: usize>(mut v: [Self; N]) -> Option<[Self; N]> {
                if N > Self::ZERO.to_array().len() {
                    return None;
                }
                for i in 0..N {
                    let mut u = v[i].try_normalize()?;
                    // Nearly dependent inputs amplify rounding along earlier axes.
                    for _ in 0..2 {
                        for &axis in &v[..i] {
                            u = u.reject(axis);
                        }
                    }
                    if u.length() <= 1e-6 {
                        return None;
                    }
                    v[i] = u.try_normalize()?;
                }
                Some(v)
            }
            // Every finite f32 product fits in f64, even for subnormal components.
            /// Accumulates products in double precision before the caller rounds the result.
            pub(crate) fn dot_wide(self, other: Self) -> f64 {
                0.0 $(+ f64::from(self.$component) * f64::from(other.$component))+
            }

            /// Returns the sum of corresponding component products.
            pub fn dot(self, other: Self) -> f32 {
                self.dot_wide(other) as f32
            }

            /// Returns the squared Euclidean length without taking a square root.
            /// A very small or large square can round to zero or infinity.
            pub fn length_squared(self) -> f32 {
                self.dot(self)
            }

            /// Returns the Euclidean length, rounding to `f32` after the square root.
            pub fn length(self) -> f32 {
                self.dot_wide(self).sqrt() as f32
            }

            /// Returns the squared Euclidean distance to `other`.
            pub fn distance_squared(self, other: Self) -> f32 {
                (other - self).length_squared()
            }

            /// Returns the Euclidean distance to `other`.
            pub fn distance(self, other: Self) -> f32 {
                (other - self).length()
            }

            /// Returns a unit vector pointing in the same direction.
            ///
            /// Returns `None` for zero or nonfinite inputs. Call this directly
            /// even when [`Self::length_squared`] rounds to zero or infinity.
            /// Every finite nonzero input has a direction.
            pub fn try_normalize(self) -> Option<Self> {
                let squared = self.dot_wide(self);
                if squared == 0.0 || !squared.is_finite() {
                    return None;
                }
                let inverse = squared.sqrt().recip();
                Some(Self { $($component: (f64::from(self.$component) * inverse) as f32),+ })
            }

            /// Returns the unit direction, or all NaNs for zero or non-finite inputs.
            /// Use [`Self::try_normalize`] to handle invalid directions explicitly.
            pub fn normalize(self) -> Self {
                self.try_normalize().unwrap_or(Self::splat(f32::NAN))
            }

            /// Returns the unit direction, falling back to zero for invalid inputs.
            pub fn normalize_or_zero(self) -> Self {
                self.try_normalize().unwrap_or(Self::ZERO)
            }

            /// Normalizes each direction in place, replacing invalid directions with zero.
            pub fn normalize_or_zero_batch(vectors: &mut [Self]) {
                for vector in vectors {
                    *vector = vector.normalize_or_zero();
                }
            }

            /// Adds `delta * scale` to each corresponding value in place.
            /// Useful for updating positions from velocities and a time step.
            /// Uses the same `f32` rounding and overflow rules as `+=` and `*`.
            ///
            /// # Panics
            ///
            /// Panics before writing if the slice lengths differ.
            pub fn add_scaled_batch(values: &mut [Self], deltas: &[Self], scale: f32) {
                assert_eq!(values.len(), deltas.len(), "one delta per value required");
                for (value, delta) in values.iter_mut().zip(deltas) {
                    *value += *delta * scale;
                }
            }

            /// Interpolates from `self` at zero to `other` at one.
            /// Values outside that range extrapolate along the line.
            pub fn lerp(self, other: Self, t: f32) -> Self {
                // Preserve both endpoints even when their magnitudes differ
                // too much for the smaller one to survive subtraction.
                if t == 0.0 {
                    return self;
                }
                if t == 1.0 {
                    return other;
                }
                let t = f64::from(t);
                Self {
                    $($component: {
                        let start = f64::from(self.$component);
                        (start + (f64::from(other.$component) - start) * t) as f32
                    }),+
                }
            }

            // Keep the scale wide: projecting onto a tiny axis can require a
            // factor larger than f32::MAX even when the result is small.
            /// Returns the coefficient of a nonzero, not necessarily normalized projection axis.
            fn projection_scale(self, axis: Self) -> f64 {
                let squared = axis.dot_wide(axis);
                if squared == 0.0 || !squared.is_finite() {
                    return f64::NAN;
                }
                self.dot_wide(axis) / squared
            }

            /// Projects onto the line through `axis`, which need not have unit length.
            /// A zero or non-finite axis produces all NaNs.
            #[inline]
            pub fn project_onto(self, axis: Self) -> Self {
                axis.scaled_wide(self.projection_scale(axis))
            }

            /// Projects onto a unit axis, skipping division by its squared length.
            /// The caller must supply a unit vector. For other axes use [`Self::project_onto`].
            /// Rounding in the unit axis can slightly change the result.
            ///
            /// # Panics
            ///
            /// With debug assertions enabled, panics if the squared axis length
            /// is nonfinite or differs from one by more than `1e-6`.
            pub fn project_onto_unit(self, axis: Self) -> Self {
                debug_assert!((axis.length_squared() - 1.0).abs() <= 1e-6);
                axis.scaled_wide(self.dot_wide(axis))
            }

            /// Applies a double-precision factor before rounding each output component.
            fn scaled_wide(self, scale: f64) -> Self {
                Self { $($component: (scale * f64::from(self.$component)) as f32),+ }
            }

            /// Reflects across the hyperplane perpendicular to `normal`.
            /// The normal can have any finite nonzero length; otherwise all
            /// components of the result are NaN.
            pub fn reflect(self, normal: Self) -> Self {
                self.reflect_scaled(normal, self.projection_scale(normal))
            }

            /// Reflects using a unit normal, skipping division by its squared length.
            /// The caller must supply a unit vector. For other normals use [`Self::reflect`].
            /// Rounding in the unit normal can slightly change the result.
            ///
            /// # Panics
            ///
            /// With debug assertions enabled, panics if the squared normal length
            /// is nonfinite or differs from one by more than `1e-6`.
            pub fn reflect_unit(self, normal: Self) -> Self {
                debug_assert!((normal.length_squared() - 1.0).abs() <= 1e-6);
                self.reflect_scaled(normal, self.dot_wide(normal))
            }

            /// Reflects across a normal using the previously computed projection coefficient.
            fn reflect_scaled(self, normal: Self, projection_scale: f64) -> Self {
                let scale = 2.0 * projection_scale;
                Self {
                    $($component: (f64::from(self.$component)
                        - scale * f64::from(normal.$component)) as f32),+
                }
            }
        }
    };
}

impl_vector_ops!(Vector2, x, y);
impl_vector_components!(Vector2, 2, x, y);
impl_vector_math!(Vector2, x, y);

impl_vector_ops!(Vector3, x, y, z);
impl_vector_components!(Vector3, 3, x, y, z);
impl_vector_math!(Vector3, x, y, z);

impl_vector_ops!(Vector4, x, y, z, w);
impl_vector_components!(Vector4, 4, x, y, z, w);
impl_vector_math!(Vector4, x, y, z, w);

mod vector2 {
    //! Planar vectors, oriented areas and counterclockwise rotations.

    use super::Vector3;

    /// A two-dimensional `f32` vector. Defaults to [`Vector2::ZERO`].
    ///
    /// Add and subtract vectors component by component. Multiply or divide by an
    /// `f32` to scale both components.
    /// Use [`crate::Transform2::transform_point2`] for positions and
    /// [`crate::Transform2::transform_vector2`] for directions.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::Vector2;
    ///
    /// let mut position = Vector2::new(1.0, -2.0);
    /// position += Vector2::X * 3.0;
    /// assert_eq!((position.x, position.y), (4.0, -2.0));
    /// ```
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[must_use]
    pub struct Vector2 {
        /// Component along the x-axis.
        pub x: f32,
        /// Component along the y-axis.
        pub y: f32,
    }

    impl Vector2 {
        /// The zero vector.
        pub const ZERO: Self = Self::new(0.0, 0.0);
        /// Unit vector along the positive x-axis.
        pub const X: Self = Self::new(1.0, 0.0);
        /// Unit vector along the positive y-axis.
        pub const Y: Self = Self::new(0.0, 1.0);
        /// Unit vector along the negative x-axis.
        pub const NEG_X: Self = Self::new(-1.0, 0.0);
        /// Unit vector along the negative y-axis.
        pub const NEG_Y: Self = Self::new(0.0, -1.0);

        /// Creates a vector from its Cartesian components.
        pub const fn new(x: f32, y: f32) -> Self {
            Self { x, y }
        }

        /// Returns this vector rotated 90 degrees counterclockwise.
        pub const fn perp(self) -> Self {
            Self::new(-self.y, self.x)
        }

        /// Returns the signed area of the parallelogram spanned by the vectors.
        ///
        /// A positive result means `other` is counterclockwise from `self`.
        /// A negative result indicates clockwise order. Collinear vectors
        /// span zero area.
        pub fn perp_dot(self, other: Self) -> f32 {
            self.perp().dot(other)
        }

        /// Returns the refracted unit direction for an incoming ray.
        ///
        /// Supply the incident refractive index divided by the transmitted
        /// index. The ratio must be finite and positive. The normal must
        /// face the incoming ray (`self · normal ≤ 0`).
        ///
        /// Returns `None` for invalid directions or ratios, a back-facing
        /// normal, or total internal reflection.
        pub fn refract(self, normal: Self, ratio: f32) -> Option<Self> {
            if !ratio.is_finite() || ratio <= 0. || !self.is_finite() || self == Self::ZERO {
                return None;
            }
            let n = normal.try_normalize()?;
            let dot = self.dot_wide(normal);
            if dot > 0. {
                return None;
            }
            if ratio == 1. {
                return self.try_normalize();
            }
            // Rounding unit directions first can move a grazing ray across
            // the critical angle. Both projections share the same scale.
            let cross = self.dot_wide(normal.perp());
            let sine = f64::from(ratio) * cross / cross.hypot(dot);
            if sine.abs() > 1. {
                return None;
            }
            let cosine = (1. - sine * sine).sqrt();
            (n.perp() * sine as f32 - n * cosine as f32).try_normalize()
        }

        /// Rotates counterclockwise around the origin using a typed angle.
        pub fn rotate_angle(self, angle: crate::Radians) -> Self {
            self.rotate(angle.to_radians())
        }

        /// Rotates counterclockwise by raw radians. See [`Self::rotate_angle`] for typed angles.
        pub fn rotate(self, radians: f32) -> Self {
            self.rotate_sin_cos(radians.sin_cos())
        }

        /// Rotates counterclockwise using the pair returned by [`f32::sin_cos`]
        /// or [`crate::Radians::sin_cos`].
        ///
        /// Compute the pair once when rotating many points by the same angle.
        /// The order is `(sine, cosine)`.
        pub fn rotate_sin_cos(self, (sin, cos): (f32, f32)) -> Self {
            Self::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
        }

        /// Appends a z-component to form a three-dimensional vector.
        pub const fn extend(self, z: f32) -> Vector3 {
            Vector3::new(self.x, self.y, z)
        }
    }
}

mod vector3 {
    //! Spatial vectors and the right-handed cross product.

    use super::{Vector2, Vector4};

    /// A three-dimensional `f32` vector. Defaults to [`Vector3::ZERO`].
    ///
    /// Add and subtract vectors component by component. Multiply or divide by an
    /// `f32` to scale all three components.
    /// Multiply a [`crate::UnitQuaternion`] by a vector to rotate it.
    /// Use [`crate::Transform3::transform_point3`] for positions and
    /// [`crate::Transform3::transform_vector3`] for directions.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::Vector3;
    ///
    /// let mut position = Vector3::new(1.0, -2.0, 3.0);
    /// position -= Vector3::Z / 2.0;
    /// assert_eq!((position.x, position.y, position.z), (1.0, -2.0, 2.5));
    /// ```
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[must_use]
    pub struct Vector3 {
        /// Component along the x-axis.
        pub x: f32,
        /// Component along the y-axis.
        pub y: f32,
        /// Component along the z-axis.
        pub z: f32,
    }

    impl Vector3 {
        /// Refracts an incident ray through a facing normal at a positive index ratio.
        /// Invalid directions and total internal reflection return `None`.
        pub fn refract(self, normal: Self, ratio: f32) -> Option<Self> {
            if !ratio.is_finite() || ratio <= 0. || self.dot_wide(normal) > 0. {
                return None;
            }
            let unit = |v: Self| {
                let length = v.dot_wide(v).sqrt();
                v.to_array().map(|x| f64::from(x) / length)
            };
            let i = unit(self);
            let n = unit(normal);
            let dot = (0..3).map(|k| i[k] * n[k]).sum::<f64>();
            let tangent: [f64; 3] = std::array::from_fn(|k| f64::from(ratio) * (i[k] - dot * n[k]));
            let cosine = (1. - tangent.iter().map(|x| x * x).sum::<f64>()).sqrt();
            Self::from_array(std::array::from_fn(|k| (tangent[k] - cosine * n[k]) as f32))
                .try_normalize()
        }
        /// The zero vector.
        pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
        /// Unit vector along the positive x-axis.
        pub const X: Self = Self::new(1.0, 0.0, 0.0);
        /// Unit vector along the positive y-axis.
        pub const Y: Self = Self::new(0.0, 1.0, 0.0);
        /// Unit vector along the positive z-axis.
        pub const Z: Self = Self::new(0.0, 0.0, 1.0);
        /// Unit vector along the negative x-axis.
        pub const NEG_X: Self = Self::new(-1.0, 0.0, 0.0);
        /// Unit vector along the negative y-axis.
        pub const NEG_Y: Self = Self::new(0.0, -1.0, 0.0);
        /// Unit vector along the negative z-axis.
        pub const NEG_Z: Self = Self::new(0.0, 0.0, -1.0);

        /// Creates a vector from its Cartesian components.
        pub const fn new(x: f32, y: f32, z: f32) -> Self {
            Self { x, y, z }
        }

        /// Returns the right-handed cross product, perpendicular to both vectors.
        ///
        /// Its length is the area of the spanned parallelogram. For a unit
        /// surface normal, use [`Self::try_normalize`] to handle collinear edges.
        ///
        /// # Examples
        ///
        /// ```
        /// use vonk_math::Vector3;
        ///
        /// let area = (2.0 * Vector3::X).cross(3.0 * Vector3::Y);
        /// assert_eq!(area, 6.0 * Vector3::Z);
        /// assert_eq!(area.try_normalize(), Some(Vector3::Z));
        /// ```
        pub fn cross(self, other: Self) -> Self {
            let a = self.to_array().map(f64::from);
            let b = other.to_array().map(f64::from);
            Self::from_array(Self::cross_f64(a, b).map(|v| v as f32))
        }

        /// Returns the right-handed cross product without narrowing either operand or result.
        ///
        /// Use this for intermediate geometry calculations that already use `f64`.
        /// [`Self::cross`] rounds its final components to `f32`.
        #[must_use]
        #[inline]
        pub fn cross_f64([x, y, z]: [f64; 3], [u, v, w]: [f64; 3]) -> [f64; 3] {
            [y * w - z * v, z * u - x * w, x * v - y * u]
        }

        /// Appends a w-component to form a four-dimensional vector.
        pub const fn extend(self, w: f32) -> Vector4 {
            Vector4::new(self.x, self.y, self.z, w)
        }

        /// Discards the z-component, preserving x and y.
        pub const fn truncate(self) -> Vector2 {
            Vector2::new(self.x, self.y)
        }
    }
}

mod vector4 {
    //! Four-component vectors, including homogeneous coordinates before division.

    use super::Vector3;

    /// A four-dimensional `f32` vector. Defaults to [`Vector4::ZERO`].
    ///
    /// Add and subtract vectors component by component. Multiply or divide by an
    /// `f32` to scale all four components.
    /// In homogeneous coordinates, use `w = 1` for points and `w = 0` for
    /// directions. [`crate::Affine3`] handles this distinction for 3D inputs.
    /// For quaternion multiplication in `[x, y, z, w]` order, use [`crate::Quaternion`].
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::{Vector3, Vector4};
    ///
    /// let mut point = Vector3::new(1.0, -2.0, 3.0).extend(1.0);
    /// point += Vector4::X * 3.0;
    /// assert_eq!(point.to_array(), [4.0, -2.0, 3.0, 1.0]);
    /// ```
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[must_use]
    pub struct Vector4 {
        /// Component along the x-axis.
        pub x: f32,
        /// Component along the y-axis.
        pub y: f32,
        /// Component along the z-axis.
        pub z: f32,
        /// Component along the w-axis.
        pub w: f32,
    }

    impl Vector4 {
        /// The zero vector.
        pub const ZERO: Self = Self::new(0.0, 0.0, 0.0, 0.0);
        /// Unit vector along the positive x-axis.
        pub const X: Self = Self::new(1.0, 0.0, 0.0, 0.0);
        /// Unit vector along the positive y-axis.
        pub const Y: Self = Self::new(0.0, 1.0, 0.0, 0.0);
        /// Unit vector along the positive z-axis.
        pub const Z: Self = Self::new(0.0, 0.0, 1.0, 0.0);
        /// Unit vector along the positive w-axis.
        pub const W: Self = Self::new(0.0, 0.0, 0.0, 1.0);
        /// Unit vector along the negative x-axis.
        pub const NEG_X: Self = Self::new(-1.0, 0.0, 0.0, 0.0);
        /// Unit vector along the negative y-axis.
        pub const NEG_Y: Self = Self::new(0.0, -1.0, 0.0, 0.0);
        /// Unit vector along the negative z-axis.
        pub const NEG_Z: Self = Self::new(0.0, 0.0, -1.0, 0.0);
        /// Unit vector along the negative w-axis.
        pub const NEG_W: Self = Self::new(0.0, 0.0, 0.0, -1.0);

        /// Creates a vector from its Cartesian components.
        pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
            Self { x, y, z, w }
        }

        /// Discards `w` and preserves the first three components unchanged.
        ///
        /// For perspective division use [`crate::Homogeneous3::try_point`].
        pub const fn truncate(self) -> Vector3 {
            Vector3::new(self.x, self.y, self.z)
        }
    }
}
