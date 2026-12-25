use criterion::Criterion;
use std::hint::black_box as bb;
use vonk_collision::{CollisionPair, CollisionRay, Query};
use vonk_geometry::{Aabb2, Circle, Ray2, Sphere};
use vonk_math::{Point2, Point3, Vector2};

/// Registers narrow-phase query cases on prepared shape pairs.
pub(super) fn benchmarks(c: &mut Criterion) {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let b = Aabb2::try_new(Point2::new(1., 1.), Point2::new(3., 3.)).unwrap();
    let ball = Circle::try_new(Point2::new(2.5, 1.), 1.).unwrap();
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let start = Circle::try_new(Point2::new(-3., 1.), 1.).unwrap();
    let ray = Ray2::try_new(start.center(), Vector2::X).unwrap();
    let d = [5., 0.];
    let pair = CollisionPair { a: 1, b: 2 };
    let hit = q.time_of_impact(&start, d, &a, [0.; 2]).unwrap().unwrap();
    let penetration = q.penetration(&a, &b).unwrap().unwrap();
    let witnesses = q.distance(&start, &a).unwrap();
    let ray_hit = q.ray_cast(&a, ray).unwrap().unwrap();
    let displacement = Vector2::new(5., 0.);
    c.bench_function("Penetration/translation", |it| {
        it.iter(|| bb(&penetration).translation())
    });
    c.bench_function("Penetration/try_translation_vector", |it| {
        it.iter(|| bb(&penetration).try_translation_vector())
    });
    c.bench_function("ClosestPoints/try_points", |it| {
        it.iter(|| bb(&witnesses).try_points())
    });
    c.bench_function("RayHit/try_point", |it| {
        it.iter(|| bb(&ray_hit).try_point())
    });
    c.bench_function("Ray2/at/CollisionRay", |it| {
        it.iter(|| CollisionRay::at(bb(ray), bb(3.)))
    });
    let mut group = c.benchmark_group("Query");
    macro_rules! case {
        ($id:literal,$expr:expr) => {
            group.bench_function($id, |it| it.iter(|| $expr));
        };
    }
    case!("intersects/aabb", q.intersects(bb(&a), bb(&b)));
    case!("intersection/sat", q.intersection(bb(&a), bb(&b)));
    case!("distance/gjk", q.distance(bb(&start), bb(&a)));
    case!("penetration/epa", q.penetration(bb(&ball), bb(&a)));
    case!("manifold/boxes", q.manifold(bb(&a), bb(&b)));
    case!("ray_cast/box", q.ray_cast(bb(&a), bb(ray)));
    case!(
        "shape_cast_vector/ball",
        q.shape_cast_vector(bb(&start), bb(displacement), bb(&ball))
    );
    case!(
        "shape_cast/ball",
        q.shape_cast(bb(&start), bb(d), bb(&ball))
    );
    case!(
        "time_of_impact/mixed",
        q.time_of_impact(bb(&start), bb(d), bb(&a), bb([0.; 2]))
    );
    case!("swept_bounds2/circle", q.swept_bounds2(bb(&ball), bb(d)));
    case!(
        "swept_bounds3/sphere",
        q.swept_bounds3(bb(&sphere), bb([1.; 3]))
    );
    case!("earliest_hit/single", q.earliest_hit(bb([(pair, hit)])));
    case!(
        "first_impact/single",
        q.first_impact(bb([(pair, Ok(Some(hit)))]))
    );
}
