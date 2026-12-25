//! Position arithmetic separates translation from displacement. Opposite
//! extreme coordinates can have a finite midpoint even if their difference overflows.
//!
//! A reflected or stretched tangent and its transformed normal must remain
//! perpendicular. Pure rotations would hide use of the wrong normal transform.

use vonk_math::*;

/// Checks normal orientation against a tangent transformed by unequal planar scales.
#[test]
fn planar_normals_stay_perpendicular_after_nonuniform_scale() {
    let t = Transform2::new(Vector2::Y, Radians::ZERO, Vector2::new(2., 1.));
    let a = t.to_affine();
    let m = a.to_matrix3();
    let n = Normal2::try_new(Vector2::ONE).unwrap();
    let tangent = Vector2::X - Vector2::Y;
    let expected = Vector2::new(2., -1.);
    assert_eq!(t.transform_vector(tangent), expected);
    assert_eq!(a.transform_vector(tangent), expected);
    assert_eq!(m.transform_vector(tangent), expected);
    let normal = t.transform_normal(n).unwrap();
    assert_eq!(normal.to_vector().dot(expected), 0.);
    assert_eq!(a.transform_normal(n), Some(normal));
    assert_eq!(m.transform_normal(n), Some(normal));
    assert_eq!(Matrix3::ZERO.transform_normal(n), None);
}

/// Uses unequal planar coordinates to check interpolation and displacement order.
#[test]
fn planar_displacement_and_interpolation_preserve_coordinate_order() {
    let a = Point2::new(-2., 4.);
    let b = Point2::new(1., 8.);
    assert_eq!(a.to_vector(), Vector2::new(-2., 4.));
    assert_eq!(b - Vector2::new(3., 4.), a);
    assert_eq!(a.distance(b), 5.);
    assert_eq!(a.lerp(b, 0.5), Point2::new(-0.5, 6.));
    assert_eq!(a.lerp(b, 2.), Point2::new(4., 12.));
}

/// Interpolates between large opposite endpoints without requiring a finite single-precision difference.
#[test]
fn interpolation_avoids_overflow_for_opposite_endpoints() {
    let a = Point2::from_array([f32::MAX, 1.]);
    let b = Point2::new(-f32::MAX, 5.);
    assert_eq!(a.lerp(b, 0.5).to_array(), [0., 3.]);
    assert_eq!(b.to_vector(), Vector2::new(-f32::MAX, 5.));
    assert_eq!(b - Vector2::Y, Point2::new(-f32::MAX, 4.));
}

/// Checks that the typed point operation alone includes the translation offset.
#[test]
fn typed_positions_exclude_translation_from_directions() {
    let a = Point2::from_array([1., 2.]);
    assert_eq!(a - Point2::ORIGIN, Vector2::new(1., 2.));
    assert_eq!((a + Vector2::X).to_array(), [2., 2.]);
    let m = Matrix3::from_translation(Vector2::Y);
    assert_eq!(m.transform_point(a), Point2::new(1., 3.));
    let planar = Transform2::new(Vector2::Y, Radians::ZERO, Vector2::ONE);
    assert_eq!(planar.transform_point(a), Point2::new(1., 3.));
    assert_eq!(planar.to_affine().transform_point(a), Point2::new(1., 3.));
}
