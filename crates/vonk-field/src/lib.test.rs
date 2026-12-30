use vonk_field::{ScalarField, VectorField, heatmap};
use vonk_math::{Point2, Vector2};

const TOLERANCE: f64 = 1e-5;

#[test]
fn rectangular_storage_preserves_signed_zero_and_updates_one_cell() {
    let negative = ScalarField::new(64, 48, -0.).unwrap();
    assert_eq!(negative.dimensions(), (64, 48));
    assert_eq!(negative.values().len(), 3072);
    assert!(negative.values().iter().all(|v| v.to_bits() == 0x8000_0000));

    let mut field = ScalarField::new(64, 48, 0.).unwrap();
    assert!(field.set(31, 17, 8.));
    assert_eq!(field.get(31, 17), Some(8.));
    assert_eq!(field.get(17, 31), Some(0.));
    assert_eq!(field.get(63, 47), Some(0.));
    assert_eq!(field.get(64, 0), None);
    assert_eq!(field.get(0, 48), None);
    let mut expected = vec![0.; 3072];
    expected[17 * 64 + 31] = 8.;
    assert_eq!(field.values(), expected);
    assert!(field.set(31, 17, 1.));
    expected[17 * 64 + 31] = 1.;
    assert!(!field.set(64, 17, 9.));
    assert_eq!(field.values(), expected);
}

#[test]
fn off_diagonal_impulse_uses_fractional_weights_and_one_diffusion_step() {
    let mut field = ScalarField::new(64, 48, 0.).unwrap();
    assert!(field.set(31, 17, 8.));
    assert_eq!(field.sample(Point2::new(30.25, 17.5)), Some(1.));
    assert_eq!(field.sample(Point2::new(30.5, 17.25)), Some(3.));
    assert_eq!(field.sample(Point2::new(63., 47.)), Some(0.));
    assert_eq!(field.sample(Point2::new(63., 47.25)), None);
    assert!(field.diffuse(0.125));
    let mut expected = vec![0.; 3072];
    expected[17 * 64 + 31] = 4.;
    for (x, y) in [(31, 16), (30, 17), (32, 17), (31, 18)] {
        expected[y * 64 + x] = 1.;
    }
    assert_eq!(field.values(), expected);
    assert_eq!(field.values().iter().sum::<f32>(), 8.);
}

#[test]
fn dimensions_must_be_nonzero_and_fit_storage() {
    for (w, h) in [(0, 1), (1, 0), (usize::MAX, 2), (usize::MAX, 1)] {
        assert!(ScalarField::new(w, h, 0.).is_none());
    }
}

#[test]
fn checked_access_never_wraps_into_another_row() {
    let mut field = ScalarField::new(3, 2, 0.).unwrap();
    assert_eq!(field.dimensions(), (3, 2));
    assert!(field.set(1, 1, 2.));
    for (x, y) in [(3, 0), (0, 2), (usize::MAX, usize::MAX)] {
        assert!(!field.set(x, y, 7.));
        assert_eq!(field.get(x, y), None);
    }
    assert_eq!(field.values(), &[0., 0., 0., 0., 2., 0.]);
    assert_eq!(field.sample(Point2::new(1.5, 1.)), Some(1.));
    assert_eq!(field.sample(Point2::new(2., 1.)), Some(0.));
}

#[test]
fn sampling_rejects_points_outside_the_sample_centers() {
    let field = ScalarField::new(2, 2, 1.).unwrap();
    for c in [-0.1, 1.1, f32::NAN, f32::INFINITY] {
        assert_eq!(field.sample(Point2::new(c, 0.)), None);
        assert_eq!(field.sample(Point2::new(0., c)), None);
    }
}

#[test]
fn vector_sampling_weights_both_axes_and_each_component() {
    let mut field = VectorField::new(2, 2, Vector2::ZERO).unwrap();
    assert!(field.set(1, 0, Vector2::new(4., 0.)));
    assert!(field.set(0, 1, Vector2::new(0., -8.)));
    assert!(field.set(1, 1, Vector2::new(8., 8.)));
    assert_eq!(
        field.sample(Point2::new(0.25, 0.5)),
        Some(Vector2::new(1.5, -2.))
    );
}

