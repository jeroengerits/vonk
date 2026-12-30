use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

const OFFSET2: Isometry2 = Isometry2::new(Vector2::new(4., 0.), Rotation2::IDENTITY);
const OFFSET3: Isometry3 = Isometry3::new(Vector3::new(4., 0., 0.), Rotation3::IDENTITY);

pub fn bench(c: &mut Criterion) {
    capsule2(c);
    capsule3(c);
    circle(c);
    cone(c);
    cylinder(c);
    ellipse(c);
    ellipsoid(c);
    sphere(c);
}

fn capsule2(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let axis = LineSegment2::try_new(Point2::new(0., 0.), Point2::new(2., 0.)).unwrap();
    let shape = Capsule2::try_new(axis, 1.).unwrap();
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Capsule2/try_new", |b| {
        b.iter(|| Capsule2::try_new(black_box(axis), black_box(1.)))
    });
    c.bench_function("Capsule2/axis", |b| b.iter(|| black_box(shape).axis()));
    c.bench_function("Capsule2/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Capsule2/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Capsule2/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Capsule2/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Capsule2/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Capsule2/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET2)))
    });
}

fn capsule3(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let axis = LineSegment3::try_new(Point3::new(0., 0., 0.), Point3::new(2., 0., 0.)).unwrap();
    let shape = Capsule3::try_new(axis, 1.).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Capsule3/try_new", |b| {
        b.iter(|| Capsule3::try_new(black_box(axis), black_box(1.)))
    });
    c.bench_function("Capsule3/axis", |b| b.iter(|| black_box(shape).axis()));
    c.bench_function("Capsule3/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Capsule3/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Capsule3/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Capsule3/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Capsule3/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Capsule3/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET3)))
    });
}

fn circle(c: &mut Criterion) {
    let query = Point2::new(0.5, 0.5);
    let shape = Circle::try_new(Point2::new(0., 0.), 1.).unwrap();
    let target = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let tangent = Circle::try_new(Point2::new(2., 0.), 1.).unwrap();
    c.bench_function("Circle/shape_cast_f64/halfway", |b| {
        b.iter(|| black_box(&shape).shape_cast_f64(black_box(&target), black_box([4., 0.])))
    });
    c.bench_function("Circle/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Circle/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Circle/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Circle/intersects", |b| {
        b.iter(|| black_box(shape).intersects(black_box(tangent)))
    });
    c.bench_function("Circle/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Circle/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Circle/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET2)))
    });
    c.bench_function("Circle/area", |b| b.iter(|| black_box(shape).area()));
}

fn cone(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let axis = LineSegment3::try_new(Point3::new(0., 0., 0.), Point3::new(2., 0., 0.)).unwrap();
    let shape = Cone::try_new(axis, 1.).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Cone/try_new", |b| {
        b.iter(|| Cone::try_new(black_box(axis), black_box(1.)))
    });
    c.bench_function("Cone/axis", |b| b.iter(|| black_box(shape).axis()));
    c.bench_function("Cone/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Cone/volume", |b| b.iter(|| black_box(shape).volume()));
    c.bench_function("Cone/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Cone/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Cone/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Cone/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Cone/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT3)))
    });
}

fn cylinder(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let axis = LineSegment3::try_new(Point3::new(0., 0., 0.), Point3::new(2., 0., 0.)).unwrap();
    let shape = Cylinder::try_new(axis, 1.).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Cylinder/try_new", |b| {
        b.iter(|| Cylinder::try_new(black_box(axis), black_box(1.)))
    });
    c.bench_function("Cylinder/axis", |b| b.iter(|| black_box(shape).axis()));
    c.bench_function("Cylinder/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Cylinder/volume", |b| b.iter(|| black_box(shape).volume()));
    c.bench_function("Cylinder/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Cylinder/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Cylinder/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Cylinder/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Cylinder/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(super::SHIFT3)))
    });
}

fn ellipse(c: &mut Criterion) {
    let query = Point2::new(0., 3.);
    let radii = Vector2::new(1., 2.);
    let shape = Ellipse::try_new(Point2::ORIGIN, radii).unwrap();
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    c.bench_function("Ellipse/try_new", |b| {
        b.iter(|| Ellipse::try_new(black_box(Point2::ORIGIN), black_box(radii)))
    });
    c.bench_function("Ellipse/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Ellipse/radii", |b| b.iter(|| black_box(shape).radii()));
    c.bench_function("Ellipse/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Ellipse/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Ellipse/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Ellipse/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray2)))
    });
    c.bench_function("Ellipse/area", |b| b.iter(|| black_box(shape).area()));
}

fn ellipsoid(c: &mut Criterion) {
    let query = Point3::new(0., 0., 4.);
    let radii = Vector3::new(1., 2., 3.);
    let shape = Ellipsoid::try_new(Point3::ORIGIN, radii).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("Ellipsoid/try_new", |b| {
        b.iter(|| Ellipsoid::try_new(black_box(Point3::ORIGIN), black_box(radii)))
    });
    c.bench_function("Ellipsoid/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Ellipsoid/radii", |b| b.iter(|| black_box(shape).radii()));
    c.bench_function("Ellipsoid/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Ellipsoid/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Ellipsoid/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Ellipsoid/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Ellipsoid/volume", |b| b.iter(|| black_box(shape).volume()));
}

fn sphere(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    let target = Sphere::try_new(Point3::new(4., 0., 0.), 1.).unwrap();
    let tangent = Sphere::try_new(Point3::new(0., 0., 2.), 1.).unwrap();
    c.bench_function("Sphere/shape_cast_f64/halfway", |b| {
        b.iter(|| black_box(&shape).shape_cast_f64(black_box(&target), black_box([4., 0., 0.])))
    });
    c.bench_function("Sphere/try_new", |b| {
        b.iter(|| Sphere::try_new(black_box(Point3::ORIGIN), black_box(1.)))
    });
    c.bench_function("Sphere/center", |b| b.iter(|| black_box(shape).center()));
    c.bench_function("Sphere/radius", |b| b.iter(|| black_box(shape).radius()));
    c.bench_function("Sphere/contains", |b| {
        b.iter(|| black_box(shape).contains(black_box(query)))
    });
    c.bench_function("Sphere/intersects", |b| {
        b.iter(|| black_box(shape).intersects(black_box(tangent)))
    });
    c.bench_function("Sphere/closest_point", |b| {
        b.iter(|| black_box(shape).closest_point(black_box(query)))
    });
    c.bench_function("Sphere/distance", |b| {
        b.iter(|| black_box(shape).distance(black_box(query)))
    });
    c.bench_function("Sphere/ray_intersection", |b| {
        b.iter(|| black_box(shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("Sphere/transformed", |b| {
        b.iter(|| black_box(shape).transformed(black_box(OFFSET3)))
    });
    c.bench_function("Sphere/volume", |b| b.iter(|| black_box(shape).volume()));
}
