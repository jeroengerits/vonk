use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

const UP2: Isometry2 = Isometry2::new(Vector2::Y, Rotation2::IDENTITY);
const UP3: Isometry3 = Isometry3::new(Vector3::Y, Rotation3::IDENTITY);

pub fn bench(c: &mut Criterion) {
    traversal(c);
    line2(c);
    line3(c);
    line_segment2(c);
    line_segment3(c);
    plane(c);
    ray2(c);
    ray3(c);
}

fn traversal(c: &mut Criterion) {
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    let points2 = [
        Point2::new(0., 0.),
        Point2::new(1., 0.01),
        Point2::new(2., 0.),
        Point2::new(2., 2.),
        Point2::new(0., 2.),
    ];
    let points3 = [
        Point3::new(0., 0., 0.),
        Point3::new(1., 0., 0.01),
        Point3::new(2., 0., 0.),
        Point3::new(0., 2., 0.),
        Point3::new(0., 0., 2.),
    ];
    c.bench_function("Traversal/bresenham", |b| {
        b.iter(|| {
            bresenham(black_box([0, 0]), black_box([23, 9]))
                .map(black_box)
                .last()
        })
    });
    c.bench_function("Traversal/dda2", |b| {
        b.iter(|| {
            dda2(black_box(ray2), black_box([8; 2]))
                .unwrap()
                .map(black_box)
                .last()
        })
    });
    c.bench_function("Traversal/dda3", |b| {
        b.iter(|| {
            dda3(black_box(ray3), black_box([8; 3]))
                .unwrap()
                .map(black_box)
                .last()
        })
    });
    c.bench_function("Traversal/simplify_polyline2", |b| {
        b.iter(|| simplify_polyline2(black_box(&points2), black_box(0.05)))
    });
    c.bench_function("Traversal/simplify_polyline3", |b| {
        b.iter(|| simplify_polyline3(black_box(&points3), black_box(0.05)))
    });
}

fn line2(c: &mut Criterion) {
    let origin = Point2::new(-1., 0.5);
    let query = Point2::new(0.5, 0.5);
    let shape = Line2::try_new(origin, Vector2::X).unwrap();
    let vertical = Line2::try_new(Point2::ORIGIN, Vector2::Y).unwrap();
    c.bench_function("Line2/try_new", |b| {
        b.iter(|| Line2::try_new(black_box(origin), black_box(Vector2::X)))
    });
    c.bench_function("Line2/origin", |b| b.iter(|| black_box(shape).origin()));
    c.bench_function("Line2/direction", |b| {
        b.iter(|| black_box(shape).direction())
    });
    c.bench_function("Line2/at", |b| {
        b.iter(|| black_box(shape).at(black_box(1.)))
    });
    c.bench_function("Line2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Line2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Line2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP2)))
    });
    c.bench_function("Line2/intersection", |b| {
        b.iter(|| black_box(shape).intersection(black_box(vertical)))
    });
}

fn line3(c: &mut Criterion) {
    let origin = Point3::new(-1., 0.5, 0.5);
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Line3::try_new(origin, Vector3::X).unwrap();
    c.bench_function("Line3/try_new", |b| {
        b.iter(|| Line3::try_new(black_box(origin), black_box(Vector3::X)))
    });
    c.bench_function("Line3/origin", |b| b.iter(|| black_box(shape).origin()));
    c.bench_function("Line3/direction", |b| {
        b.iter(|| black_box(shape).direction())
    });
    c.bench_function("Line3/at", |b| {
        b.iter(|| black_box(shape).at(black_box(1.)))
    });
    c.bench_function("Line3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Line3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Line3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP3)))
    });
}

