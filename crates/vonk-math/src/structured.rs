//! Diagonal and rectangular matrices, translations, shears and exact fractions.
//!
//! Use a structured map to retain the meaning of its parameters. Convert to a
//! general matrix or affine map when combining operations that do not preserve
//! that structure.

use crate::*;
use std::ops::Mul;

/// Three rows, two columns; transpose of [`Matrix2x3`].
pub type Matrix3x2 = Matrix<f32, 3, 2>;
/// Four rows, three columns; transpose of [`Matrix3x4`].
pub type Matrix4x3 = Matrix<f32, 4, 3>;

/// A square matrix stored as its diagonal entries.
///
/// Inversion takes the reciprocal of each entry. The empty diagonal is
/// invertible because it contains no zero entries.
///
/// # Examples
///
/// ```
/// use vonk_math::DiagonalMatrix;
///
/// let scale = DiagonalMatrix::new([2.0, -4.0]);
/// assert_eq!(scale.try_inverse(), Some(DiagonalMatrix::new([0.5, -0.25])));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct DiagonalMatrix<const N: usize>([f32; N]);
impl<const N: usize> ApproxEq for DiagonalMatrix<N> {
    /// Checks absolute or relative tolerance for every stored diagonal entry.
    fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
        VectorN::from(self.0).relative_eq(VectorN::from(b.0), a, r)
    }
    /// Checks representable-step distance independently on each diagonal entry.
    fn ulps_eq(self, b: Self, n: u32) -> bool {
        VectorN::from(self.0).ulps_eq(VectorN::from(b.0), n)
    }
}
impl<const N: usize> DiagonalMatrix<N> {
    /// Stores arbitrary factors in axis order.
    pub const fn new(d: [f32; N]) -> Self {
        Self(d)
    }
    /// Supplies explicit off-diagonal zeros.
    pub fn to_matrix(self) -> Matrix<f32, N, N> {
        Matrix::from_array(std::array::from_fn(|i| {
            let mut row = [0.; N];
            row[i] = self.0[i];
            row
        }))
    }
    /// Rejects nonfinite inputs, zero factors and overflowing reciprocals.
    pub fn try_inverse(self) -> Option<Self> {
        let d = self.0.map(f32::recip);
        (self.0.into_iter().chain(d).all(f32::is_finite)).then_some(Self(d))
    }
}
impl<const N: usize> Mul for DiagonalMatrix<N> {
    type Output = Self;
    /// Composes diagonal maps by multiplying corresponding diagonal entries.
    fn mul(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] * b.0[i]))
    }
}
impl<const N: usize> Mul<VectorN<f32, N>> for DiagonalMatrix<N> {
    type Output = VectorN<f32, N>;
    /// Scales each vector component by its matching diagonal entry.
    fn mul(self, v: Self::Output) -> Self::Output {
        VectorN::from_array(std::array::from_fn(|i| self.0[i] * v[i]))
    }
}

macro_rules! maps {
    ($t:ident,$s:ident,$a:ident,$m:ident,$v:ident,$p:ident) => {
        /// A displacement applied to points while leaving directions unchanged.
        ///
        /// The default displacement is zero.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use vonk_math::{", stringify!($t), ", ", stringify!($v), "};")]
        ///
        #[doc = concat!("let v = ", stringify!($v), "::X;")]
        #[doc = concat!("let shift = ", stringify!($t), "::new(v);")]
        /// assert_eq!(shift * v, v);
        /// ```
        #[derive(Clone, Copy, Debug, PartialEq, Default)]
        #[must_use]
        pub struct $t(pub $v);
        impl $t {
            /// World displacement.
            pub const fn new(v: $v) -> Self {
                Self(v)
            }
            /// Negates the offset.
            pub fn inverse(self) -> Self {
                Self(-self.0)
            }
            /// Supplies an identity linear part.
            pub const fn to_affine(self) -> $a {
                $a::new($m::IDENTITY, self.0)
            }
        }
        #[expect(
            clippy::suspicious_arithmetic_impl,
            reason = "Composing translations adds their offsets"
        )]
        impl Mul for $t {
            type Output = Self;
            /// Composes translations by adding their displacement vectors.
            fn mul(self, b: Self) -> Self {
                Self(self.0 + b.0)
            }
        }
        #[expect(
            clippy::suspicious_arithmetic_impl,
            reason = "Applying a translation adds its offset to the point"
        )]
        impl Mul<$p> for $t {
            type Output = $p;
            /// Offsets a position by the stored translation vector.
            fn mul(self, p: $p) -> $p {
                p + self.0
            }
        }
        impl Mul<$v> for $t {
            type Output = $v;
            /// Leaves a direction unchanged because translation acts only on positions.
            fn mul(self, v: $v) -> $v {
                v
            }
        }
        impl Mul<$v> for $s {
            type Output = $v;
            /// Applies the shear's linear part to the supplied direction.
            fn mul(self, v: $v) -> $v {
                self.to_affine().linear * v
            }
        }
        impl Mul<$p> for $s {
            type Output = $p;
            /// Shears a position about the origin without an added translation.
            fn mul(self, p: $p) -> $p {
                $p::from_vector(self * p.to_vector())
            }
        }
        crate::comparison::compare!($t, |x: $t| [x.0]);
        crate::comparison::compare!($s, |x: $s| [x.to_affine().linear]);
    };
}
maps!(Translation2, Shear2, Affine2, Matrix2, Vector2, Point2);
maps!(Translation3, Shear3, Affine3, Matrix3, Vector3, Point3);

