//! Component comparisons across signed zero, invalid tolerances and compound
//! values.
//!
//! Composite values differ in individual fields so a comparison that stops
//! before the last component cannot pass.

use vonk_math::*;

#[test]
fn adjacent_floats_agree_across_scalar_vector_and_matrix_comparisons() {
    for i in 0_u32..10_000 {
        let x = f32::from_bits(i * 213_900);
        let y = x.next_up();
        let gap = y - x;
        assert!(x.ulps_eq(y, 1) && !x.ulps_eq(y, 0));
        for tolerance in [gap.next_down(), gap, gap.next_up()] {
            let a = Vector2::new(x, -x);
            let b = Vector2::new(y, -y);
            let expected = tolerance >= gap;
            assert_eq!(x.abs_diff_eq(y, tolerance), expected);
            assert_eq!(a.abs_diff_eq(b, tolerance), expected);
            assert_eq!(ApproxEq::abs_diff_eq(a, b, tolerance), expected);
            assert_eq!(
                Matrix2::from_diagonal(a).abs_diff_eq(Matrix2::from_diagonal(b), tolerance),
                expected
            );
        }
    }
}

/// Changes individual fields to verify comparisons of compound mathematical values.
#[test]
fn compound_comparisons_detect_component_changes() {
    /// Checks exact self-agreement and disagreement with a distinct value through the trait.
    fn distinct<T: ApproxEq>(a: T, b: T) {
        assert!(a.approx_eq(a));
        assert!(a.ulps_eq(a, 0));
        assert!(!a.approx_eq(b));
        assert!(!a.ulps_eq(b, 1));
    }
    let angle = Radians::new(1.);
    distinct(Matrix2::IDENTITY, Matrix2::ZERO);
    distinct(Rotation2::IDENTITY, Rotation2::try_new(angle).unwrap());
    distinct(Scale2::default(), Scale2(Vector2::X));
    distinct(Translation2(Vector2::X), Translation2(Vector2::Y));
    distinct(Shear2::new(0.), Shear2::new(1.));
    distinct(
        UnitVector2::try_new(Vector2::X).unwrap(),
        UnitVector2::try_new(Vector2::Y).unwrap(),
    );
    distinct(
        Normal2::try_new(Vector2::X).unwrap(),
        Normal2::try_new(Vector2::Y).unwrap(),
    );
    distinct(Homogeneous2(Vector2::X, 0.), Homogeneous2(Vector2::X, 1.));
    distinct(Turns::new(0.), Turns::new(1.));
    distinct(
        UnitInterval::try_new(0.).unwrap(),
        UnitInterval::try_new(1.).unwrap(),
    );
    distinct(Complex::new(1., 0.), Complex::new(1., 1.));
    distinct(
        SymmetricMatrix3::new(1., 0., 0., 1., 0., 1.),
        SymmetricMatrix3::new(1., 0., 0., 1., 0., 2.),
    );
}

/// Varies transform fields independently so no field can be omitted from comparison.
#[test]
fn transforms_compare_scale_translation_and_orientation_independently() {
    let a = Transform2::IDENTITY;
    let moved = Transform2::new(Vector2::X, Radians::ZERO, Vector2::ONE);
    assert!(!a.approx_eq(moved));
    assert!(!a.to_affine().ulps_eq(moved.to_affine(), 1));
    let b = Transform2::IDENTITY;
    let scaled = Transform2::new(Vector2::ZERO, Radians::ZERO, -Vector2::ONE);
    assert!(!b.relative_eq(scaled, 0., 0.1));
    assert!(!b.to_affine().approx_eq(scaled.to_affine()));
    let rotated = Isometry2::new(Vector2::ZERO, Rotation2::try_new(Radians::new(1.)).unwrap());
    assert!(!Isometry2::IDENTITY.ulps_eq(rotated, 1));
    let planar = Similarity2::new(Vector2::ZERO, Rotation2::IDENTITY, -1.);
    assert!(!Similarity2::default().approx_eq(planar));
}

/// Checks tolerance behavior between floating-point values on opposite sides of zero.
#[test]
fn comparison_crosses_signed_zero() {
    let u = f32::from_bits(1);
    assert!((-u).ulps_eq(u, 2));
    assert!(!(-u).ulps_eq(u, 1));
    assert!(!f32::NAN.approx_eq(f32::NAN));
    assert!(f32::INFINITY.approx_eq(f32::INFINITY));
    assert!(!1f32.relative_eq(1., -1., 0.));
    assert!(Vector2::ONE.relative_eq(Vector2::splat(1.001), 0., 0.002));
    assert!(Matrix3::IDENTITY.approx_eq(Matrix3::IDENTITY));
}

/// Exercises invalid tolerance arguments independently of component equality.
#[test]
fn component_comparisons_validate_tolerances() {
    let a = Similarity2::default();
    assert!(a.approx_eq(a));
    assert!(!a.relative_eq(a, -1., 0.));
    let p = Polar::from_cartesian(Vector2::X).unwrap();
    assert!(!p.abs_diff_eq(p, f32::NAN));
    let t = Isometry2::default();
    assert!(!t.approx_eq(Isometry2::new(Vector2::X, Rotation2::IDENTITY)));
}
