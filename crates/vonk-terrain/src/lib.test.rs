use vonk_terrain::{HeightMap, TerrainError};

#[test]
fn terrain_errors_describe_the_accepted_domain() {
    assert!(
        TerrainError::InvalidDimensions
            .to_string()
            .contains("two rows and two columns")
    );
    assert!(
        TerrainError::InvalidHeight
            .to_string()
            .contains("finite f32")
    );
    assert!(
        TerrainError::InvalidBrush
            .to_string()
            .contains("positive radius")
    );
    assert!(TerrainError::InvalidErosion.to_string().contains("[0, 1]"));
}

#[path = "../tests/support/surface.rs"]
mod surface;

const TOLERANCE: f64 = 1e-5;

#[test]
fn rectangular_ramp_preserves_rows_and_weights_the_peak_on_both_axes() {
    let samples = surface::ramp_with_peak();
    let map = HeightMap::new(64, 48, samples.clone()).unwrap();
    assert_eq!(map.dimensions(), (64, 48));
    assert_eq!(map.samples(), samples);
    assert_eq!(&map.samples()[62..66], &[124., 126., -1., 1.]);
    assert_eq!(map.samples()[30 * 64 + 23], 24.);
    assert_eq!(map.samples()[23 * 64 + 30], 37.);
    assert_eq!(map.elevation(22.5, 30.25), Some(17.75));
    assert_eq!(map.slope(22.5, 30.25), Some((8., -5.)));
    assert_eq!(map.elevation(63., 47.), Some(79.));
    assert_eq!(map.slope(63., 47.), Some((2., -1.)));
    assert_eq!(map.elevation(63.25, 47.), None);
    assert_eq!(map.slope(63., 47.25), None);
}

#[test]
fn lowering_the_peak_changes_the_forward_grade_but_leaves_the_radius_intact() {
    let mut map = HeightMap::new(64, 48, surface::ramp_with_peak()).unwrap();
    assert_eq!(map.elevation(23., 30.), Some(24.));
    assert_eq!(map.slope(23., 30.), Some((-6., -9.)));
    map.deform(23., 30., 5., -10.).unwrap();
    assert_eq!(map.elevation(23., 30.), Some(14.));
    assert_eq!(map.slope(23., 30.), Some((-4., -7.)));
    assert_eq!(map.elevation(26., 30.), Some(18.));
    assert_eq!(map.elevation(26., 34.), Some(18.));
    assert_eq!(map.elevation(30., 23.), Some(37.));
    let diagonal = map.elevation(24., 31.).unwrap();
    assert!((diagonal - (7. + 2. * 2_f64.sqrt())).abs() < TOLERANCE);
}

#[test]
fn one_erosion_step_balances_the_peak_and_closed_ramp_borders() {
    let mut expected = surface::ramp_with_peak();
    let mut map = HeightMap::new(64, 48, expected.clone()).unwrap();
    map.erode(0.5, 0.75).unwrap();

    for y in 0..48 {
        expected[y * 64] += 0.28125;
        expected[y * 64 + 63] -= 0.28125;
    }
    for x in 0..64 {
        expected[x] -= 0.09375;
        expected[47 * 64 + x] += 0.09375;
    }
    expected[30 * 64 + 23] = 18.375;
    expected[30 * 64 + 22] = 15.5;
    expected[30 * 64 + 24] = 19.3125;
    expected[29 * 64 + 23] = 18.3125;
    expected[31 * 64 + 23] = 16.5;
    assert_eq!(map.samples(), expected);
    let total: f64 = map.samples().iter().copied().map(f64::from).sum();
    assert_eq!(total, 121_352.);
}

#[test]
fn rejects_invalid_rectangles_and_samples() {
    for (width, height, count) in [
        (0, 2, 0),
        (2, 1, 2),
        (1, 3, 3),
        (2, 2, 3),
        (2, 2, 5),
        (usize::MAX, 2, 0),
    ] {
        assert_eq!(
            HeightMap::new(width, height, vec![0.; count]),
            Err(TerrainError::InvalidDimensions)
        );
    }
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            HeightMap::new(2, 2, vec![0., 0., 0., value]),
            Err(TerrainError::InvalidHeight)
        );
    }
}

