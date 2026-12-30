//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
//!
//! Assigning prelude values to fully qualified size types checks that both
//! paths name the same generic types, including the default component type.

use vonk_math::prelude::*;

#[test]
fn coordinate_and_rotation_conversions_preserve_the_same_displacement() {
    use vonk_math::{Cylindrical, EulerAngles, EulerOrder, Polar, Translation3};
    let polar = Polar::try_new(2., Radians::ZERO).unwrap();
    assert!(Cylindrical::try_new(polar, f32::NAN).is_none());
    let offset = Cylindrical::try_new(polar, -3.).unwrap().to_cartesian();
    let translated = Translation3::new(offset)
        .to_affine()
        .transform_point(Point3::ORIGIN);
    assert_eq!(translated, Point3::new(2., 0., -3.));
    let rotation = UnitQuaternion::from_rotation_z(Radians::new(0.5));
    let angles = EulerAngles::from_rotation(EulerOrder::ZYX, rotation);
    assert_eq!(angles.order(), EulerOrder::ZYX);
    assert!(angles.to_rotation().rotation_eq(rotation, 1e-6));
}

#[test]
fn matrix_constructors_preserve_diagonal_and_rotation_conventions() {
    use vonk_math::ProductSum;
    let m = Matrix2::new(Vector2::X * 2., Vector2::Y * 5.);
    assert_eq!(m.trace(), 7.);
    assert_eq!(
        Matrix4::from_diagonal(Vector4::new(1., 2., 4., 8.)).trace(),
        15.
    );
    assert_eq!(
        Matrix3::from_angle(Radians::new(0.75)),
        Matrix3::from_rotation(0.75)
    );
    assert_eq!(f32::sum_products([2., 3.], [4., -1.]), 5.);
    assert_eq!(f32::sum_products([], []), 0.);
}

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
