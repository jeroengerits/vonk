//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.

use vonk_math::prelude::*;

#[test]
fn prelude_exports_size() {
    let _: vonk_math::Size2<u32> = Size2::new(800, 600);
}

/// Exercises planar math and approximate comparison without per-item imports.
#[test]
fn prelude_provides_planar_geometry_and_comparison_trait() {
    let degrees: Scalar = 90.;
    let angle = Radians::from(Degrees::new(degrees));
    let rotation = Matrix2::from_angle(angle);
    let pose = Transform2::new(Vector2::X, angle, Vector2::ONE);
    let map: Affine2 = pose.to_affine();
    let matrix: Matrix3 = map.to_matrix3();
    let point = Point2::from_vector(Vector2::X);
    assert!((rotation * Vector2::X).approx_eq(Vector2::Y));
    assert!(matrix.transform_point(point).approx_eq(Point2::new(1., 1.)));
}
