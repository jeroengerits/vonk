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

/// Uses a reflection and a collapsed axis to distinguish valid and singular normal transforms.
#[test]
fn spatial_normals_follow_reflections_and_reject_singular_maps() {
    let mut t = Transform3::new(Vector3::Y, UnitQuaternion::IDENTITY, -Vector3::ONE);
    let n = Normal3::try_new(Vector3::Z).unwrap();
    let reflected = Normal3::try_new(-Vector3::Z);
    let a = t.to_affine();
    let m = a.to_matrix4();
    assert_eq!(t.transform_normal(n), reflected);
    assert_eq!(a.transform_normal(n), reflected);
    assert_eq!(m.transform_normal(n), reflected);
    assert_eq!(t.transform_vector(Vector3::Z), -Vector3::Z);
    assert_eq!(a.transform_vector(Vector3::Z), -Vector3::Z);
    assert_eq!(m.transform_vector(Vector3::Z), -Vector3::Z);
    t.scale.x = 0.;
    assert_eq!(t.transform_normal(n), None);
    assert_eq!(t.to_affine().transform_normal(n), None);
    let mut projective = m;
    projective.rows[3] = Vector4::Z;
    assert_eq!(projective.transform_normal(n), None);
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
fn spatial_interpolation_avoids_overflow_for_opposite_endpoints() {
    let a = Point3::from_array([f32::MAX, 1., -2.]);
    let b = Point3::new(-f32::MAX, 5., 8.);
    assert_eq!(a.lerp(b, 0.5).to_array(), [0., 3., 3.]);
    assert_eq!(b.to_vector(), Vector3::new(-f32::MAX, 5., 8.));
    assert_eq!(b - Vector3::Y, Point3::new(-f32::MAX, 4., 8.));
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
    let p = Point3::from_vector(Vector3::X);
    let t = Transform3::new(Vector3::Z, UnitQuaternion::IDENTITY, -Vector3::ONE);
    assert_eq!(t.transform_point(p), Point3::new(-1., 0., 1.));
    assert_eq!(t.to_affine().transform_point(p), t.transform_point(p));
    assert_eq!(
        t.to_affine().to_matrix4().transform_point(p),
        Point3::new(-1., 0., 1.)
    );
    assert_eq!(p.distance(Point3::ORIGIN), 1.);
}
