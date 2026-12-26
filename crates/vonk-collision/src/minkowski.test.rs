use vonk_collision::SpatialQuery as Query;
use vonk_geometry::{Aabb2, Circle};
use vonk_math::Point2;

/// Compares a support witness with exhaustive vertex-pair differences.
#[test]
fn closest_direction_extremum_matches_all_vertex_differences() {
    use vonk_geometry::ConvexPolygon;
    let a = [[0., 0.], [2., 0.], [2., 2.], [0., 2.]].map(Point2::from_array);
    for dx in [0., 1., 3., 5.] {
        let b = [[dx, 4.], [dx + 1., 4.], [dx + 1., 5.]].map(Point2::from_array);
        let x = ConvexPolygon::try_new(a.to_vec()).unwrap();
        let y = ConvexPolygon::try_new(b.to_vec()).unwrap();
        let p = Query::default().distance(&x, &y).unwrap();
        let n = [
            (p.b[0] - p.a[0]) / p.distance,
            (p.b[1] - p.a[1]) / p.distance,
        ];
        let mut maximum = f64::NEG_INFINITY;
        for u in a {
            for v in b {
                let [x, y] = (u - v).to_array().map(f64::from);
                maximum = maximum.max(x * n[0] + y * n[1]);
            }
        }
        assert!((maximum + p.distance).abs() < 1e-8);
    }
}

/// Checks that missing numeric bounds and invalid displacement propagate as errors.
#[test]
fn unavailable_bounds_and_invalid_motion_do_not_mean_separation() {
    use vonk_collision::CollisionError;
    let a = Circle::try_new(Point2::new(f32::MAX, 0.), f32::MAX).unwrap();
    let q = Query::default();
    assert_eq!(q.distance(&a, &a), Err(CollisionError::Unrepresentable));
    assert_eq!(
        q.shape_cast(&a, [f64::INFINITY, 0.], &a),
        Err(CollisionError::InvalidInput)
    );
}

/// Checks witness orientation independently by reversing the two shapes.
#[test]
fn witnesses_reverse_for_mixed_pairs() {
    let a = Circle::try_new(Point2::new(-3., 0.), 1.).unwrap();
    let b = Aabb2::try_new(Point2::new(0., -1.), Point2::new(1., 1.)).unwrap();
    let q = Query::default();
    let x = q.distance(&a, &b).unwrap();
    let y = q.distance(&b, &a).unwrap();
    assert!((x.distance - 2.).abs() < 1e-5);
    for i in 0..2 {
        assert!((x.a[i] - y.b[i]).abs() < 1e-4);
        assert!((x.b[i] - y.a[i]).abs() < 1e-4);
    }
}
