//! Fixed-size arrays with dimension-checked products and compact affine storage.
//!
//! Choose `VectorN<T, N>` and `Matrix<T, R, C>` when the dimensions are part of
//! a generic algorithm. For scene transforms, the square `f32` types also
//! provide geometric constructors and inversion.

use crate::*;
use std::{
    array::from_fn,
    ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub},
};

/// Defines how vectors and matrices accumulate a dot product.
///
/// `f32` products and sums use `f64`; other primitives use native arithmetic
/// (integer users must ensure all products and partial sums fit).
pub trait ProductSum: Copy {
    /// Returns the sum of corresponding products, or zero for empty inputs.
    ///
    /// # Panics
    ///
    /// With overflow checks enabled, primitive integer implementations panic
    /// if a product or partial sum exceeds the element type's range.
    #[must_use]
    fn sum_products<const N: usize>(a: [Self; N], b: [Self; N]) -> Self;
}
impl ProductSum for f32 {
    /// Accumulates products in double precision before narrowing the final sum.
    fn sum_products<const N: usize>(a: [Self; N], b: [Self; N]) -> Self {
        a.into_iter()
            .zip(b)
            .map(|(x, y)| x as f64 * y as f64)
            .sum::<f64>() as f32
    }
}
macro_rules! native{
 ($($t:ty),+)=>{$(
 impl ProductSum for $t{
 /// Uses native arithmetic for products and partial sums; integer operands must stay in range.
 fn sum_products<const N:usize>(a:[Self;N],b:[Self;N])->Self{
 a.into_iter().zip(b).map(|(x,y)|x*y).sum()
 }
 }
 )+};
}
native!(
    f64, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// A vector of `N` elements indexed from zero.
///
/// Indexing panics for indices greater than or equal to `N`.
///
/// # Examples
///
/// ```
/// use vonk_math::VectorN;
///
/// let v = VectorN::from_array([1, 2, 3]);
/// assert_eq!(v.dot(v), 14);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct VectorN<T, const N: usize>([T; N]);
impl<T: ProductSum, const N: usize> VectorN<T, N> {
    /// Returns the dot product, or zero when `N` is zero.
    ///
    /// # Panics
    ///
    /// See [`ProductSum::sum_products`] for integer overflow conditions.
    #[must_use]
    pub fn dot(self, b: Self) -> T {
        T::sum_products(self.0, b.0)
    }
}
/// A row-major `R` by `C` matrix that acts on column vectors.
///
/// Index as `matrix[row][column]`. Either index panics outside its array
/// bounds. Products with an empty inner dimension yield zero. Arithmetic
/// follows the element type, with [`ProductSum`] controlling dot products.
///
/// # Examples
///
/// ```
/// use vonk_math::{Matrix, VectorN};
///
/// let a = Matrix::from_array([[1, 2]]);
/// assert_eq!((a * VectorN::from_array([2, 3])).to_array(), [8]);
/// assert_eq!((a * a.transpose()).to_array(), [[5]]);
/// ```
///
/// The vector length or right matrix's row count must equal `C`:
///
/// ```compile_fail
/// use vonk_math::{Matrix, VectorN};
/// let _ = Matrix::from_array([[1, 2]]) * VectorN::from_array([1]);
/// ```
///
/// ```compile_fail
/// use vonk_math::Matrix;
/// let a = Matrix::from_array([[1, 2]]);
/// let _ = a * a;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct Matrix<T, const R: usize, const C: usize>([[T; C]; R]);

macro_rules! storage{
 ($name:ident,$item:ty,$n:ident,$($dim:ident),+)=>{
 impl<T,$(const $dim:usize),+> $name<T,$($dim),+>{
 /// Stores an array without conversion.
 pub const fn from_array(a:[$item;$n])->Self{Self(a)}
 /// Extracts the backing array.
 #[must_use]
 pub fn to_array(self)->[$item;$n]{self.0}
 }
 impl<T,$(const $dim:usize),+> From<[$item;$n]> for $name<T,$($dim),+>{
 /// Wraps the fixed array without reordering entries.
 fn from(a:[$item;$n])->Self{Self(a)}
 }
 impl<T,$(const $dim:usize),+> From<$name<T,$($dim),+>> for [$item;$n]{
 /// Returns the underlying fixed array in its original order.
 fn from(a:$name<T,$($dim),+>)->Self{a.0}
 }
 impl<T,$(const $dim:usize),+> Index<usize> for $name<T,$($dim),+>{
 type Output=$item;
 /// Borrows the indexed component or row; an out-of-bounds index panics.
 fn index(&self,i:usize)->&Self::Output{&self.0[i]}
 }
 impl<T,$(const $dim:usize),+> IndexMut<usize> for $name<T,$($dim),+>{
 /// Mutably borrows one component or row; an out-of-bounds index panics.
 fn index_mut(&mut self,i:usize)->&mut Self::Output{&mut self.0[i]}
 }
 impl<T:Copy+Add<Output=T>,$(const $dim:usize),+> Add for $name<T,$($dim),+>{
            type Output=Self;
            /// Adds matching entries without changing the array shape.
            fn add(self,b:Self)->Self{self.zip(b,T::add)}
 }
 impl<T:Copy+Sub<Output=T>,$(const $dim:usize),+> Sub for $name<T,$($dim),+>{
            type Output=Self;
            /// Subtracts each right-hand entry from the corresponding left-hand entry.
            fn sub(self,b:Self)->Self{self.zip(b,T::sub)}
 }
 impl<T:Neg<Output=T>,$(const $dim:usize),+> Neg for $name<T,$($dim),+>{
            type Output=Self;
            /// Negates every entry using the underlying scalar's signed arithmetic.
            fn neg(self)->Self{self.map(T::neg)}
 }
 impl<T:Copy+Mul<Output=T>,$(const $dim:usize),+> Mul<T> for $name<T,$($dim),+>{
            type Output=Self;
            /// Scales all entries by one common factor.
            fn mul(self,b:T)->Self{self.map(|x|x*b)}
 }
 impl<T:Copy+Div<Output=T>,$(const $dim:usize),+> Div<T> for $name<T,$($dim),+>{
            type Output=Self;
            /// Divides each entry according to the scalar type's division rules.
            fn div(self,b:T)->Self{self.map(|x|x/b)}
 }
 };
}
storage!(VectorN, T, N, N);
storage!(Matrix, [T; C], R, R, C);
impl<T, const N: usize> VectorN<T, N> {
    /// Transforms vector components without changing their order or dimension.
    fn map(self, f: impl Fn(T) -> T) -> Self {
        Self(self.0.map(f))
    }
    /// Combines corresponding vector components, preserving their positions.
    fn zip(self, b: Self, f: impl Fn(T, T) -> T) -> Self
    where
        T: Copy,
    {
        Self(from_fn(|i| f(self[i], b[i])))
    }
}
impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Transforms each matrix entry without changing its row or column.
    fn map(self, f: impl Fn(T) -> T) -> Self {
        Self(self.0.map(|row| row.map(&f)))
    }
    /// Combines entries with matching row and column indices.
    fn zip(self, b: Self, f: impl Fn(T, T) -> T) -> Self
    where
        T: Copy,
    {
        Self(from_fn(|i| from_fn(|j| f(self[i][j], b[i][j]))))
    }
    /// Swaps the row and column dimensions.
    pub fn transpose(self) -> Matrix<T, C, R>
    where
        T: Copy,
    {
        Matrix(from_fn(|i| from_fn(|j| self[j][i])))
    }
}
impl<T: ProductSum, const R: usize, const C: usize> Mul<VectorN<T, C>> for Matrix<T, R, C> {
    type Output = VectorN<T, R>;
    /// Applies each matrix row to the input column vector.
    fn mul(self, b: VectorN<T, C>) -> Self::Output {
        VectorN(self.0.map(|r| T::sum_products(r, b.0)))
    }
}
impl<T: ProductSum, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>>
    for Matrix<T, R, K>
{
    type Output = Matrix<T, R, C>;
    /// Contracts matching inner dimensions using the scalar type's product-sum rule.
    fn mul(self, b: Matrix<T, K, C>) -> Self::Output {
        let cols = b.transpose();
        Matrix(self.0.map(|r| cols.0.map(|c| T::sum_products(r, c))))
    }
}
impl<const N: usize> ApproxEq for VectorN<f32, N> {
    /// Requires every vector component to meet the supplied absolute or relative tolerance.
    fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
        a.is_finite()
            && r.is_finite()
            && a >= 0.
            && r >= 0.
            && (0..N).all(|i| self[i].relative_eq(b[i], a, r))
    }
    /// Requires every vector component to lie within the requested ULP distance.
    fn ulps_eq(self, b: Self, n: u32) -> bool {
        (0..N).all(|i| self[i].ulps_eq(b[i], n))
    }
}
impl<const R: usize, const C: usize> ApproxEq for Matrix<f32, R, C> {
    /// Checks both tolerances across every row and column of the rectangular matrix.
    fn relative_eq(self, b: Self, a: f32, r: f32) -> bool {
        a.is_finite()
            && r.is_finite()
            && a >= 0.
            && r >= 0.
            && (0..R).all(|i| VectorN(self[i]).relative_eq(VectorN(b[i]), a, r))
    }
    /// Requires each corresponding matrix coefficient to pass the ULP comparison.
    fn ulps_eq(self, b: Self, n: u32) -> bool {
        (0..R).all(|i| VectorN(self[i]).ulps_eq(VectorN(b[i]), n))
    }
}
macro_rules! specialized {
    ($s:ident,$g:ty) => {
        impl From<$s> for $g {
            /// Preserves axis order when moving from specialized to generic storage.
            fn from(x: $s) -> Self {
                Self::from_array(x.to_array())
            }
        }
        impl From<$g> for $s {
            /// Restores specialized storage without changing any component value.
            fn from(x: $g) -> Self {
                Self::from_array(x.to_array())
            }
        }
    };
}
specialized!(Vector2,VectorN<f32,2>);
specialized!(Vector3,VectorN<f32,3>);
specialized!(Vector4,VectorN<f32,4>);
specialized!(Matrix2,Matrix<f32,2,2>);
specialized!(Matrix3,Matrix<f32,3,3>);
specialized!(Matrix4,Matrix<f32,4,4>);

