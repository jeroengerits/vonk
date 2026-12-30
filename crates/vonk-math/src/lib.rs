//! Coordinates, interpolation and fixed-size linear algebra for 2D and 3D scenes.
//!
//! Import [`prelude`] for common scene types. Specialized math uses
//! [`Scalar`] (`f32`), with double-precision intermediates for sensitive
//! products. [`VectorN`] and [`Matrix`] support other element types.
//! Factorizations use `f64` and report [`DecompositionError`].
//!
//! # Choosing a direction
//!
//! Normalize a displacement before using it as a direction. A stationary
//! object has no direction, so the caller can keep its last heading.
//!
//! Use `Point2` for a location and `Vector2` for a displacement. To retain shear
//! when composing transforms with nonuniform scale, convert both operands with
//! `to_affine` before multiplying.
//!
//! ```
//! use vonk_math::{Point2, Vector2};
//!
//! let start = Point2::new(1., 2.);
//! let end = Point2::new(4., 2.);
//! let last_heading = Vector2::Y;
//! let heading = (end - start).try_normalize().unwrap_or(last_heading);
//! assert_eq!(heading, Vector2::X);
//! let stationary = Vector2::ZERO;
//! assert_eq!(stationary.try_normalize().unwrap_or(heading), Vector2::X);
//! ```
//!
//! # Choosing a representation
//!
//! - [`Point2`] and [`Point3`] distinguish positions from displacements.
//!   Use [`Normal2`] and [`Normal3`] for inverse-transpose transformation.
//! - [`Size2`] and [`Size3`] store dimensions. Use integer components for pixel grids.
//! - [`Radians`], [`Degrees`] and [`Turns`] retain complete revolutions.
//!   [`Rotation2`] and [`Rotation3`] describe orientations. Compare rotations
//!   with [`UnitQuaternion::rotation_eq`] when either quaternion sign is valid.
//! - [`ApproxEq`] compares components. Use absolute tolerance near zero and
//!   relative tolerance when the scale varies. `==` remains exact.
//! - [`Interval`] is closed; [`UnitInterval`] bounds interpolation parameters.
//!   [`lerp`] and vector interpolation permit extrapolation.
//! - [`LUDecomposition`] solves square systems, [`QRDecomposition`] fits
//!   tall systems, [`EigenDecomposition`] diagonalizes symmetric matrices,
//!   and [`SingularValueDecomposition`] factors rectangular real matrices.
//!
//! # Points and directions
//!
//! A pose rotates both a point and a displacement, but translates only the point:
//!
//! ```
//! use vonk_math::{prelude::*, Isometry2, Rotation2};
//!
//! let quarter = Rotation2::try_new(Radians::from_degrees(90.0)).ok_or("invalid angle")?;
//! let pose = Isometry2::new(Vector2::Y, quarter);
//! let p = Point2::new(1.0, 0.0);
//! assert!((pose * p).approx_eq(Point2::new(0.0, 2.0)));
//! assert!((pose * Vector2::X).approx_eq(Vector2::Y));
//! # Ok::<(), &'static str>(())
//! ```
//!
//! Use [`Affine2::then`] or [`Affine3::then`] to compose maps in application
//! order. Only points receive the translation:
//!
//! ```
//! use vonk_math::prelude::*;
//! let shift = Affine2::IDENTITY.then_translate(Vector2::X);
//! let stretch = Affine2::IDENTITY.then_scale(Vector2::new(3., 1.));
//! let map = shift.then(stretch);
//! assert_eq!(map, stretch * shift);
//! assert_eq!(map.transform_point(Point2::ORIGIN), Point2::new(3., 0.));
//! assert_eq!(map.transform_vector(Vector2::ZERO), Vector2::ZERO);
//! ```
//!
//! # Solving a linear system
//!
//! Solve `y = 1` and `2x + y = 5`. The solver handles the zero leading pivot:
//!
//! ```
//! use vonk_math::{DecompositionError, LUDecomposition, Matrix, VectorN};
//!
//! let a = Matrix::from_array([[0.0, 1.0], [2.0, 1.0]]);
//! let b = VectorN::from_array([1.0, 5.0]);
//! let x = LUDecomposition::try_new(a)?.solve(b)?;
//! assert_eq!(x.to_array(), [2.0, 1.0]);
//! # Ok::<(), DecompositionError>(())
//! ```
//!
//! # Geometry conventions
//!
//! - [`Vector2`], [`Vector3`] and [`Vector4`] store Cartesian components.
//!   [`Matrix2`], [`Matrix3`] and [`Matrix4`] store rows and act on column vectors.
//! - [`Radians`] stores signed angles. Use [`Quaternion`] for arithmetic and
//!   [`UnitQuaternion`] for right-handed rotations in three dimensions.
//! - [`Transform2`] and [`Transform3`] apply local scale, rotation, then translation.
//!   Convert to [`Affine2`] or [`Affine3`] to compose or invert maps while
//!   retaining shear. Translation affects points and leaves directions unchanged.
//!
//! Products act right to left: in `a * b * v`, `b` acts first. Matrices and
//! raw quaternions default to zero. Unit quaternions, transforms and affine
//! maps default to `IDENTITY`.
//!
//! # Working with vectors and transforms
//!
//! Move toward a target, stopping when the displacement is zero:
//!
//! ```
//! use vonk_math::{Point2, Vector2};
//!
//! let position = Point2::new(1.0, 2.0);
//! let target = Point2::new(4.0, 6.0);
//! let direction = (target - position).normalize_or_zero();
//! assert!(direction.abs_diff_eq(Vector2::new(0.6, 0.8), 1e-6));
//! assert_eq!(Vector2::ZERO.try_normalize(), None);
//! ```
//!
//! Reflect a velocity using a surface normal of any nonzero finite length:
//!
//! ```
//! use vonk_math::Vector3;
//!
//! let velocity = Vector3::new(2.0, -3.0, 1.0);
//! let normal = 2.0 * Vector3::Y;
//! assert_eq!(velocity.reflect(normal).to_array(), [2.0, 3.0, 1.0]);
//! ```
//!
//! Scale a point, translate it, then recover the original with the inverse:
//!
//! ```
//! use vonk_math::{Matrix4, Point3, Vector3};
//!
//! let scale = Matrix4::from_scale(Vector3::splat(2.0));
//! let translate = Matrix4::from_translation(Vector3::new(1.0, 2.0, 3.0));
//! let transform = translate * scale;
//! let start = Point3::new(1., 0., 0.);
//! let point = transform.transform_point(start);
//! assert_eq!(point, Point3::new(3.0, 2.0, 3.0));
//! let inverse = transform.try_inverse().ok_or("singular transform")?;
//! assert_eq!(inverse.transform_point(point), start);
//! # Ok::<(), &'static str>(())
//! ```
//!
//! Compose a child's local transform with its parent's rotation:
//!
//! ```
//! use vonk_math::{ApproxEq, Point3, Radians, Transform3, UnitQuaternion, Vector3};
//!
//! let turn = UnitQuaternion::from_rotation_z(Radians::from_degrees(90.0));
//! let parent = Transform3::new(Vector3::Y, turn, Vector3::ONE);
//! let child = Transform3::new(Vector3::X, UnitQuaternion::IDENTITY, Vector3::ONE);
//! let world = child.then(parent);
//! assert!(world.transform_point(Point3::ORIGIN).approx_eq(Point3::new(0., 2., 0.)));
//! ```

