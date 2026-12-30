use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_camera::{OrbitCamera, Projection};
use vonk_math::{Point3, Radians, Vector3};

fn camera(c: &mut Criterion) {
    let target = Point3::new(1., 2., 3.);
    let mut tilted = OrbitCamera::new(target, 10., 1., 40.).unwrap();
    let yaw = Radians::from_degrees(45.);
    let pitch = Radians::from_degrees(-30.);
    tilted.orbit(yaw, Radians::from_degrees(30.)).unwrap();
    let mut turned = tilted;
    turned.orbit(yaw, pitch).unwrap();
    let offset = Vector3::new(3., -3., 2.);
    let mut panned = turned;
    panned.pan(offset).unwrap();
    let mut camera = panned;
    camera.zoom(-2.).unwrap();
    let mut group = c.benchmark_group("OrbitCamera");
    group.bench_function("new", |b| {
        b.iter(|| {
            OrbitCamera::new(
                black_box(target),
                black_box(10.),
                black_box(1.),
                black_box(40.),
            )
        })
    });
    group.bench_function("target", |b| b.iter(|| black_box(&camera).target()));
    group.bench_function("distance", |b| b.iter(|| black_box(&camera).distance()));
    group.bench_function("pan", |b| {
        b.iter_batched_ref(
            || turned,
            |cam| cam.pan(black_box(offset)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("orbit", |b| {
        b.iter_batched_ref(
            || tilted,
            |cam| cam.orbit(black_box(yaw), black_box(pitch)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("zoom", |b| {
        b.iter_batched_ref(
            || panned,
            |cam| cam.zoom(black_box(-2.)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("view", |b| b.iter(|| black_box(&camera).view()));
    for (name, mode) in [
        ("projection/orthographic", Projection::Orthographic),
        (
            "projection/perspective",
            Projection::Perspective(Radians::from_degrees(90.)),
        ),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| {
                camera.projection(
                    black_box(mode),
                    black_box(4.),
                    black_box(2.),
                    black_box(14.),
                )
            })
        });
    }
    group.finish();
}

criterion_group!(benches, camera);
criterion_main!(benches);