/// A 2D affine map with the final row `[0, 0, 1]` implicit.
///
/// # Examples
///
/// ```
/// use vonk_math::{Matrix2x3, Matrix3, NonAffine, Vector2};
///
/// let translation = Matrix3::from_translation(Vector2::X);
/// let compact = Matrix2x3::try_from(translation)?;
/// assert_eq!(compact.to_matrix3(), translation);
/// # Ok::<(), NonAffine>(())
/// ```
pub type Matrix2x3 = Matrix<f32, 2, 3>;
/// A 3D affine map with the final row `[0, 0, 0, 1]` implicit.
pub type Matrix3x4 = Matrix<f32, 3, 4>;
/// Last homogeneous row differs from the affine convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NonAffine;
impl std::fmt::Display for NonAffine {
    /// Identifies the homogeneous last-row constraint required by affine conversion.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("expected an affine homogeneous last row")
    }
}
impl std::error::Error for NonAffine {}
macro_rules! compact {
    ($c:ident,$a:ident,$m:ident,$v:ident,$h:ident,$to:ident,$n:literal) => {
        impl From<$a> for $c {
            /// Packs the linear map and translation into the compact affine representation.
            fn from(a: $a) -> Self {
                Self::from_array(from_fn(|i| {
                    a.linear.rows[i]
                        .extend(a.translation.to_array()[i])
                        .to_array()
                }))
            }
        }
        impl From<$c> for $a {
            /// Restores the linear part and translation from compact affine coefficients.
            fn from(c: $c) -> Self {
                Self::new(
                    $m::from_array(c.0.map(|r| from_fn(|i| r[i]))),
                    $v::from_array(c.0.map(|r| r[$n])),
                )
            }
        }
        impl $c {
            /// Restores the homogeneous last row.
            pub fn $to(self) -> $h {
                $a::from(self).$to()
            }
        }
        impl TryFrom<$h> for $c {
            type Error = NonAffine;
            /// Removes the homogeneous row, keeping translation in the last column.
            ///
            /// # Errors
            ///
            /// Returns [`NonAffine`] unless the last row exactly matches the
            /// last row of the identity matrix.
            fn try_from(h: $h) -> Result<Self, NonAffine> {
                if h.rows[$n] != $h::IDENTITY.rows[$n] {
                    return Err(NonAffine);
                }
                Ok(Self::from_array(from_fn(|i| h.rows[i].to_array())))
            }
        }
    };
}
compact!(Matrix2x3, Affine2, Matrix2, Vector2, Matrix3, to_matrix3, 2);
compact!(Matrix3x4, Affine3, Matrix3, Vector3, Matrix4, to_matrix4, 3);