/// A shear that adds `xy * y` to `x` and leaves `y` unchanged.
///
/// The default coefficient is zero, giving the identity.
///
/// # Examples
///
/// ```
/// use vonk_math::{Shear2, Vector2};
///
/// assert_eq!(Shear2::new(1.0) * Vector2::Y, Vector2::ONE);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[must_use]
pub struct Shear2(f32);
impl Shear2 {
    /// Unrestricted coefficient, IEEE propagation.
    pub const fn new(xy: f32) -> Self {
        Self(xy)
    }
    /// Reverses the shear.
    pub const fn inverse(self) -> Self {
        Self(-self.0)
    }
    /// Embeds without translation.
    pub const fn to_affine(self) -> Affine2 {
        Affine2::new(Matrix2::from_array([[1., self.0], [0., 1.]]), Vector2::ZERO)
    }
}
#[expect(
    clippy::suspicious_arithmetic_impl,
    reason = "Composing shears along the same axis adds their factors"
)]
impl Mul for Shear2 {
    type Output = Self;
    /// Composes planar shears along the same axis by adding their factors.
    fn mul(self, b: Self) -> Self {
        Self(self.0 + b.0)
    }
}
/// A shear that shifts X and Y while preserving Z.
///
/// Both `x' = x + xy*y + xz*z` and `y' = y + yz*z` use the original
/// coordinates. Products apply the right shear first. The default is identity.
///
/// # Examples
///
/// ```
/// use vonk_math::{Shear3, Vector3};
///
/// let shear = Shear3::new(0.0, 2.0, 3.0);
/// assert_eq!(shear * Vector3::Z, Vector3::new(2.0, 3.0, 1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[must_use]
pub struct Shear3(f32, f32, f32);
impl Shear3 {
    /// Arbitrary coefficients. Out-of-range results follow IEEE arithmetic.
    pub const fn new(xy: f32, xz: f32, yz: f32) -> Self {
        Self(xy, xz, yz)
    }
    /// Reverses the shear including the induced XZ term.
    pub fn inverse(self) -> Self {
        Self(
            -self.0,
            (self.0 as f64 * self.2 as f64 - self.1 as f64) as f32,
            -self.2,
        )
    }
    /// Embeds without translation.
    pub const fn to_affine(self) -> Affine3 {
        Affine3::new(
            Matrix3::from_array([[1., self.0, self.1], [0., 1., self.2], [0., 0., 1.]]),
            Vector3::ZERO,
        )
    }
}
impl Mul for Shear3 {
    type Output = Self;
    /// Composes upper triangular spatial shears with the right operand acting first.
    fn mul(self, b: Self) -> Self {
        let m = self.to_affine().linear * b.to_affine().linear;
        Self(m.rows[0].y, m.rows[0].z, m.rows[1].z)
    }
}

/// A reduced rational with an `i64` numerator and a positive `i64` denominator.
///
/// Arithmetic reduces `i128` intermediates before checking whether the
/// result fits. Zero always has the representation `0/1`.
///
/// # Examples
///
/// ```
/// use vonk_math::Fraction;
///
/// let ratio = Fraction::try_new(4, -6).ok_or("invalid fraction")?;
/// assert_eq!(ratio.terms(), [-2, 3]);
/// assert!(Fraction::try_new(1, 0).is_none());
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub struct Fraction(i64, i64);
impl Fraction {
    // Products and sums of two signed 64-bit terms with positive denominators
    // fit i128. Only the reduced result must fit the storage type.
    /// Normalizes a rational to lowest terms, returning `None` if it cannot be represented.
    fn reduce(n: i128, d: i128) -> Option<Self> {
        if d == 0 {
            return None;
        }
        let (mut a, mut b) = (n.abs(), d.abs());
        while b != 0 {
            (a, b) = (b, a % b)
        }
        let g = if d < 0 { -a } else { a };
        Some(Self((n / g).try_into().ok()?, (d / g).try_into().ok()?))
    }
    /// Rejects zero denominator or unrepresentable reduced terms.
    pub fn try_new(n: i64, d: i64) -> Option<Self> {
        Self::reduce(n.into(), d.into())
    }
    /// Canonical numerator and denominator.
    pub const fn terms(self) -> [i64; 2] {
        [self.0, self.1]
    }
    /// Exact sum if representable.
    pub fn checked_add(self, b: Self) -> Option<Self> {
        Self::reduce(
            self.0 as i128 * b.1 as i128 + b.0 as i128 * self.1 as i128,
            self.1 as i128 * b.1 as i128,
        )
    }
    /// Exact difference if representable.
    pub fn checked_sub(self, b: Self) -> Option<Self> {
        Self::reduce(
            self.0 as i128 * b.1 as i128 - b.0 as i128 * self.1 as i128,
            self.1 as i128 * b.1 as i128,
        )
    }
    /// Exact product if representable.
    pub fn checked_mul(self, b: Self) -> Option<Self> {
        Self::reduce(self.0 as i128 * b.0 as i128, self.1 as i128 * b.1 as i128)
    }
    /// Rejects division by zero or unrepresentable quotient.
    pub fn checked_div(self, b: Self) -> Option<Self> {
        Self::reduce(self.0 as i128 * b.1 as i128, self.1 as i128 * b.0 as i128)
    }
}
