use vonk_math::Point2;
use vonk_region::{Containment, Region};

const TOLERANCE: f64 = 1e-6;

fn p(x: f32, y: f32) -> Point2 {
    Point2::new(x, y)
}

fn square() -> [Point2; 4] {
    [p(0., 0.), p(4., 0.), p(4., 4.), p(0., 4.)]
}

fn district_ring() -> [Point2; 5] {
    [p(0., 0.), p(0., 8.), p(12., 8.), p(9., 4.), p(6., 0.)]
}

#[test]
fn clockwise_district_owns_subdivisions_and_includes_the_closing_edge() {
    let mut ring = district_ring();
    let district = Region::new(&ring).unwrap();
    ring.reverse();
    assert_eq!(district.boundary(), district_ring());
    assert_eq!(district.area(), 72.);
    assert_eq!(Region::new(&ring).unwrap().area(), 72.);
    assert_eq!(district.classify(p(10.5, 6.)), Containment::Boundary);
    assert_eq!(district.classify(p(10.25, 6.)), Containment::Inside);
    assert_eq!(district.classify(p(10.75, 6.)), Containment::Outside);
    assert!(district.contains(p(3., 0.)));
    assert!(district.contains(p(3., 0.25)));
    assert!(!district.contains(p(3., -0.25)));
}

#[test]
fn exterior_line_points_insert_two_crossings_and_preserve_clockwise_order() {
    let ring = district_ring();
    let district = Region::new(&ring).unwrap();
    let start = p(-15., -1.);
    let end = p(-7.5, 0.);
    let (left, right) = district.split(start, end).unwrap();
    let west = p(0., 1.);
    let east = p(7.5, 2.);
    assert_eq!(left.boundary(), [west, ring[1], ring[2], ring[3], east]);
    assert_eq!(right.boundary(), [ring[0], west, east, ring[4]]);
    assert_eq!(left.area(), 62.25);
    assert_eq!(right.area(), 9.75);
    assert!((left.area() + right.area() - district.area()).abs() < TOLERANCE);
    let midpoint = p(3.75, 1.5);
    assert_eq!(district.classify(midpoint), Containment::Inside);
    for half in [&left, &right] {
        assert_eq!(half.classify(midpoint), Containment::Boundary);
        assert!(half.contains(midpoint));
    }
    assert!((left.shared_boundary_length(&right) - 57.25_f64.sqrt()).abs() < TOLERANCE);
    assert_eq!(district.split(end, start), Some((right, left)));
    assert_eq!(district.boundary(), ring);
}

#[test]
fn diagonal_border_counts_both_partial_segments_only_for_disjoint_interiors() {
    let district = Region::new(&district_ring()).unwrap();
    let low = p(7.5, 2.);
    let high = p(10.5, 6.);
    let neighbor = Region::new(&[low, p(14., 2.), high]).unwrap();
    assert_eq!(district.shared_boundary_length(&neighbor), 5.);
    assert_eq!(neighbor.shared_boundary_length(&district), 5.);
    assert!(district.is_adjacent(&neighbor));
    assert!(neighbor.is_adjacent(&district));

    let inside = Region::new(&[low, p(4., 2.), high]).unwrap();
    let touching = Region::new(&[low, p(14., 2.), p(14., 3.)]).unwrap();
    for other in [inside, touching] {
        assert_eq!(district.shared_boundary_length(&other), 0.);
        assert!(!district.is_adjacent(&other));
    }
}

#[test]
fn both_windings_preserve_order_and_include_the_boundary() {
    let mut ring = square();
    for _ in 0..2 {
        let region = Region::new(&ring).unwrap();
        assert_eq!(region.boundary(), ring);
        assert_eq!(region.area(), 16.);
        assert_eq!(region.classify(p(2., 2.)), Containment::Inside);
        for point in [ring[0], p(0., 2.), p(4., 4.)] {
            assert_eq!(region.classify(point), Containment::Boundary);
            assert!(region.contains(point));
        }
        for point in [
            p(0., 5.),
            p(-0.001, 2.),
            p(f32::NAN, 0.),
            p(1., f32::INFINITY),
        ] {
            assert_eq!(region.classify(point), Containment::Outside);
            assert!(!region.contains(point));
        }
        ring.reverse();
    }
}

