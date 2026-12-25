use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_app::App;

fn running() -> App {
    let mut app = App::new(10_000_000, 3).unwrap();
    app.advance(85_000_000).unwrap();
    app
}

fn paused() -> App {
    let mut app = running();
    app.pause();
    app
}

fn measure_mut<R>(
    c: &mut Criterion,
    name: &str,
    setup: fn() -> App,
    operation: impl Fn(&mut App) -> R,
) {
    c.bench_function(name, |b| {
        b.iter_batched_ref(
            setup,
            |app| {
                let result = operation(app);
                black_box(app);
                result
            },
            BatchSize::SmallInput,
        );
    });
}

fn measure(c: &mut Criterion) {
    c.bench_function("App/new", |b| {
        b.iter(|| App::new(black_box(10_000_000), black_box(3)));
    });
    measure_mut(c, "App/advance", running, |app| {
        app.advance(black_box(16_666_667))
    });
    measure_mut(c, "App/pause", running, App::pause);
    measure_mut(c, "App/resume", paused, App::resume);
    measure_mut(c, "App/reset", running, App::reset);
    measure_mut(c, "App/close", paused, App::close);
    let app = paused();
    c.bench_function("App/should_draw", |b| {
        b.iter(|| black_box(&app).should_draw());
    });
}

criterion_group!(benches, measure);
criterion_main!(benches);
