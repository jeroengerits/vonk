use vonk_collision::{Query, Shape};
use vonk_geometry::Sphere;
use vonk_math::Point3;

/// Checks the distinct result contracts of static contacts, rays and translated shapes.
#[test]
fn result_types_distinguish_rays_sweeps_and_contacts() {
    use vonk_collision::{
        ClosestPoints, CollisionPair, ContactManifold, ContactPoint, IntersectionResult,
        Penetration, RayHit, ShapeHit, TimeOfImpact,
    };
    use vonk_geometry::Ray3;
    use vonk_math::Vector3;
    let a = Sphere::try_new(Point3::from_array([0.; 3]), 1.).unwrap();
    let b = Sphere::try_new(Point3::new(4., 0., 0.), 1.).unwrap();
    let q = Query::default();
    let ray = Ray3::try_new(a.center(), Vector3::new(1., 0., 0.)).unwrap();
    let r: RayHit<3> = q.ray_cast(&b, ray).unwrap().unwrap();
    assert_eq!(r.distance, 3.);
    let h: ShapeHit<3> = q.shape_cast(&a, [4., 0., 0.], &b).unwrap().unwrap();
    let t: TimeOfImpact<3> = q
        .time_of_impact(&a, [4., 0., 0.], &b, [0.; 3])
        .unwrap()
        .unwrap();
    assert_eq!(h.fraction, t.time);
    let _: ClosestPoints<3> = q.distance(&a, &b).unwrap();
    let _: Penetration<3> = q.penetration(&a, &a).unwrap().unwrap();
    let m: ContactManifold<3> = q.manifold(&a, &a).unwrap().unwrap();
    let _: ContactPoint<3> = m.contacts[0];
    let pair = CollisionPair { a: 1, b: 2 };
    assert_eq!(q.earliest_hit([(pair, t)]).unwrap().unwrap().0, pair);
    let result: IntersectionResult<3> = q.intersection(&a, &b).unwrap();
    assert!(!result.intersects);
}

/// Exercises a single query with different concrete shape implementations.
#[test]
fn heterogeneous_query_interface() {
    let a = Sphere::try_new(Point3::from_array([0.; 3]), 1.).unwrap();
    let shape: &dyn Shape<3> = &a;
    assert_eq!(Query::default().intersects(shape, &a), Ok(true));
}
