use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    convex_polygon(c);
    polygon(c);
    quad2(c);
    quad3(c);
    triangle2(c);
    triangle3(c);
}

fn convex_polygon(c: &mut Criterion) {
    let end = Point2::new(2., 0.);
    let upper_right = Point2::new(2., 2.);
    let upper_left = Point2::new(0., 2.);
    let query = Point2::new(0.5, 0.5);
    let shape =
        ConvexPolygon::try_new([Point2::ORIGIN, end, upper_right, upper_left].to_vec()).unwrap();
    let points2 = [Point2::ORIGIN, end, upper_right, upper_left];
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("ConvexPolygon/minimum_area_rectangle", |b| {
        b.iter(|| black_box(&shape).minimum_area_rectangle())
    });
    c.bench_function("ConvexPolygon/try_from_points", |b| {
        b.iter(|| ConvexPolygon::try_from_points(black_box(&points2)))
    });
    c.bench_function("ConvexPolygon/try_new", |b| {
        b.iter_batched(
            || [Point2::ORIGIN, end, upper_right, upper_left].to_vec(),
            ConvexPolygon::try_new,
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ConvexPolygon/vertices", |b| {
        b.iter(|| black_box(&shape).vertices())
    });
    c.bench_function("ConvexPolygon/area", |b| {
        b.iter(|| black_box(&shape).area())
    });
    c.bench_function("ConvexPolygon/contains", |b| {
        b.iter(|| black_box(&shape).contains(black_box(query)))
    });
    c.bench_function("ConvexPolygon/ray_intersection", |b| {
        b.iter(|| black_box(&shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("ConvexPolygon/closest_point", |b| {
        b.iter(|| black_box(&shape).closest_point(black_box(query)))
    });
    c.bench_function("ConvexPolygon/distance", |b| {
        b.iter(|| black_box(&shape).distance(black_box(query)))
    });
    c.bench_function("ConvexPolygon/transformed", |b| {
        b.iter(|| black_box(&shape).transformed(black_box(super::SHIFT2)))
    });
}

fn polygon(c: &mut Criterion) {
    let end = Point2::new(2., 0.);
    let upper_right = Point2::new(2., 2.);
    let upper_left = Point2::new(0., 2.);
    let query = Point2::new(0.5, 0.5);
    let shape = Polygon::try_new([Point2::ORIGIN, end, upper_right, upper_left].to_vec()).unwrap();
    let window = ConvexPolygon::try_new(vec![
        Point2::ORIGIN,
        Point2::new(1., 0.),
        Point2::new(1., 2.),
        upper_left,
    ])
    .unwrap();
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Polygon/try_new", |b| {
        b.iter_batched(
            || [Point2::ORIGIN, end, upper_right, upper_left].to_vec(),
            Polygon::try_new,
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Polygon/vertices", |b| {
        b.iter(|| black_box(&shape).vertices())
    });
    c.bench_function("Polygon/triangulate", |b| {
        b.iter(|| black_box(&shape).triangulate())
    });
    c.bench_function("Polygon/clip_by", |b| {
        b.iter(|| black_box(&shape).clip_by(black_box(&window)))
    });
    c.bench_function("Polygon/area", |b| b.iter(|| black_box(&shape).area()));
    c.bench_function("Polygon/contains", |b| {
        b.iter(|| black_box(&shape).contains(black_box(query)))
    });
    c.bench_function("Polygon/ray_intersection", |b| {
        b.iter(|| black_box(&shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Polygon/closest_point", |b| {
        b.iter(|| black_box(&shape).closest_point(black_box(query)))
    });
    c.bench_function("Polygon/distance", |b| {
        b.iter(|| black_box(&shape).distance(black_box(query)))
    });
    c.bench_function("Polygon/transformed", |b| {
        b.iter(|| black_box(&shape).transformed(black_box(super::SHIFT2)))
    });
}

fn quad2(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let end = Point2::new(2., 0.);
    let upper_right = Point2::new(2., 2.);
    let upper_left = Point2::new(0., 2.);
    let shape = Quad2::try_new(Point2::ORIGIN, end, upper_right, upper_left).unwrap();
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Quad2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Quad2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Quad2/triangles", |b| {
        b.iter(|| black_box(shape).triangles())
    });
    c.bench_function("Quad2/area", |b| b.iter(|| black_box(shape).area()));
    c.bench_function("Quad2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Quad2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT2)))
    });
    c.bench_function("Quad2/try_new", |b| {
        b.iter(|| {
            Quad2::try_new(
                black_box(Point2::ORIGIN),
                black_box(end),
                black_box(upper_right),
                black_box(upper_left),
            )
        })
    });
    c.bench_function("Quad2/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
}

fn quad3(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let end = Point3::new(2., 0., 0.);
    let upper_right = Point3::new(2., 2., 0.);
    let upper_left = Point3::new(0., 2., 0.);
    let shape = Quad3::try_new(Point3::ORIGIN, end, upper_right, upper_left).unwrap();
    let ray3 = Ray3::try_new(Point3::new(1.5, 0.5, 1.), -Vector3::Z).unwrap();
    c.bench_function("Quad3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Quad3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Quad3/triangles", |b| {
        b.iter(|| black_box(shape).triangles())
    });
    c.bench_function("Quad3/area", |b| b.iter(|| black_box(shape).area()));
    c.bench_function("Quad3/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Quad3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT3)))
    });
    c.bench_function("Quad3/try_new", |b| {
        b.iter(|| {
            Quad3::try_new(
                black_box(Point3::ORIGIN),
                black_box(end),
                black_box(upper_right),
                black_box(upper_left),
            )
        })
    });
}

fn triangle2(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let end = Point2::new(2., 0.);
    let upper_right = Point2::new(2., 2.);
    let shape = Triangle2::try_new(Point2::ORIGIN, end, upper_right).unwrap();
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Triangle2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Triangle2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Triangle2/try_new", |b| {
        b.iter(|| {
            Triangle2::try_new(
                black_box(Point2::ORIGIN),
                black_box(end),
                black_box(upper_right),
            )
        })
    });
    c.bench_function("Triangle2/vertices", |b| {
        b.iter(|| black_box(shape).vertices())
    });
    c.bench_function("Triangle2/area", |b| b.iter(|| black_box(shape).area()));
    c.bench_function("Triangle2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT2)))
    });
    c.bench_function("Triangle2/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Triangle2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
}

fn triangle3(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let end = Point3::new(2., 0., 0.);
    let upper_right = Point3::new(2., 2., 0.);
    let shape = Triangle3::try_new(Point3::ORIGIN, end, upper_right).unwrap();
    let ray3 = Ray3::try_new(Point3::new(1.5, 0.5, 1.), -Vector3::Z).unwrap();
    c.bench_function("Triangle3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Triangle3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Triangle3/try_new", |b| {
        b.iter(|| {
            Triangle3::try_new(
                black_box(Point3::ORIGIN),
                black_box(end),
                black_box(upper_right),
            )
        })
    });
    c.bench_function("Triangle3/vertices", |b| {
        b.iter(|| black_box(shape).vertices())
    });
    c.bench_function("Triangle3/area", |b| b.iter(|| black_box(shape).area()));
    c.bench_function("Triangle3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT3)))
    });
    c.bench_function("Triangle3/normal", |b| b.iter(|| black_box(shape).normal()));
    c.bench_function("Triangle3/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Triangle3/ray_hit", |b| {
        b.iter(|| black_box(shape).ray_hit(black_box(ray3)))
    });
}
