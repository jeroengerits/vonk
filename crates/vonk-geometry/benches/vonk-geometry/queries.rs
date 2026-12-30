use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    traits(c);
}

fn traits(c: &mut Criterion) {
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let p = Point2::new(0.5, 0.25);
    let other = Circle::try_new(Point2::new(3., 0.), 1.).unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let ray = Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap();
    let u = UnitInterval::try_new(0.25).unwrap();
    let ball = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    c.bench_function("BoundingVolume/bounding_volume", |b| {
        b.iter(|| BoundingVolume::bounding_volume(black_box(&disk)))
    });
    c.bench_function("Centroid/centroid", |b| {
        b.iter(|| Centroid::centroid(black_box(&disk)))
    });
    c.bench_function("ClosestPoint/closest_point", |b| {
        b.iter(|| ClosestPoint::closest_point(black_box(&disk), p))
    });
    c.bench_function("Contains/contains_target", |b| {
        b.iter(|| Contains::contains_target(black_box(&disk), &p))
    });
    c.bench_function("Distance/distance_to", |b| {
        b.iter(|| Distance::distance_to(black_box(&disk), &p))
    });
    let shifted = Aabb2::try_new(Point2::new(1., -1.), Point2::new(3., 1.)).unwrap();
    c.bench_function("Intersection/intersection_with", |b| {
        b.iter(|| Intersection::intersection_with(black_box(&bounds), &shifted))
    });
    c.bench_function("Intersects/intersects_with", |b| {
        b.iter(|| Intersects::intersects_with(black_box(&disk), &other))
    });
    c.bench_function("RayCast/ray_cast", |b| {
        b.iter(|| RayCast::ray_cast(black_box(&disk), ray))
    });
    let sample = [u, UnitInterval::try_new(0.75).unwrap()];
    c.bench_function("SampleInterior/sample_interior", |b| {
        b.iter(|| SampleInterior::sample_interior(black_box(&bounds), sample))
    });
    c.bench_function("SampleSurface/sample_surface", |b| {
        b.iter(|| SampleSurface::sample_surface(black_box(&bounds), u))
    });
    c.bench_function("ShapeCast/shape_cast", |b| {
        b.iter(|| ShapeCast::shape_cast(black_box(&disk), &other, Vector2::X))
    });
    c.bench_function("SignedDistance/signed_distance", |b| {
        b.iter(|| SignedDistance::signed_distance(black_box(&disk), p))
    });
    let direction = UnitVector2::try_new(Vector2::X).unwrap();
    c.bench_function("SupportMap/support_point", |b| {
        b.iter(|| SupportMap::support_point(black_box(&disk), direction))
    });
    c.bench_function("SurfaceArea/surface_area", |b| {
        b.iter(|| SurfaceArea::surface_area(black_box(&ball)))
    });
    let pose = Isometry2::new(3. * Vector2::X, Rotation2::IDENTITY);
    c.bench_function("Transformable/try_transform", |b| {
        b.iter(|| Transformable::try_transform(black_box(&disk), &pose))
    });
    c.bench_function("Volume/volume", |b| {
        b.iter(|| Volume::volume(black_box(&ball)))
    });
}