fn line_segment2(c: &mut Criterion) {
    let end = Point2::new(2., 0.);
    let query = Point2::new(0.5, 0.5);
    let shape = LineSegment2::try_new(Point2::ORIGIN, end).unwrap();
    let below = Point2::new(1., -1.);
    let vertical = LineSegment2::try_new(below, Point2::new(1., 1.)).unwrap();
    let ray2 = Ray2::try_new(below, Vector2::Y).unwrap();
    c.bench_function("LineSegment2/try_new", |b| {
        b.iter(|| LineSegment2::try_new(black_box(Point2::ORIGIN), black_box(end)))
    });
    c.bench_function("LineSegment2/start", |b| {
        b.iter(|| black_box(shape).start())
    });
    c.bench_function("LineSegment2/end", |b| b.iter(|| black_box(shape).end()));
    c.bench_function("LineSegment2/at", |b| {
        b.iter(|| black_box(shape).at(black_box(0.5)))
    });
    c.bench_function("LineSegment2/length", |b| {
        b.iter(|| black_box(shape).length())
    });
    c.bench_function("LineSegment2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("LineSegment2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("LineSegment2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP2)))
    });
    c.bench_function("LineSegment2/intersection", |b| {
        b.iter(|| black_box(shape).intersection(black_box(vertical)))
    });
    c.bench_function("LineSegment2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
}

fn line_segment3(c: &mut Criterion) {
    let end = Point3::new(2., 0., 0.);
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = LineSegment3::try_new(Point3::ORIGIN, end).unwrap();
    c.bench_function("LineSegment3/try_new", |b| {
        b.iter(|| LineSegment3::try_new(black_box(Point3::ORIGIN), black_box(end)))
    });
    c.bench_function("LineSegment3/start", |b| {
        b.iter(|| black_box(shape).start())
    });
    c.bench_function("LineSegment3/end", |b| b.iter(|| black_box(shape).end()));
    c.bench_function("LineSegment3/at", |b| {
        b.iter(|| black_box(shape).at(black_box(0.5)))
    });
    c.bench_function("LineSegment3/length", |b| {
        b.iter(|| black_box(shape).length())
    });
    c.bench_function("LineSegment3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("LineSegment3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("LineSegment3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP3)))
    });
}

fn plane(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Plane::try_new(Point3::ORIGIN, Vector3::X).unwrap();
    let bounds = Aabb3::try_new(Point3::ORIGIN, Point3::new(1., 1., 1.)).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Plane/try_new", |b| {
        b.iter(|| Plane::try_new(black_box(Point3::ORIGIN), black_box(Vector3::X)))
    });
    c.bench_function("Plane/normal", |b| b.iter(|| black_box(shape).normal()));
    c.bench_function("Plane/signed_distance_f64", |b| {
        b.iter(|| black_box(shape).signed_distance_f64(black_box(query)))
    });
    c.bench_function("Plane/signed_distance_range", |b| {
        b.iter(|| black_box(shape).signed_distance_range(black_box(bounds)))
    });
    c.bench_function("Plane/signed_distance", |b| {
        b.iter(|| black_box(shape).signed_distance(black_box(query)))
    });
    c.bench_function("Plane/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Plane/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Plane/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT3)))
    });
}

fn ray2(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let shape = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Ray2/origin", |b| b.iter(|| black_box(shape).origin()));
    c.bench_function("Ray2/direction", |b| {
        b.iter(|| black_box(shape).direction())
    });
    c.bench_function("Ray2/at", |b| b.iter(|| black_box(shape).at(black_box(1.))));
    c.bench_function("Ray2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Ray2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Ray2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP2)))
    });
}

fn ray3(c: &mut Criterion) {
    let origin = Point3::new(-1., 0.5, 0.5);
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Ray3::try_new(origin, Vector3::X).unwrap();
    c.bench_function("Ray3/try_new", |b| {
        b.iter(|| Ray3::try_new(black_box(origin), black_box(Vector3::X)))
    });
    c.bench_function("Ray3/origin", |b| b.iter(|| black_box(shape).origin()));
    c.bench_function("Ray3/direction", |b| {
        b.iter(|| black_box(shape).direction())
    });
    c.bench_function("Ray3/at", |b| b.iter(|| black_box(shape).at(black_box(1.))));
    c.bench_function("Ray3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Ray3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Ray3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(UP3)))
    });
}
