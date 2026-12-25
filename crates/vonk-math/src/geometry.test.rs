//! Geometric invariants under changes of frame and affine maps.
//!
//! Perpendicularity gives a check on normals independent of how the
//! inverse transpose is computed.

use vonk_math::*;
const TOLERANCE: f32 = 1e-6;
macro_rules! geometry {
    ($iso:ident,$v:ident,$n:ident,$p:ident,$a:ident,$m:ident,$dir:ident,$rot:expr,$linear:expr) => {
        /// Checks transformed normals against transformed tangents instead of assuming equal maps.
        #[test]
        fn normal_and_tangent_remain_perpendicular() {
            let a = $a::new($linear, $v::ONE);
            let n = $n::try_new($v::X).unwrap();
            let out = a.try_transform_normal(n).unwrap().to_vector();
            assert!(out.dot(a.$dir($v::Y)).abs() < TOLERANCE);
            assert!(out.length().approx_eq(1.));
            assert!(
                $a::new($m::ZERO, $v::ZERO)
                    .try_transform_normal(n)
                    .is_none()
            );
        }
        /// Compares a rigid composition and its inverse with sequential application.
        #[test]
        fn rigid_composition_and_inverse() {
            let f = $iso::new($v::X, $rot);
            let g = $iso::new($v::Y, Default::default());
            let p = $p::from_vector($v::ONE);
            assert!(((f * g) * p).approx_eq(f * (g * p)));
            assert!(!((f * g) * p).approx_eq((g * f) * p));
            assert!((f.inverse() * (f * p)).approx_eq(p));
            assert!(
                (f * p)
                    .distance(f * $p::ORIGIN)
                    .approx_eq(p.distance($p::ORIGIN))
            );
            assert!((f * p).approx_eq(f.to_affine().transform_point(p)));
        }
    };
}
mod plane {
    //! Unequal scales and shear separate the tangent and normal transformation rules.

    use super::*;
    geometry!(
        Isometry2,
        Vector2,
        Normal2,
        Point2,
        Affine2,
        Matrix2,
        transform_vector2,
        Rotation2::try_new(Radians::new(1.)).unwrap(),
        Matrix2::from_array([[2., 1.], [0., 3.]])
    );
}
