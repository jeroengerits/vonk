use vonk_collision::Query;
use vonk_geometry::Circle;
use vonk_math::Point2;

/// Exercises separation arithmetic where subtracting in single precision would lose the result.
#[test]
fn wide_differences_survive_extreme_finite_centers() {
    let a = Circle::try_new(Point2::new(-f32::MAX, 0.), 0.).unwrap();
    let b = Circle::try_new(Point2::new(f32::MAX, 0.), 0.).unwrap();
    assert_eq!(
        Query::default().distance(&a, &b).unwrap().distance,
        2. * f64::from(f32::MAX)
    );
}
