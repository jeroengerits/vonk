use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::*;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    convex_polyhedron(c);
    height_field(c);
    triangle_mesh(c);
}

fn convex_polyhedron(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = ConvexPolyhedron::try_new(
        TriangleMesh::try_new(
            [
                Point3::new(0., 0., 0.),
                Point3::new(2., 0., 0.),
                Point3::new(0., 2., 0.),
                Point3::new(0., 0., 2.),
            ]
            .to_vec(),
            vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
        )
        .unwrap(),
    )
    .unwrap();
    let points3 = [
        Point3::new(0., 0., 0.),
        Point3::new(2., 0., 0.),
        Point3::new(0., 2., 0.),
        Point3::new(0., 0., 2.),
    ];
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("ConvexPolyhedron/try_from_points", |b| {
        b.iter(|| ConvexPolyhedron::try_from_points(black_box(&points3)))
    });
    c.bench_function("ConvexPolyhedron/try_new", |b| {
        b.iter_batched(
            || {
                TriangleMesh::try_new(
                    [
                        Point3::new(0., 0., 0.),
                        Point3::new(2., 0., 0.),
                        Point3::new(0., 2., 0.),
                        Point3::new(0., 0., 2.),
                    ]
                    .to_vec(),
                    vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
                )
                .unwrap()
            },
            ConvexPolyhedron::try_new,
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ConvexPolyhedron/mesh", |b| {
        b.iter(|| black_box(&shape).mesh())
    });
    c.bench_function("ConvexPolyhedron/volume", |b| {
        b.iter(|| black_box(&shape).volume())
    });
    c.bench_function("ConvexPolyhedron/contains", |b| {
        b.iter(|| black_box(&shape).contains(black_box(query)))
    });
    c.bench_function("ConvexPolyhedron/closest_point", |b| {
        b.iter(|| black_box(&shape).closest_point(black_box(query)))
    });
    c.bench_function("ConvexPolyhedron/distance", |b| {
        b.iter(|| black_box(&shape).distance(black_box(query)))
    });
    c.bench_function("ConvexPolyhedron/ray_intersection", |b| {
        b.iter(|| black_box(&shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("ConvexPolyhedron/transformed", |b| {
        b.iter(|| black_box(&shape).transformed(black_box(super::SHIFT3)))
    });
}

fn height_field(c: &mut Criterion) {
    let shape = HeightField::try_new(2, 2, vec![0., 1., 2., 3.]).unwrap();
    c.bench_function("HeightField/try_new", |b| {
        b.iter_batched(
            || vec![0., 1., 2., 3.],
            |data| HeightField::try_new(2, 2, data),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("HeightField/dimensions", |b| {
        b.iter(|| black_box(&shape).dimensions())
    });
    c.bench_function("HeightField/samples", |b| {
        b.iter(|| black_box(&shape).samples())
    });
    c.bench_function("HeightField/height_at", |b| {
        b.iter(|| black_box(&shape).height_at(black_box(0.25), black_box(0.75)))
    });
    c.bench_function("HeightField/to_mesh", |b| {
        b.iter(|| black_box(&shape).to_mesh())
    });
}

fn triangle_mesh(c: &mut Criterion) {
    let query = Point3::new(0.5, 0.5, 0.5);
    let shape = TriangleMesh::try_new(
        [
            Point3::new(0., 0., 0.),
            Point3::new(2., 0., 0.),
            Point3::new(0., 2., 0.),
            Point3::new(0., 0., 2.),
        ]
        .to_vec(),
        vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    )
    .unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    c.bench_function("TriangleMesh/try_new", |b| {
        b.iter_batched(
            || {
                (
                    [
                        Point3::new(0., 0., 0.),
                        Point3::new(2., 0., 0.),
                        Point3::new(0., 2., 0.),
                        Point3::new(0., 0., 2.),
                    ]
                    .to_vec(),
                    vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
                )
            },
            |(vertices, indices)| TriangleMesh::try_new(vertices, indices),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("TriangleMesh/vertices", |b| {
        b.iter(|| black_box(&shape).vertices())
    });
    c.bench_function("TriangleMesh/indices", |b| {
        b.iter(|| black_box(&shape).indices())
    });
    c.bench_function("TriangleMesh/triangle", |b| {
        b.iter(|| black_box(&shape).triangle(black_box(0)))
    });
    c.bench_function("TriangleMesh/area", |b| b.iter(|| black_box(&shape).area()));
    c.bench_function("TriangleMesh/closest_point", |b| {
        b.iter(|| black_box(&shape).closest_point(black_box(query)))
    });
    c.bench_function("TriangleMesh/distance", |b| {
        b.iter(|| black_box(&shape).distance(black_box(query)))
    });
    c.bench_function("TriangleMesh/ray_intersection", |b| {
        b.iter(|| black_box(&shape).ray_intersection(black_box(ray3)))
    });
    c.bench_function("TriangleMesh/transformed", |b| {
        b.iter(|| black_box(&shape).transformed(black_box(super::SHIFT3)))
    });
}
