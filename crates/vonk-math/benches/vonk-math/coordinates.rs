use criterion::Criterion;
use std::hint::black_box;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    barycentric(c);
    cylindrical(c);
    homogeneous2(c);
    homogeneous3(c);
    point2(c);
    point3(c);
    polar(c);
    spherical(c);
    size2(c);
    size3(c);
}

fn barycentric(c: &mut Criterion) {
    let input0 = Point2::new(0.25, 0.25);
    let input1 = Point2::new(0., 0.);
    let input2 = Point2::new(1., 0.);
    let input3 = Point2::new(0., 1.);
    let input4 = [1_f64, 2., 3.];
    let value = Barycentric::try_new(0.25, 0.5).unwrap();
    c.bench_function("Barycentric/try_new", |b| {
        b.iter(|| Barycentric::try_new(black_box(0.), black_box(1.)))
    });
    c.bench_function("Barycentric/try_from_triangle", |b| {
        b.iter(|| {
            Barycentric::try_from_triangle(
                black_box(input0),
                black_box(input1),
                black_box(input2),
                black_box(input3),
            )
        })
    });
    c.bench_function("Barycentric/try_from_signed_areas", |b| {
        b.iter(|| Barycentric::try_from_signed_areas(black_box(input4), black_box(6_f64)))
    });
    c.bench_function("Barycentric/weights", |b| {
        b.iter(|| black_box(value).weights())
    });
    c.bench_function("Barycentric/interpolate", |b| {
        b.iter(|| black_box(value).interpolate(black_box(0.), black_box(1.), black_box(0.5)))
    });
}

fn cylindrical(c: &mut Criterion) {
    let input0 = Polar::try_new(2., Radians::new(0.5)).unwrap();
    let input1 = Vector3::new(1.25, 2.5, 3.75);
    let value = Cylindrical::try_new(input0, 0.5).unwrap();
    c.bench_function("Cylindrical/try_new", |b| {
        b.iter(|| Cylindrical::try_new(black_box(input0), black_box(0.5)))
    });
    c.bench_function("Cylindrical/from_cartesian", |b| {
        b.iter(|| Cylindrical::from_cartesian(black_box(input1)))
    });
    c.bench_function("Cylindrical/to_cartesian", |b| {
        b.iter(|| black_box(value).to_cartesian())
    });
    c.bench_function("Cylindrical/planar", |b| {
        b.iter(|| black_box(value).planar())
    });
    c.bench_function("Cylindrical/height", |b| {
        b.iter(|| black_box(value).height())
    });
}

