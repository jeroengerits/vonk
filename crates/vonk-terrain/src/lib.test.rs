use vonk_terrain::{HeightMap, TerrainError};

const TOLERANCE: f64 = 1e-5;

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