#[test]
fn translated_vector_patch_preserves_weights_and_outer_centers() {
    let mut field = VectorField::new(64, 48, Vector2::ZERO).unwrap();
    assert!(field.set(31, 17, Vector2::new(4., 0.)));
    assert!(field.set(30, 18, Vector2::new(0., -8.)));
    assert!(field.set(31, 18, Vector2::new(8., 8.)));
    assert_eq!(
        field.sample(Point2::new(30.25, 17.5)),
        Some(Vector2::new(1.5, -2.))
    );
    assert_eq!(field.sample(Point2::new(63., 47.)), Some(Vector2::ZERO));
    assert_eq!(field.sample(Point2::new(63.25, 47.)), None);
}

#[test]
fn central_impulse_reaches_only_cardinal_neighbors_in_one_step() {
    let mut field = ScalarField::new(3, 3, 0.).unwrap();
    assert!(field.set(1, 1, 8.));
    assert!(field.diffuse(0.125));
    assert_eq!(field.values(), &[0., 1., 0., 1., 4., 1., 0., 1., 0.]);
}

#[test]
fn missing_neighbors_retain_their_share() {
    let mut field = ScalarField::new(3, 2, 0.).unwrap();
    assert!(field.set(0, 0, 4.));
    assert!(field.diffuse(0.25));
    assert_eq!(field.values(), &[2., 1., 0., 1., 0., 0.]);
    let mut row = ScalarField::new(3, 1, 0.).unwrap();
    assert!(row.set(0, 0, 4.));
    assert!(row.diffuse(0.25));
    assert_eq!(row.values(), &[3., 1., 0.]);
}

#[test]
fn constant_fields_survive_diffusion_and_sampling() {
    for (w, h) in [(1, 1), (1, 4), (5, 3)] {
        let mut field = ScalarField::new(w, h, f32::MAX).unwrap();
        let original = field.clone();
        assert!(field.diffuse(0.2));
        assert_eq!(field, original);
        assert_eq!(field.sample(Point2::ORIGIN), Some(f32::MAX));
    }
}

#[test]
fn repeated_steps_conserve_total_influence_within_rounding_error() {
    let mut field = ScalarField::new(7, 4, 0.).unwrap();
    assert!(field.set(6, 3, 10.));
    assert!(field.set(1, 2, 3.));
    for _ in 0..100 {
        assert!(field.diffuse(0.17));
        let total: f64 = field.values().iter().copied().map(f64::from).sum();
        assert!((total - 13.).abs() < TOLERANCE, "{total}");
    }
}

#[test]
fn rejected_steps_and_zero_rate_preserve_the_field() {
    let mut field = ScalarField::new(2, 2, 0.).unwrap();
    assert!(field.set(1, 0, 4.));
    let original = field.clone();
    for rate in [-0.01, 0.251, f32::INFINITY, f32::NAN] {
        assert!(!field.diffuse(rate));
        assert_eq!(field, original);
    }
    assert!(field.diffuse(0.));
    assert_eq!(field, original);
}

#[test]
fn nonfinite_samples_only_block_computations_that_use_them() {
    let mut field = ScalarField::new(2, 1, 1.).unwrap();
    assert!(field.set(1, 0, f32::INFINITY));
    assert_eq!(field.sample(Point2::ORIGIN), Some(1.));
    assert_eq!(field.sample(Point2::new(0.5, 0.)), None);
    assert!(!field.diffuse(0.1));
    assert_eq!(field.values(), &[1., f32::INFINITY]);
    let vectors = VectorField::new(1, 1, Vector2::new(1., f32::NAN)).unwrap();
    assert_eq!(vectors.sample(Point2::ORIGIN), None);
}

#[test]
fn heatmap_clamps_and_handles_the_full_finite_range() {
    assert_eq!(heatmap(1., -2., 6.), Some(0.375));
    assert_eq!(heatmap(-3., -2., 6.), Some(0.));
    assert_eq!(heatmap(7., -2., 6.), Some(1.));
    assert_eq!(heatmap(-3., -2., 2.), Some(0.));
    assert_eq!(heatmap(-1., -2., 2.), Some(0.25));
    assert_eq!(heatmap(3., -2., 2.), Some(1.));
    assert_eq!(heatmap(0., f32::MIN, f32::MAX), Some(0.5));
    assert_eq!(heatmap(0., 1., 1.), None);
    assert_eq!(heatmap(0., 1., 0.), None);
    assert_eq!(heatmap(f32::NAN, 0., 1.), None);
    assert_eq!(heatmap(0., 0., f32::INFINITY), None);
}
