use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_app::Lifecycle;

fn benches(c: &mut Criterion) {
    let life = Lifecycle::default();
    c.bench_function("Lifecycle/paused", |b| b.iter(|| life.paused()));
    c.bench_function("Lifecycle/muted", |b| b.iter(|| life.muted()));
    c.bench_function("Lifecycle/quitting", |b| b.iter(|| life.quitting()));
    c.bench_function("Lifecycle/set_paused", |b| {
        b.iter_batched_ref(
            Lifecycle::default,
            |l| l.set_paused(true),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Lifecycle/toggle_mute", |b| {
        b.iter_batched_ref(
            Lifecycle::default,
            Lifecycle::toggle_mute,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Lifecycle/request_quit", |b| {
        b.iter_batched_ref(
            Lifecycle::default,
            Lifecycle::request_quit,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Lifecycle/request_restart", |b| {
        b.iter_batched_ref(
            Lifecycle::default,
            Lifecycle::request_restart,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Lifecycle/take_restart", |b| {
        b.iter_batched_ref(
            || {
                let mut life = Lifecycle::default();
                life.request_restart();
                life
            },
            Lifecycle::take_restart,
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