fn homogeneous2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let input1 = Point2::from_vector(Vector2::X);
    let value = Homogeneous2::new(input0, 0.5);
    let direction = Homogeneous2::from_direction(input0);
    c.bench_function("Homogeneous2/new", |b| {
        b.iter(|| Homogeneous2::new(black_box(input0), black_box(0.5)))
    });
    c.bench_function("Homogeneous2/from_point", |b| {
        b.iter(|| Homogeneous2::from_point(black_box(input1)))
    });
    c.bench_function("Homogeneous2/from_direction", |b| {
        b.iter(|| Homogeneous2::from_direction(black_box(input0)))
    });
    c.bench_function("Homogeneous2/try_direction", |b| {
        b.iter(|| black_box(direction).try_direction())
    });
    c.bench_function("Homogeneous2/try_point", |b| {
        b.iter(|| black_box(value).try_point())
    });
    c.bench_function("Homogeneous2/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}

fn homogeneous3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let input1 = Point3::from_vector(Vector3::X);
    let value = Homogeneous3::new(input0, 0.5);
    let direction = Homogeneous3::from_direction(input0);
    c.bench_function("Homogeneous3/new", |b| {
        b.iter(|| Homogeneous3::new(black_box(input0), black_box(0.5)))
    });
    c.bench_function("Homogeneous3/from_point", |b| {
        b.iter(|| Homogeneous3::from_point(black_box(input1)))
    });
    c.bench_function("Homogeneous3/from_direction", |b| {
        b.iter(|| Homogeneous3::from_direction(black_box(input0)))
    });
    c.bench_function("Homogeneous3/try_direction", |b| {
        b.iter(|| black_box(direction).try_direction())
    });
    c.bench_function("Homogeneous3/try_point", |b| {
        b.iter(|| black_box(value).try_point())
    });
    c.bench_function("Homogeneous3/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}

fn point2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let other = Point2::new(4., 4.);
    let value = Point2::from_vector(Vector2::X);
    let input2 = input0.to_array();
    c.bench_function("Point2/new", |b| {
        b.iter(|| Point2::new(black_box(1.25), black_box(2.5)))
    });
    c.bench_function("Point2/from_vector", |b| {
        b.iter(|| Point2::from_vector(black_box(input0)))
    });
    c.bench_function("Point2/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
    c.bench_function("Point2/from_array", |b| {
        b.iter(|| Point2::from_array(black_box(input2)))
    });
    c.bench_function("Point2/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Point2/distance", |b| {
        b.iter(|| black_box(value).distance(black_box(other)))
    });
    c.bench_function("Point2/lerp", |b| {
        b.iter(|| black_box(value).lerp(black_box(other), black_box(0.5)))
    });
}

fn point3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let other = Point3::new(3., 3., 6.);
    let value = Point3::from_vector(Vector3::X);
    let input2 = input0.to_array();
    c.bench_function("Point3/new", |b| {
        b.iter(|| Point3::new(black_box(1.25), black_box(2.5), black_box(3.75)))
    });
    c.bench_function("Point3/from_vector", |b| {
        b.iter(|| Point3::from_vector(black_box(input0)))
    });
    c.bench_function("Point3/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
    c.bench_function("Point3/from_array", |b| {
        b.iter(|| Point3::from_array(black_box(input2)))
    });
    c.bench_function("Point3/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Point3/distance", |b| {
        b.iter(|| black_box(value).distance(black_box(other)))
    });
    c.bench_function("Point3/lerp", |b| {
        b.iter(|| black_box(value).lerp(black_box(other), black_box(0.5)))
    });
}

fn polar(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let input1 = Vector2::new(1.25, 2.5);
    let value = Polar::try_new(2., Radians::new(0.5)).unwrap();
    c.bench_function("Polar/try_new", |b| {
        b.iter(|| Polar::try_new(black_box(2.), black_box(input0)))
    });
    c.bench_function("Polar/from_cartesian", |b| {
        b.iter(|| Polar::from_cartesian(black_box(input1)))
    });
    c.bench_function("Polar/to_cartesian", |b| {
        b.iter(|| black_box(value).to_cartesian())
    });
    c.bench_function("Polar/radius", |b| b.iter(|| black_box(value).radius()));
    c.bench_function("Polar/angle", |b| b.iter(|| black_box(value).angle()));
}

fn spherical(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let input1 = Vector3::new(1.25, 2.5, 3.75);
    let elevation = Radians::new(-0.25);
    let value = Spherical::try_new(2., input0, elevation).unwrap();
    c.bench_function("Spherical/try_new", |b| {
        b.iter(|| Spherical::try_new(black_box(2.), black_box(input0), black_box(elevation)))
    });
    c.bench_function("Spherical/from_cartesian", |b| {
        b.iter(|| Spherical::from_cartesian(black_box(input1)))
    });
    c.bench_function("Spherical/to_cartesian", |b| {
        b.iter(|| black_box(value).to_cartesian())
    });
    c.bench_function("Spherical/radius", |b| b.iter(|| black_box(value).radius()));
    c.bench_function("Spherical/azimuth", |b| {
        b.iter(|| black_box(value).azimuth())
    });
    c.bench_function("Spherical/elevation", |b| {
        b.iter(|| black_box(value).elevation())
    });
}

fn size2(c: &mut Criterion) {
    let input0 = [1.25_f32, 2.5];
    let value = Size2::from_array(input0);
    let input2 = Vector2::new(1.25, 2.5);
    c.bench_function("Size2/new", |b| {
        b.iter(|| Size2::new(black_box(1.25_f32), black_box(2.5)))
    });
    c.bench_function("Size2/from_array", |b| {
        b.iter(|| Size2::from_array(black_box(input0)))
    });
    c.bench_function("Size2/to_array", |b| b.iter(|| black_box(value).to_array()));
    c.bench_function("Size2/is_empty", |b| {
        b.iter(|| black_box(&value).is_empty())
    });
    c.bench_function("Size2/from_vector", |b| {
        b.iter(|| Size2::from_vector(black_box(input2)))
    });
    c.bench_function("Size2/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}

fn size3(c: &mut Criterion) {
    let input0 = [1.25_f32, 2.5, 3.75];
    let value = Size3::from_array(input0);
    let input2 = Vector3::new(1.25, 2.5, 3.75);
    c.bench_function("Size3/new", |b| {
        b.iter(|| Size3::new(black_box(1.25_f32), black_box(2.5), black_box(3.75)))
    });
    c.bench_function("Size3/from_array", |b| {
        b.iter(|| Size3::from_array(black_box(input0)))
    });
    c.bench_function("Size3/to_array", |b| b.iter(|| black_box(value).to_array()));
    c.bench_function("Size3/is_empty", |b| {
        b.iter(|| black_box(&value).is_empty())
    });
    c.bench_function("Size3/from_vector", |b| {
        b.iter(|| Size3::from_vector(black_box(input2)))
    });
    c.bench_function("Size3/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}
