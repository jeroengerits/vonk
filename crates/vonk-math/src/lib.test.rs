//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
//!
//! Assigning prelude values to fully qualified size types checks that both
//! paths name the same generic types, including the default component type.

use vonk_math::prelude::*;

/// Uses both dimensional size types through the same prelude import.
#[test]
fn prelude_exports_both_size_types() {
    let _: vonk_math::Size2<u32> = Size2::new(800, 600);
    let _: vonk_math::Size3 = Size3::new(1., 2., 3.);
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

/// Combines spatial prelude types with items imported from the crate root.
#[test]
fn prelude_spatial_types_interoperate_with_root_exports() {
    let pose = Transform3::new(Vector3::Y, UnitQuaternion::IDENTITY, Vector3::ONE);
    let map: Affine3 = pose.to_affine();
    let matrix: Matrix4 = map.to_matrix4();
    let point: vonk_math::Point3 = matrix.transform_point(Point3::ORIGIN);
    assert_eq!(point, vonk_math::Point3::new(0., 1., 0.));
    assert_eq!(matrix * Vector4::W, vonk_math::Vector4::new(0., 1., 0., 1.));
}