mod affines;
mod algebra;
mod angles;
mod comparison;
mod coordinates;
mod decompositions;
mod geometry;
mod matrices;
mod numbers;
mod points;
mod quaternions;
mod radians;
mod rotations;
mod scalar;
mod similarities;
mod sizes;
mod structured;
mod transforms;
mod unit;
mod vectors;

pub use affines::{Affine2, Affine3};
pub use algebra::{Matrix, Matrix2x3, Matrix3x4, NonAffine, ProductSum, SymmetricMatrix3, VectorN};
pub use angles::{Degrees, Turns};
pub use comparison::ApproxEq;
pub use coordinates::{Barycentric, Cylindrical, Homogeneous2, Homogeneous3, Polar, Spherical};
pub use decompositions::{
    DecompositionError, EigenDecomposition, LUDecomposition, QRDecomposition,
    SingularValueDecomposition,
};
pub use geometry::{Isometry2, Isometry3, Normal2, Normal3, OrthonormalBasis3, Projection3};
pub use matrices::{Matrix2, Matrix3, Matrix4};
pub use numbers::{Complex, Interval, UnitInterval};
pub use points::{Point2, Point3};
pub use quaternions::{Quaternion, UnitQuaternion};
pub use radians::Radians;
pub use rotations::{AxisAngle, EulerAngles, EulerOrder, Rotation2, Rotation3};
pub use scalar::{
    PI, Scalar, TAU, clamp, inverse_lerp, is_near_zero, lerp, remap, rsqrt, saturate, sign,
    smootherstep, smoothstep, wrap,
};
pub use similarities::{
    DualQuaternion, OrthonormalBasis2, Scale2, Scale3, Similarity2, Similarity3,
};
pub use sizes::{Size2, Size3};
pub use structured::{
    DiagonalMatrix, Fraction, Matrix3x2, Matrix4x3, Shear2, Shear3, Translation2, Translation3,
};
pub use transforms::{Transform2, Transform3};
pub use unit::{Unit, UnitVector2, UnitVector3, UnitVector4};
pub use vectors::{Vector2, Vector3, Vector4};

/// Common single-precision geometry types and comparison methods.
///
/// Import `vonk_math::prelude::*` to bring [`ApproxEq`] into scope
/// alongside the types it compares. Import shapes from `vonk_geometry` and
/// common query traits such as `RayCast` from `vonk_geometry::prelude`.
///
/// # Examples
///
/// ```
/// use vonk_math::prelude::*;
///
/// let angle = Radians::from_degrees(90.0);
/// assert!(Vector2::X.rotate_angle(angle).approx_eq(Vector2::Y));
/// assert!((Matrix2::from_angle(angle) * Vector2::X).approx_eq(Vector2::Y));
/// ```
pub mod prelude {
    pub use crate::{
        Affine2, Affine3, ApproxEq, Degrees, Matrix2, Matrix3, Matrix4, Normal2, Normal3, Point2,
        Point3, Radians, Scalar, Size2, Size3, Transform2, Transform3, UnitQuaternion, Vector2,
        Vector3, Vector4,
    };
}
