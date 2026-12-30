use criterion::Criterion;
use std::hint::black_box;
use vonk_collision::{CollisionPair, CollisionRay, Query, SpatialQuery};
use vonk_geometry::{Circle, Ray2, Ray3, Sphere};
use vonk_math::{Point2, Point3, Vector2, Vector3};

#[path = "../../tests/support/selection.rs"]
mod selection;
pub fn bench(c: &mut Criterion) {
    query(c);
    spatial_query(c);
    conversions(c);
    conversions_3d(c);
}

fn conversions_3d(c: &mut Criterion) {
    let query = SpatialQuery::default();
    let a = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let b = Sphere::try_new(Point3::new(0., 0., 4.), 1.).unwrap();
    let overlapping = Sphere::try_new(Point3::new(0., 0., 1.5), 1.).unwrap();
    let closest = query.distance(&a, &b).unwrap();
    let contact = query.penetration(&a, &overlapping).unwrap().unwrap();
    let ray = Ray3::try_new(Point3::ORIGIN, Vector3::Z).unwrap();
    let hit = query.ray_cast(&b, ray).unwrap().unwrap();
    c.bench_function("ClosestPoints/try_points/3d", |bencher| {
        bencher.iter(|| black_box(&closest).try_points())
    });
    c.bench_function("Penetration/try_translation_vector/3d", |bencher| {
        bencher.iter(|| black_box(&contact).try_translation_vector())
    });
    c.bench_function("RayHit/try_point/3d", |bencher| {
        bencher.iter(|| black_box(&hit).try_point())
    });
    c.bench_function("CollisionRay/at/3d", |bencher| {
        bencher.iter(|| CollisionRay::at(black_box(ray), -2.))
    });
}

fn query(c: &mut Criterion) {
    let q = Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::from_vector(Vector2::X * 4.), 1.).unwrap();
    let velocity = Vector2::X * 4.;
    let delta = velocity.to_array().map(f64::from);
    let impact = q
        .time_of_impact(&a, [3., 0.], &b, [-1., 0.])
        .unwrap()
        .unwrap();
    let hits = selection::hits(impact);
    let [late, tied, winner] = hits.map(|(pair, hit)| (pair, Ok(Some(hit))));
    let candidates = [late, (CollisionPair { a: 1, b: 3 }, Ok(None)), tied, winner];
    let near = Circle::try_new(Point2::new(1., 0.), 1.).unwrap();
    c.bench_function("Query/intersection", |bencher| {
        bencher.iter(|| black_box(&q).intersection(&a, &near))
    });
    c.bench_function("Query/swept_bounds2", |bencher| {
        bencher.iter(|| black_box(&q).swept_bounds2(&a, [4., 0.]))
    });
    c.bench_function("Query/shape_cast", |bencher| {
        bencher.iter(|| black_box(&q).shape_cast(&a, delta, &b))
    });
    c.bench_function("Query/time_of_impact", |bencher| {
        bencher.iter(|| black_box(&q).time_of_impact(&a, [3., 0.], &b, [-1., 0.]))
    });
    c.bench_function("Query/earliest_hit", |bencher| {
        bencher.iter(|| q.earliest_hit(black_box(&hits).iter().copied()))
    });
    c.bench_function("Query/first_impact", |bencher| {
        bencher.iter(|| q.first_impact(black_box(&candidates).iter().copied()))
    });
}

fn spatial_query(c: &mut Criterion) {
    let q = SpatialQuery::default();
    let a = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let b = Sphere::try_new(Point3::from_vector(Vector3::Z * 4.), 1.).unwrap();
    let velocity = Vector3::Z * 4.;
    let delta = velocity.to_array().map(f64::from);
    let da = [0., 0., 3.];
    let db = [0., 0., -1.];
    let impact = q.time_of_impact(&a, da, &b, db).unwrap().unwrap();
    let hits = selection::hits(impact);
    let [late, tied, winner] = hits.map(|(pair, hit)| (pair, Ok(Some(hit))));
    let candidates = [late, (CollisionPair { a: 1, b: 3 }, Ok(None)), tied, winner];
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let ray = Ray3::try_new(Point3::ORIGIN, Vector3::Z).unwrap();
    let near = Sphere::try_new(Point3::new(0., 0., 1.5), 1.).unwrap();
    c.bench_function("SpatialQuery/intersects", |bencher| {
        bencher.iter(|| black_box(&q).intersects(&a, &b))
    });
    c.bench_function("SpatialQuery/intersection", |bencher| {
        bencher.iter(|| black_box(&q).intersection(&a, &near))
    });
    c.bench_function("SpatialQuery/ray_cast", |bencher| {
        bencher.iter(|| black_box(&q).ray_cast(&b, ray))
    });
    c.bench_function("SpatialQuery/penetration/overlap", |bencher| {
        bencher.iter(|| black_box(&q).penetration(&a, &near))
    });
    c.bench_function("SpatialQuery/distance", |bencher| {
        bencher.iter(|| black_box(&q).distance(&a, &b))
    });
    c.bench_function("SpatialQuery/manifold/overlap", |bencher| {
        bencher.iter(|| black_box(&q).manifold(&a, &near))
    });
    c.bench_function("SpatialQuery/swept_bounds2", |bencher| {
        bencher.iter(|| black_box(&q).swept_bounds2(&disk, [4., 0.]))
    });
    c.bench_function("SpatialQuery/swept_bounds3", |bencher| {
        bencher.iter(|| black_box(&q).swept_bounds3(&a, delta))
    });
    c.bench_function("SpatialQuery/shape_cast", |bencher| {
        bencher.iter(|| black_box(&q).shape_cast(&a, delta, &b))
    });
    c.bench_function("SpatialQuery/shape_cast_vector", |bencher| {
        bencher.iter(|| black_box(&q).shape_cast_vector(&a, velocity, &b))
    });
    c.bench_function("SpatialQuery/time_of_impact", |bencher| {
        bencher.iter(|| black_box(&q).time_of_impact(&a, da, &b, db))
    });
    c.bench_function("SpatialQuery/earliest_hit", |bencher| {
        bencher.iter(|| q.earliest_hit(black_box(&hits).iter().copied()))
    });
    c.bench_function("SpatialQuery/first_impact", |bencher| {
        bencher.iter(|| q.first_impact(black_box(&candidates).iter().copied()))
    });
}

fn conversions(c: &mut Criterion) {
    let q = Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let overlapping = Circle::try_new(Point2::new(1.5, 0.), 1.).unwrap();
    let closest = q.distance(&a, &b).unwrap();
    let contact = q.penetration(&a, &overlapping).unwrap().unwrap();
    let ray = Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap();
    let hit = q.ray_cast(&b, ray).unwrap().unwrap();
    c.bench_function("ClosestPoints/try_points", |bencher| {
        bencher.iter(|| black_box(&closest).try_points())
    });
    c.bench_function("Penetration/translation", |bencher| {
        bencher.iter(|| black_box(&contact).translation())
    });
    c.bench_function("Penetration/try_translation_vector", |bencher| {
        bencher.iter(|| black_box(&contact).try_translation_vector())
    });
    c.bench_function("RayHit/try_point", |bencher| {
        bencher.iter(|| black_box(&hit).try_point())
    });
    c.bench_function("CollisionRay/at", |bencher| {
        bencher.iter(|| CollisionRay::at(black_box(ray), -2.))
    });
}
