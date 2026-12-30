use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

const OFFSET2: Isometry2 = Isometry2::new(Vector2::new(3., 0.), Rotation2::IDENTITY);
const OFFSET3: Isometry3 = Isometry3::new(Vector3::new(3., 0., 0.), Rotation3::IDENTITY);

pub fn bench(c: &mut Criterion) {
    aabb2(c);
    aabb3(c);
    obb2(c);
    obb3(c);
    frustum(c);
}

fn aabb2(c: &mut Criterion) {
    let upper_right = Point2::new(2., 2.);
    let query = Point2::new(0.5, 0.5);
    let shape = Aabb2::try_new(Point2::ORIGIN, upper_right).unwrap();
    let points2 = [
        Point2::ORIGIN,
        Point2::new(2., 0.),
        upper_right,
        Point2::new(0., 2.),
    ];
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    let adjacent = Aabb2::try_new(Point2::new(2., 0.), Point2::new(4., 2.)).unwrap();
    let target = Aabb2::try_new(Point2::new(4., 0.), Point2::new(6., 2.)).unwrap();
    c.bench_function("Aabb2/shape_cast_f64/halfway", |b| {
        b.iter(|| black_box(&shape).shape_cast_f64(black_box(&target), black_box([4., 0.])))
    });
    c.bench_function("Aabb2/try_new", |b| {
        b.iter(|| Aabb2::try_new(black_box(Point2::ORIGIN), black_box(upper_right)))
    });
    c.bench_function("Aabb2/from_points", |b| {
        b.iter(|| Aabb2::from_points(black_box(&points2)))
    });
    c.bench_function("Aabb2/min", |b| b.iter(|| black_box(shape).min()));
    c.bench_function("Aabb2/max", |b| b.iter(|| black_box(shape).max()));
    c.bench_function("Aabb2/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Aabb2/half_extents", |b| {
        b.iter(|| black_box(shape).half_extents())
    });
    c.bench_function("Aabb2/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Aabb2/intersects", |b| {
        b.iter(|| black_box(shape).intersects(black_box(adjacent)))
    });
    c.bench_function("Aabb2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Aabb2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Aabb2/try_expanded", |b| {
        b.iter(|| black_box(shape).try_expanded(black_box(0.5)))
    });
    c.bench_function("Aabb2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Aabb2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET2)))
    });
}

fn aabb3(c: &mut Criterion) {
    let max_corner = Point3::new(2., 2., 2.);
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Aabb3::try_new(Point3::ORIGIN, max_corner).unwrap();
    let points3 = [
        Point3::ORIGIN,
        Point3::new(2., 0., 0.),
        Point3::new(0., 2., 0.),
        Point3::new(0., 0., 2.),
    ];
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    let adjacent = Aabb3::try_new(Point3::new(0., 0., 2.), Point3::new(2., 2., 4.)).unwrap();
    let target = Aabb3::try_new(Point3::new(4., 0., 0.), Point3::new(6., 2., 2.)).unwrap();
    c.bench_function("Aabb3/shape_cast_f64/halfway", |b| {
        b.iter(|| black_box(&shape).shape_cast_f64(black_box(&target), black_box([4., 0., 0.])))
    });
    c.bench_function("Aabb3/try_new", |b| {
        b.iter(|| Aabb3::try_new(black_box(Point3::ORIGIN), black_box(max_corner)))
    });
    c.bench_function("Aabb3/from_points", |b| {
        b.iter(|| Aabb3::from_points(black_box(&points3)))
    });
    c.bench_function("Aabb3/min", |b| b.iter(|| black_box(shape).min()));
    c.bench_function("Aabb3/max", |b| b.iter(|| black_box(shape).max()));
    c.bench_function("Aabb3/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Aabb3/half_extents", |b| {
        b.iter(|| black_box(shape).half_extents())
    });
    c.bench_function("Aabb3/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Aabb3/intersects", |b| {
        b.iter(|| black_box(shape).intersects(black_box(adjacent)))
    });
    c.bench_function("Aabb3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Aabb3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Aabb3/try_expanded", |b| {
        b.iter(|| black_box(shape).try_expanded(black_box(0.5)))
    });
    c.bench_function("Aabb3/intersects_ray", |b| {
        b.iter(|| black_box(shape).intersects_ray(black_box(ray3)))
    });
    c.bench_function("Aabb3/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Aabb3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET3)))
    });
}

fn obb2(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let shape = Obb2::try_new(Point2::ORIGIN, Vector2::ONE, Rotation2::IDENTITY).unwrap();
    let ray2 = Ray2::try_new(Point2::new(-2., 0.5), Vector2::X).unwrap();
    c.bench_function("Obb2/try_new", |b| {
        b.iter(|| {
            Obb2::try_new(
                black_box(Point2::ORIGIN),
                black_box(Vector2::ONE),
                black_box(Rotation2::IDENTITY),
            )
        })
    });
    c.bench_function("Obb2/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Obb2/half_extents", |b| {
        b.iter(|| black_box(shape).half_extents())
    });
    c.bench_function("Obb2/rotation", |b| b.iter(|| black_box(shape).rotation()));
    c.bench_function("Obb2/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Obb2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Obb2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Obb2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Obb2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET2)))
    });
}

fn obb3(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Obb3::try_new(Point3::ORIGIN, Vector3::ONE, Rotation3::IDENTITY).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-2., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Obb3/try_new", |b| {
        b.iter(|| {
            Obb3::try_new(
                black_box(Point3::ORIGIN),
                black_box(Vector3::ONE),
                black_box(Rotation3::IDENTITY),
            )
        })
    });
    c.bench_function("Obb3/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Obb3/half_extents", |b| {
        b.iter(|| black_box(shape).half_extents())
    });
    c.bench_function("Obb3/rotation", |b| b.iter(|| black_box(shape).rotation()));
    c.bench_function("Obb3/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Obb3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Obb3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Obb3/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Obb3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET3)))
    });
}

fn frustum(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Frustum::try_new(Matrix4::IDENTITY).unwrap();
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let bounds = Aabb3::try_new(Point3::ORIGIN, Point3::new(1., 1., 1.)).unwrap();
    c.bench_function("Frustum/try_new", |b| {
        b.iter(|| Frustum::try_new(black_box(Matrix4::IDENTITY)))
    });
    c.bench_function("Frustum/planes", |b| b.iter(|| black_box(&shape).planes()));
    c.bench_function("Frustum/contains", |b| {
        b.iter(|| black_box(&shape).contains(black_box(query)))
    });
    c.bench_function("Frustum/intersects_sphere", |b| {
        b.iter(|| black_box(&shape).intersects_sphere(black_box(sphere)))
    });
    c.bench_function("Frustum/intersects_aabb", |b| {
        b.iter(|| black_box(&shape).intersects_aabb(black_box(bounds)))
    });
}
