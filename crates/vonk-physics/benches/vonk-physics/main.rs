use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_math::{Point2, Vector2};
use vonk_physics::{Body, Collider, step};
fn benches(c: &mut Criterion) {
    let ball = || Body::new(Point2::ORIGIN, Collider::Circle(1.), 1.);
    c.bench_function("Body/new", |b| b.iter(ball));
    c.bench_function("Body/impulse", |b| {
        b.iter_batched_ref(ball, |body| body.impulse(Vector2::X), BatchSize::SmallInput)
    });
    c.bench_function("Physics/step", |b| {
        b.iter_batched_ref(
            || [ball(), ball()],
            |bodies| step(bodies, Vector2::Y, 0.01),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