#[test]
fn rejects_invalid_rings_including_a_star_with_consistent_local_turns() {
    let [a, b, c, d] = square();
    for ring in [
        vec![],
        vec![a, b],
        vec![a, b, p(2., 0.)],
        vec![a, b, c, d, a],
        vec![a, b, c, a, b, c],
        vec![a, b, p(1., 0.), c, d],
        vec![a, b, p(2., 1.), c, d],
        vec![a, c, b, d],
        vec![p(2., 5.), b, p(0., 3.), p(4., 3.), a],
        vec![a, b, p(1., f32::NAN)],
        vec![a, b, p(f32::INFINITY, 1.)],
    ] {
        assert!(Region::new(&ring).is_none(), "{ring:?}");
    }
}

#[test]
fn diagonal_through_vertices_returns_left_then_right_without_duplicates() {
    let [a, b, c, d] = square();
    let region = Region::new(&square()).unwrap();
    let (left, right) = region.split(a, c).unwrap();
    assert_eq!(left.boundary(), [a, c, d]);
    assert_eq!(right.boundary(), [a, b, c]);
    assert_eq!(left.area() + right.area(), region.area());
    assert!((left.shared_boundary_length(&right) - 32_f64.sqrt()).abs() < TOLERANCE);
    assert_eq!(region.split(c, a), Some((right, left)));
    assert_eq!(region.boundary(), square());
}

#[test]
fn infinite_line_crosses_clockwise_ring_and_conserves_area() {
    let mut ring = square();
    ring.reverse();
    let region = Region::new(&ring).unwrap();
    let (left, right) = region.split(p(-3., 0.), p(-1., 1.)).unwrap();
    assert_eq!(left.area(), 6.);
    assert_eq!(right.area(), 10.);
    assert!(left.contains(p(0., 4.)));
    assert!(left.is_adjacent(&right));
    let (a, b) = region.split(p(0., 0.), p(3., 1.)).unwrap();
    assert!((a.area() + b.area() - region.area()).abs() < TOLERANCE);
    assert!(a.is_adjacent(&b));
}

#[test]
fn tangent_edge_corner_miss_and_invalid_lines_leave_region_intact() {
    let region = Region::new(&square()).unwrap();
    for (a, b) in [
        (p(0., 0.), p(1., 0.)),
        (p(-1., 1.), p(1., -1.)),
        (p(5., 0.), p(5., 2.)),
        (p(1., 1.), p(1., 1.)),
        (p(f32::NAN, 1.), p(2., 3.)),
    ] {
        assert!(region.split(a, b).is_none());
    }
    assert_eq!(region.boundary(), square());
}

#[test]
fn partial_shared_edge_spans_multiple_segments_in_either_winding() {
    let [a, b, c, d] = square();
    let region = Region::new(&[a, b, p(4., 2.), c, d]).unwrap();
    let mut ring = [p(4., 1.), p(6., 1.), p(6., 5.), p(4., 5.)];
    for _ in 0..2 {
        let other = Region::new(&ring).unwrap();
        assert_eq!(region.shared_boundary_length(&other), 3.);
        assert_eq!(other.shared_boundary_length(&region), 3.);
        assert!(region.is_adjacent(&other));
        ring.reverse();
    }
}

#[test]
fn excludes_corner_contacts_gaps_and_overlapping_interiors() {
    let region = Region::new(&square()).unwrap();
    for (x, y) in [(4., 4.), (4.0001, 0.), (2., 0.), (0., 0.), (2., 2.)] {
        let other = Region::new(&square().map(|q| p(q.x + x, q.y + y))).unwrap();
        assert_eq!(region.shared_boundary_length(&other), 0.);
        assert!(!other.is_adjacent(&region));
    }
}

#[test]
fn wide_coordinates_keep_area_finite_and_split_at_origin() {
    let m = f32::MAX;
    let region = Region::new(&[p(-m, -m), p(m, -m), p(m, m), p(-m, m)]).unwrap();
    assert_eq!(region.area(), 4. * f64::from(m).powi(2));
    let (left, right) = region.split(p(0., -m), p(0., m)).unwrap();
    assert_eq!(left.shared_boundary_length(&right), 2. * f64::from(m));
}
