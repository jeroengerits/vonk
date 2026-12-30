use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_app::{App, Lifecycle};

fn benches(c: &mut Criterion) {
    let frame = || App::new(10_000_000, 2).unwrap();
    let deferred = || {
        let mut app = frame();
        app.advance(35_000_000).unwrap();
        app
    };
    let paused = || {
        let mut app = deferred();
        app.pause();
        app
    };
    let app = paused();
    c.bench_function("App/new", |b| b.iter(|| App::new(black_box(10_000_000), 2)));
    c.bench_function("App/advance/backlog", |b| {
        b.iter_batched_ref(frame, |a| a.advance(35_000_000), BatchSize::SmallInput)
    });
    c.bench_function("App/pause", |b| {
        b.iter_batched_ref(deferred, App::pause, BatchSize::SmallInput)
    });
    c.bench_function("App/resume", |b| {
        b.iter_batched_ref(paused, App::resume, BatchSize::SmallInput)
    });
    c.bench_function("App/reset", |b| {
        b.iter_batched_ref(paused, App::reset, BatchSize::SmallInput)
    });
    c.bench_function("App/close", |b| {
        b.iter_batched_ref(paused, App::close, BatchSize::SmallInput)
    });
    c.bench_function("App/should_draw", |b| {
        b.iter(|| black_box(&app).should_draw())
    });
    let suspended = || {
        let mut life = Lifecycle::default();
        life.set_paused(true);
        life
    };
    let muted = || {
        let mut life = suspended();
        life.toggle_mute();
        life
    };
    let pending = || {
        let mut life = muted();
        life.request_restart();
        life
    };
    let paused_life = suspended();
    let mut muted_life = Lifecycle::default();
    muted_life.toggle_mute();
    let mut quitting = pending();
    quitting.request_quit();
    c.bench_function("Lifecycle/paused", |b| {
        b.iter(|| black_box(&paused_life).paused())
    });
    c.bench_function("Lifecycle/muted", |b| {
        b.iter(|| black_box(&muted_life).muted())
    });
    c.bench_function("Lifecycle/quitting", |b| {
        b.iter(|| black_box(&quitting).quitting())
    });
    c.bench_function("Lifecycle/set_paused", |b| {
        b.iter_batched_ref(
            Lifecycle::default,
            |l| l.set_paused(true),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Lifecycle/toggle_mute", |b| {
        b.iter_batched_ref(suspended, Lifecycle::toggle_mute, BatchSize::SmallInput)
    });
    c.bench_function("Lifecycle/request_quit", |b| {
        b.iter_batched_ref(pending, Lifecycle::request_quit, BatchSize::SmallInput)
    });
    c.bench_function("Lifecycle/request_restart", |b| {
        b.iter_batched_ref(muted, Lifecycle::request_restart, BatchSize::SmallInput)
    });
    c.bench_function("Lifecycle/take_restart", |b| {
        b.iter_batched_ref(pending, Lifecycle::take_restart, BatchSize::SmallInput)
    });
}
criterion_group!(group, benches);
criterion_main!(group);
