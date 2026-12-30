use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_debug::{Action, Controls, Metrics, Sample};
#[path = "../../tests/support/history.rs"]
mod history;
use history::history;

fn benches(c: &mut Criterion) {
    use vonk_debug::Profile;
    c.bench_function("Profile/new", |b| b.iter(|| Profile::new(128)));
    let mut profile = Profile::new(128);
    c.bench_function("Profile/scope", |b| {
        b.iter(|| profile.scope("update", |_| black_box(1)))
    });
    c.bench_function("Profile/memory", |b| {
        b.iter(|| profile.memory("mesh", 1024))
    });
    c.bench_function("Profile/gpu", |b| {
        b.iter(|| profile.gpu("pass", std::time::Duration::from_micros(20)))
    });
    let mut capture = Profile::new(128);
    capture.memory("mesh", 1024);
    c.bench_function("Profile/trace_json", |b| b.iter(|| capture.trace_json()));
    let sample = Sample {
        interval: 16_666_667,
        update: 100_000,
        draw: 250_000,
        ticks: 1,
    };
    let queued = || {
        let mut controls = Controls::default();
        for action in [Action::Pause, Action::Step, Action::Step] {
            controls.apply(action);
        }
        controls
    };
    let m = history();
    c.bench_function("Controls/apply", |b| {
        b.iter_batched_ref(
            Controls::default,
            |c| c.apply(Action::Pause),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Controls/advance", |b| {
        b.iter_batched_ref(
            queued,
            |c| c.advance(16_666_667),
            criterion::BatchSize::SmallInput,
        )
    });
    let controls = queued();
    c.bench_function("Controls/paused", |b| {
        b.iter(|| black_box(&controls).paused())
    });
    c.bench_function("Metrics/new", |b| b.iter(|| Metrics::new(black_box(60))));
    c.bench_function("Metrics/push", |b| {
        b.iter_batched_ref(
            history,
            |m| m.push(sample),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Metrics/samples", |b| {
        b.iter(|| {
            for sample in black_box(&m).samples() {
                black_box(sample);
            }
        })
    });
    c.bench_function("Metrics/fps", |b| b.iter(|| black_box(&m).fps()));
}
mod drawing;
mod replay;
criterion_group!(group, benches, drawing::bench, replay::bench);
criterion_main!(group);