#[test]
fn planar_ramp_includes_last_row_and_column() {
    let map = HeightMap::new(3, 2, vec![1., 3., 5., -2., 0., 2.]).unwrap();
    assert_eq!(map.dimensions(), (3, 2));
    for (x, y, z) in [(0.25, 0.5, 0.), (1.5, 1., 1.), (2., 0.5, 3.5), (2., 1., 2.)] {
        assert_eq!(map.elevation(x, y), Some(z));
        assert_eq!(map.slope(x, y), Some((2., -3.)));
    }
}

#[test]
fn bilinear_cross_term_and_forward_derivative_at_seam() {
    let map = HeightMap::new(3, 2, vec![0., 0., 0., 0., 8., 6.]).unwrap();
    assert_eq!(map.elevation(0.25, 0.5), Some(1.));
    assert_eq!(map.slope(0.25, 0.5), Some((4., 2.)));
    assert_eq!(map.slope(1., 0.5), Some((-1., 8.)));
}

#[test]
fn queries_reject_invalid_coordinates() {
    let map = HeightMap::new(2, 2, vec![0.; 4]).unwrap();
    for x in [-0.01, 1.01, f64::INFINITY, f64::NAN] {
        assert_eq!(map.elevation(x, 0.), None);
        assert_eq!(map.slope(0., x), None);
    }
}

#[test]
fn brush_falls_off_radially_and_stops_at_radius() {
    let mut map = HeightMap::new(4, 2, vec![0.; 8]).unwrap();
    map.deform(0., 0., 2., -4.).unwrap();
    assert_eq!(&map.samples()[..5], &[-4., -2., 0., 0., -2.]);
    assert!((f64::from(map.samples()[5]) + 4. - 2. * 2_f64.sqrt()).abs() < TOLERANCE);
    assert_eq!(&map.samples()[6..], &[0., 0.]);
}

#[test]
fn failed_edits_leave_even_earlier_samples_untouched() {
    let mut map = HeightMap::new(2, 2, vec![0., 0., 0., f32::MAX]).unwrap();
    let original = map.clone();
    assert_eq!(
        map.deform(1., 1., 2., f32::MAX),
        Err(TerrainError::InvalidHeight)
    );
    for args in [
        (0., 0., 0., 1.),
        (0., 0., -1., 1.),
        (f64::NAN, 0., 1., 1.),
        (0., 0., f64::INFINITY, 1.),
        (0., 0., 1., f32::NAN),
    ] {
        assert_eq!(
            map.deform(args.0, args.1, args.2, args.3),
            Err(TerrainError::InvalidBrush)
        );
    }
    for (threshold, rate) in [
        (-1., 1.),
        (f32::INFINITY, 1.),
        (0., -0.1),
        (0., 1.1),
        (0., f32::NAN),
    ] {
        assert_eq!(
            map.erode(threshold, rate),
            Err(TerrainError::InvalidErosion)
        );
    }
    assert_eq!(map, original);
}

#[test]
fn erosion_moves_only_excess_to_direct_neighbors_in_one_step() {
    let mut map = HeightMap::new(3, 2, vec![10., 0., 0., 0., 0., 0.]).unwrap();
    map.erode(2., 1.).unwrap();
    assert_eq!(map.samples(), &[6., 2., 0., 2., 0., 0.]);
}

#[test]
fn uniform_surface_stays_flat() {
    let mut map = HeightMap::new(3, 3, vec![-7.; 9]).unwrap();
    map.erode(0., 1.).unwrap();
    assert_eq!(map.samples(), &[-7.; 9]);
}

#[test]
fn repeated_erosion_conserves_total_height() {
    let mut map = HeightMap::new(3, 3, vec![1., -2., 3., 4., 14., 6., 7., 8., -9.]).unwrap();
    for _ in 0..20 {
        map.erode(0.3, 0.7).unwrap();
    }
    let total: f64 = map.samples().iter().copied().map(f64::from).sum();
    assert!((total - 32.).abs() < TOLERANCE);
}
