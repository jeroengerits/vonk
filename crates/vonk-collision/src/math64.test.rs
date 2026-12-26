use vonk_collision::SpatialQuery as Query;
use vonk_geometry::Sphere;
use vonk_math::Point3;

/// Exercises separation arithmetic where subtracting in single precision would lose the result.
#[test]
fn wide_differences_survive_extreme_finite_centers() {
    let a = Sphere::try_new(Point3::new(-f32::MAX, 0., 0.), 0.).unwrap();
    let b = Sphere::try_new(Point3::new(f32::MAX, 0., 0.), 0.).unwrap();
    assert_eq!(
        Query::default().distance(&a, &b).unwrap().distance,
        2. * f64::from(f32::MAX)
    );
}
