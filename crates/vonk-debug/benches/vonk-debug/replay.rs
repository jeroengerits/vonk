use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_debug::{Inspector, diagnostics};
#[path = "../../tests/support/counter.rs"]
mod counter;

pub fn bench(c: &mut Criterion) {
    let session = counter::recording();
    let playback = session.replay().unwrap();
    let digests: Vec<_> = (8..=39).collect();
    let bytes = diagnostics(&playback, &digests).unwrap();
    let inspect = |p| Inspector::new(p, Some(&bytes), |v| *v);
    let pending = || {
        let mut inspector = inspect(session.replay().unwrap());
        inspector.seek(32);
        inspector
    };
    let halfway = || {
        let mut inspector = pending();
        inspector.advance(16);
        inspector
    };
    let current = halfway();
    let mut wrong = digests.clone();
    wrong[11] = 88;
    let bad_bytes = diagnostics(&playback, &wrong).unwrap();
    let mut stopped = Inspector::new(session.replay().unwrap(), Some(&bad_bytes), |v| *v);
    stopped.seek(32);
    stopped.advance(16);
    c.bench_function("Debug/diagnostics", |b| {
        b.iter(|| diagnostics(&playback, black_box(&digests)))
    });
    c.bench_function("Inspector/new", |b| {
        b.iter_batched(|| session.replay().unwrap(), inspect, BatchSize::LargeInput)
    });
    c.bench_function("Inspector/comparing", |b| {
        b.iter(|| black_box(&current).comparing())
    });
    c.bench_function("Inspector/game", |b| b.iter(|| black_box(&current).game()));
    c.bench_function("Inspector/progress", |b| {
        b.iter(|| black_box(&current).progress())
    });
    c.bench_function("Inspector/mismatch", |b| {
        b.iter(|| black_box(&stopped).mismatch())
    });
    c.bench_function("Inspector/cancel", |b| {
        b.iter_batched_ref(halfway, Inspector::cancel, BatchSize::LargeInput)
    });
    c.bench_function("Inspector/seek", |b| {
        b.iter_batched_ref(halfway, |i| i.seek(8), BatchSize::LargeInput)
    });
    c.bench_function("Inspector/advance", |b| {
        b.iter_batched_ref(pending, |i| i.advance(16), BatchSize::LargeInput)
    });
}
