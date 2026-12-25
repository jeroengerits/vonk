use vonk_collision::{Query, Shape};
use vonk_geometry::Circle;
use vonk_math::Point2;

/// Checks the distinct result contracts of static contacts, rays and translated shapes.
#[test]
fn result_types_distinguish_rays_sweeps_and_contacts() {
    use vonk_collision::{
        ClosestPoints, CollisionPair, ContactManifold, ContactPoint, IntersectionResult,
        Penetration, RayHit, ShapeHit, TimeOfImpact,
    };
    use vonk_geometry::Ray2;
    use vonk_math::Vector2;
    let a = Circle::try_new(Point2::from_array([0.; 2]), 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let q = Query::default();
    let ray = Ray2::try_new(a.center(), Vector2::new(1., 0.)).unwrap();
    let r: RayHit<2> = q.ray_cast(&b, ray).unwrap().unwrap();
    assert_eq!(r.distance, 3.);
    let h: ShapeHit<2> = q.shape_cast(&a, [4., 0.], &b).unwrap().unwrap();
    let t: TimeOfImpact<2> = q
        .time_of_impact(&a, [4., 0.], &b, [0.; 2])
        .unwrap()
        .unwrap();
    assert_eq!(h.fraction, t.time);
    let _: ClosestPoints<2> = q.distance(&a, &b).unwrap();
    let _: Penetration<2> = q.penetration(&a, &a).unwrap().unwrap();
    let m: ContactManifold<2> = q.manifold(&a, &a).unwrap().unwrap();
    let _: ContactPoint<2> = m.contacts[0];
    let pair = CollisionPair { a: 1, b: 2 };
    assert_eq!(q.earliest_hit([(pair, t)]).unwrap().unwrap().0, pair);
    let result: IntersectionResult<2> = q.intersection(&a, &b).unwrap();
    assert!(!result.intersects);
}

/// Exercises a single query with different concrete shape implementations.
#[test]
fn heterogeneous_query_interface() {
    let a = Circle::try_new(Point2::from_array([0.; 2]), 1.).unwrap();
    let shape: &dyn Shape<2> = &a;
    assert_eq!(Query::default().intersects(shape, &a), Ok(true));
}