/// A symmetric 3×3 matrix stored as six independent entries.
///
/// Multiplying two symmetric matrices can break symmetry, so the product
/// is a full [`Matrix3`].
///
/// # Examples
///
/// ```
/// use vonk_math::SymmetricMatrix3;
///
/// let s = SymmetricMatrix3::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0);
/// assert_eq!(s.to_matrix3().to_array()[2], [3.0, 5.0, 6.0]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use]
pub struct SymmetricMatrix3([f32; 6]);
impl SymmetricMatrix3 {
    /// Entries in upper triangle row order.
    pub const fn new(xx: f32, xy: f32, xz: f32, yy: f32, yz: f32, zz: f32) -> Self {
        Self([xx, xy, xz, yy, yz, zz])
    }
    /// Requires exact symmetry; NaNs fail the check.
    pub fn try_from_matrix3(m: Matrix3) -> Option<Self> {
        let [[a, b, c], [_, d, e], [_, _, f]] = m.to_array();
        (m == m.transpose()).then_some(Self::new(a, b, c, d, e, f))
    }
    /// Mirrors off-diagonal entries.
    pub const fn to_matrix3(self) -> Matrix3 {
        let [a, b, c, d, e, f] = self.0;
        Matrix3::from_array([[a, b, c], [b, d, e], [c, e, f]])
    }
}
impl Mul for SymmetricMatrix3 {
    type Output = Matrix3;
    /// Returns a dense product because multiplying symmetric matrices need not preserve symmetry.
    fn mul(self, b: Self) -> Matrix3 {
        self.to_matrix3() * b.to_matrix3()
    }
}
impl Mul<Vector3> for SymmetricMatrix3 {
    type Output = Vector3;
    /// Applies the full symmetric linear map to a spatial column vector.
    fn mul(self, b: Vector3) -> Vector3 {
        self.to_matrix3() * b
    }
}
crate::comparison::compare!(SymmetricMatrix3, |s: SymmetricMatrix3| s.0);
