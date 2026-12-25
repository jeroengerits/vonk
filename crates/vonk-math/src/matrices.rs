//! Row-major square matrices acting on column vectors.
//!
//! Products reuse vector dot products. Determinants and inverses keep their
//! intermediates in `f64` until the final result is ready.
//!
//! Use `IDENTITY` for a neutral transform. The default matrix is zero. In a
//! product `a * b * v`, the column vector `v` encounters `b` first.

use crate::{ApproxEq, Vector2, VectorN};
type Row3 = VectorN<f32, 3>;
use std::array::from_fn;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub use matrix2::Matrix2;
pub use matrix3::Matrix3;

/// Implements arithmetic for each matrix and its matching column vector.
macro_rules! impl_matrix_ops {
    ($matrix:ident, $vector:ident) => {
        impl Add for $matrix {
            type Output = Self;

            /// Adds corresponding entries in row storage order.
            fn add(self, rhs: Self) -> Self {
                Self {
                    rows: from_fn(|i| self.rows[i] + rhs.rows[i]),
                }
            }
        }

        impl Sub for $matrix {
            type Output = Self;

            /// Subtracts corresponding entries without composing either linear map.
            fn sub(self, rhs: Self) -> Self {
                Self {
                    rows: from_fn(|i| self.rows[i] - rhs.rows[i]),
                }
            }
        }

        impl Neg for $matrix {
            type Output = Self;

            /// Negates every entry, reversing the output of the linear map.
            fn neg(self) -> Self {
                Self {
                    rows: self.rows.map(Neg::neg),
                }
            }
        }

        impl Mul<f32> for $matrix {
            type Output = Self;

            /// Scales every row by the scalar on the right.
            fn mul(self, rhs: f32) -> Self {
                Self {
                    rows: self.rows.map(|row| row * rhs),
                }
            }
        }

        impl Mul<$matrix> for f32 {
            type Output = $matrix;

            /// Scales every row of the right-hand matrix by the scalar on the left.
            fn mul(self, rhs: $matrix) -> $matrix {
                rhs * self
            }
        }

        impl Div<f32> for $matrix {
            type Output = Self;

            /// Divides each coefficient by the same floating-point scalar.
            fn div(self, rhs: f32) -> Self {
                Self {
                    rows: self.rows.map(|row| row / rhs),
                }
            }
        }

        impl Mul<$vector> for $matrix {
            type Output = $vector;

            /// Applies the matrix to a column vector using a dot product per row.
            fn mul(self, rhs: $vector) -> $vector {
                $vector::from_array(self.rows.map(|row| row.dot(rhs)))
            }
        }

        impl Mul for $matrix {
            type Output = Self;

            /// Composes the two linear maps with the right operand acting first.
            fn mul(self, rhs: Self) -> Self {
                let columns = rhs.transpose().rows;
                Self {
                    rows: self
                        .rows
                        .map(|row| $vector::from_array(columns.map(|col| row.dot(col)))),
                }
            }
        }

        impl AddAssign for $matrix {
            /// Adds matching coefficients into the left operand in place.
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl SubAssign for $matrix {
            /// Subtracts matching coefficients from the left operand in place.
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl MulAssign for $matrix {
            /// Replaces the left map with its composition after the right map.
            fn mul_assign(&mut self, rhs: Self) {
                *self = *self * rhs;
            }
        }

        impl MulAssign<f32> for $matrix {
            /// Scales the stored coefficients in place without changing their order.
            fn mul_assign(&mut self, rhs: f32) {
                *self = *self * rhs;
            }
        }

        impl DivAssign<f32> for $matrix {
            /// Divides the stored coefficients in place by the supplied scalar.
            fn div_assign(&mut self, rhs: f32) {
                *self = *self / rhs;
            }
        }
    };
}

/// Implements row-major conversions and element comparisons.
macro_rules! impl_matrix_components {
    ($matrix:ident, $vector:ident, $array:ident, $size:literal, $($index:literal),+) => {
        impl $matrix {
            /// The zero matrix.
            pub const ZERO: Self = Self::splat(0.0);
            /// The multiplicative identity.
            pub const IDENTITY: Self = Self::from_diagonal($vector::from_array([1.;$size]));

            /// Sets every entry to `value`.
            pub const fn splat(value: f32) -> Self {
                Self { rows: [$vector::from_array([value;$size]); $size] }
            }

            /// Reads entries in row-major order, indexed by `[row][column]`.
            pub const fn from_array(values: [[f32; $size]; $size]) -> Self {
                Self { rows: [$($vector::from_array(values[$index])),+] }
            }

            /// Writes entries in row-major order, indexed by `[row][column]`.
            pub const fn to_array(self) -> [[f32; $size]; $size] {
                [$(self.rows[$index].$array()),+]
            }

            /// Uses the supplied vectors as successive columns.
            pub fn from_cols(columns: [$vector; $size]) -> Self {
                Self { rows: columns }.transpose()
            }

            /// Places the vector on the main diagonal and zeros all other entries.
            pub const fn from_diagonal(diagonal: $vector) -> Self {
                let entries = diagonal.$array();
                let mut values = [[0.0; $size]; $size];
                $(values[$index][$index] = entries[$index];)+
                Self::from_array(values)
            }

            /// Exchanges rows and columns.
            pub fn transpose(self) -> Self {
                let values = self.to_array();
                Self::from_array(from_fn(|i| from_fn(|j| values[j][i])))
            }

            /// Returns whether every entry is finite.
            pub const fn is_finite(self) -> bool {
                let rows = self.to_array();
                let mut i = 0;
                while i < $size {
                    if !($(rows[i][$index].is_finite())&&+) {
                        return false;
                    }
                    i += 1;
                }
                true
            }

            /// Returns whether any entry is NaN.
            pub const fn is_nan(self) -> bool {
                let rows = self.to_array();
                let mut i = 0;
                while i < $size {
                    if $(rows[i][$index].is_nan())||+ {
                        return true;
                    }
                    i += 1;
                }
                false
            }

            /// Compares entries with an inclusive absolute tolerance.
            /// Equal infinities match. NaNs and invalid (negative or non-finite)
            /// tolerances never match.
            pub fn abs_diff_eq(self, other: Self, tolerance: f32) -> bool {
                $(self.rows[$index].abs_diff_eq(other.rows[$index], tolerance))&&+
            }
        }

        impl From<[[f32; $size]; $size]> for $matrix {
            /// Treats each inner array as a matrix row.
            fn from(values: [[f32; $size]; $size]) -> Self {
                Self::from_array(values)
            }
        }

        impl From<$matrix> for [[f32; $size]; $size] {
            /// Returns the rows as arrays without transposing the matrix.
            fn from(matrix: $matrix) -> Self {
                matrix.to_array()
            }
        }
    };
}

/// Keep the sum of absolute product terms alongside the signed determinant.
/// This measures cancellation even when it happens inside a minor.
#[derive(Clone, Copy)]
struct Expansion {
    value: f64,
    magnitude: f64,
}

impl Expansion {
    /// Combines cofactor expansions while tracking absolute magnitudes for the singularity test.
    fn along_row<const N: usize>(row: [f64; N], cofactors: [Self; N]) -> Self {
        let mut value = 0.0;
        let mut magnitude = 0.0;
        for (entry, cofactor) in row.into_iter().zip(cofactors) {
            value += entry * cofactor.value;
            magnitude += entry.abs() * cofactor.magnitude;
        }
        Self { value, magnitude }
    }

    /// Tests whether cancellation leaves a determinant within its rounding-error bound.
    fn is_negligible(self) -> bool {
        // Eight epsilons conservatively bound rounding along each product's
        // path to the sum. The first f32 × f32 product is exact in f64.
        self.value.abs() <= 8.0 * f64::EPSILON * self.magnitude
    }
}

/// Initializes the determinant expansion and magnitude from one scalar entry.
fn det1([[a]]: [[f64; 1]; 1]) -> Expansion {
    Expansion {
        value: a,
        magnitude: a.abs(),
    }
}

/// Evaluates a two-dimensional minor and tracks its cancellation scale.
fn det2([[a, b], [c, d]]: [[f64; 2]; 2]) -> Expansion {
    let (ad, bc) = (a * d, b * c);
    Expansion {
        value: ad - bc,
        magnitude: ad.abs() + bc.abs(),
    }
}

/// Expands along the first row and reuses its cofactors for the inverse.
macro_rules! impl_matrix_math {
    ($matrix:ident, $size:literal, $minor_det:ident) => {
        impl $matrix {
            /// Returns the signed cofactor expansions for one row of the widened matrix.
            fn cofactor_row(values: &[[f64; $size]; $size], row: usize) -> [Expansion; $size] {
                from_fn(|col| {
                    // Skip the selected row and column when forming the minor.
                    let minor = from_fn(|i| {
                        let source = &values[if i < row { i } else { i + 1 }];
                        from_fn(|j| source[if j < col { j } else { j + 1 }])
                    });
                    let mut cofactor = $minor_det(minor);
                    if (row + col) % 2 == 1 {
                        cofactor.value = -cofactor.value;
                    }
                    cofactor
                })
            }

            /// Returns the determinant expansion together with reusable first-row cofactors.
            fn determinant_wide(values: &[[f64; $size]; $size]) -> (Expansion, [Expansion; $size]) {
                let first = Self::cofactor_row(values, 0);
                (Expansion::along_row(values[0], first), first)
            }

            /// Sums the diagonal in `f64` and returns the trace as `f32`.
            pub fn trace(self) -> f32 {
                let a = self.to_array();
                (0..$size).map(|i| a[i][i] as f64).sum::<f64>() as f32
            }
            /// Returns the transpose of the cofactor matrix.
            ///
            /// The adjugate exists even for singular matrices. For an
            /// invertible matrix `A`, it equals `det(A) * A⁻¹`.
            pub fn adjugate(self) -> Self {
                let a = self.to_array().map(|r| r.map(f64::from));
                Self::from_array(from_fn(|i| {
                    Self::cofactor_row(&a, i).map(|x| x.value as f32)
                }))
                .transpose()
            }
            /// Returns the signed determinant, rounded to `f32`.
            ///
            /// A nonzero determinant can round to zero or overflow to infinity.
            /// Call [`Self::try_inverse`] directly to test for a usable inverse.
            pub fn determinant(self) -> f32 {
                let values = self.to_array().map(|row| row.map(f64::from));
                Self::determinant_wide(&values).0.value as f32
            }

            /// Returns the inverse when it can be resolved and represented in `f32`.
            ///
            /// Call this directly instead of testing [`Self::determinant`] first.
            /// A determinant that rounds to zero or infinity in `f32` can still
            /// yield a finite inverse because the calculation uses `f64`.
            ///
            /// Returns `None` for nonfinite inputs or results, or when the
            /// determinant is indistinguishable from zero relative to the sum
            /// of the absolute terms in its expansion. Ill-conditioned matrices
            /// can still produce inaccurate results.
            pub fn try_inverse(self) -> Option<Self> {
                if !self.is_finite() {
                    return None;
                }
                let values = self.to_array().map(|row| row.map(f64::from));
                let (det, first) = Self::determinant_wide(&values);
                if det.is_negligible() {
                    return None;
                }

                // Divide before narrowing: a cofactor can overflow f32 even
                // when the corresponding inverse entry is representable.
                let cofactors = from_fn(|i| {
                    let row = if i == 0 {
                        first
                    } else {
                        Self::cofactor_row(&values, i)
                    };
                    row.map(|entry| (entry.value / det.value) as f32)
                });
                let inverse = Self::from_array(cofactors).transpose();
                inverse.is_finite().then_some(inverse)
            }

            /// Returns the inverse, or a matrix of NaNs if [`Self::try_inverse`] fails.
            pub fn inverse(self) -> Self {
                self.try_inverse().unwrap_or(Self::splat(f32::NAN))
            }
        }
    };
}

impl_matrix_ops!(Matrix2, Vector2);
impl_matrix_ops!(Matrix3, Row3);

impl_matrix_components!(Matrix2, Vector2, to_array, 2, 0, 1);
impl_matrix_components!(Matrix3, Row3, copied_array, 3, 0, 1, 2);

impl_matrix_math!(Matrix2, 2, det1);
impl_matrix_math!(Matrix3, 3, det2);
mod matrix2 {
    //! Linear maps in the plane, with positive rotation from +X toward +Y.

    use crate::Vector2;

    /// A row-major 2×2 `f32` matrix. Defaults to [`Matrix2::ZERO`].
    ///
    /// Multiply a column vector to apply a linear transform in two dimensions.
    /// Pair the matrix with a translation using [`crate::Affine2::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::{Matrix2, Vector2};
    ///
    /// let shear = Matrix2::new(Vector2::new(1.0, 2.0), Vector2::Y);
    /// assert_eq!(shear * Vector2::Y, Vector2::new(2.0, 1.0));
    /// assert_eq!(shear.determinant(), 1.0);
    /// ```
    ///
    /// The determinant can overflow even when the inverse fits:
    ///
    /// ```
    /// use vonk_math::{Matrix2, Vector2};
    ///
    /// let large = Matrix2::from_diagonal(Vector2::splat(1e20));
    /// assert!(large.determinant().is_infinite());
    /// assert!(large.try_inverse().is_some());
    /// ```
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[must_use]
    pub struct Matrix2 {
        /// Rows in order from top to bottom.
        pub rows: [Vector2; 2],
    }

    impl Matrix2 {
        /// Creates a counterclockwise rotation from a typed angle.
        pub fn from_angle(angle: crate::Radians) -> Self {
            Self::from_rotation(angle.to_radians())
        }

        /// Creates a matrix from two rows.
        pub const fn new(x: Vector2, y: Vector2) -> Self {
            Self { rows: [x, y] }
        }

        /// Rotates counterclockwise by `radians` in the xy-plane.
        /// Use [`Self::from_angle`] to pass a typed angle.
        pub fn from_rotation(radians: f32) -> Self {
            let (sin, cos) = radians.sin_cos();
            Self::new(Vector2::new(cos, -sin), Vector2::new(sin, cos))
        }
    }
}

mod matrix3 {
    //! Homogeneous transforms in the plane.

    use crate::{Vector2, VectorN};

    /// A row-major 3×3 `f32` matrix. Defaults to [`Matrix3::ZERO`].
    ///
    /// The third coordinate is the homogeneous weight.
    /// [`crate::Affine2::to_matrix3`] puts a 2D translation in the last column.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::{Matrix3, Point2, Vector2};
    ///
    /// let shift = Matrix3::from_translation(Vector2::new(3.0, 4.0));
    /// assert_eq!(shift.transform_point(Point2::new(1., 0.)), Point2::new(4., 4.));
    /// assert_eq!(shift.transform_vector(Vector2::X), Vector2::X);
    /// ```
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[must_use]
    pub struct Matrix3 {
        /// Rows in order from top to bottom.
        pub rows: [VectorN<f32, 3>; 3],
    }

    impl Default for Matrix3 {
        fn default() -> Self {
            Self::ZERO
        }
    }
    impl Matrix3 {
        /// Creates a matrix from three rows.
        pub const fn new(x: VectorN<f32, 3>, y: VectorN<f32, 3>, w: VectorN<f32, 3>) -> Self {
            Self { rows: [x, y, w] }
        }

        /// Creates a planar rotation from a typed angle.
        pub fn from_angle(angle: crate::Radians) -> Self {
            Self::from_rotation(angle.to_radians())
        }
        /// Rotates the plane counterclockwise by `radians`.
        pub fn from_rotation(radians: f32) -> Self {
            let (sin, cos) = radians.sin_cos();
            Self::new(
                VectorN::from_array([cos, -sin, 0.]),
                VectorN::from_array([sin, cos, 0.]),
                VectorN::from_array([0., 0., 1.]),
            )
        }

        /// Creates a two-dimensional translation with the offset in the last column.
        pub const fn from_translation(offset: Vector2) -> Self {
            Self::new(
                Vector2::X.extend(offset.x),
                Vector2::Y.extend(offset.y),
                VectorN::from_array([0., 0., 1.]),
            )
        }

        /// Scales x and y while preserving the homogeneous coordinate.
        pub const fn from_scale(scale: Vector2) -> Self {
            Self::from_diagonal(scale.extend(1.0))
        }

        /// Applies a 2D affine transform to a point with homogeneous coordinate one.
        ///
        /// Discards the last coordinate. For a projective transform, multiply
        /// a [`crate::Homogeneous2`] and use [`crate::Homogeneous2::try_point`]
        /// to perform the perspective divide.
        pub fn transform_point2(self, point: Vector2) -> Vector2 {
            let [x, y, _] = (self * point.extend(1.)).to_array();
            Vector2::new(x, y)
        }

        /// Applies the linear part of a 2D affine transform, ignoring translation.
        pub fn transform_vector2(self, vector: Vector2) -> Vector2 {
            let [x, y, _] = (self * vector.extend(0.)).to_array();
            Vector2::new(x, y)
        }
    }
}
