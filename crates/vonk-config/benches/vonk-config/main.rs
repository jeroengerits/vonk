use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_config::{Settings, from_env, resolve};

#[path = "../../tests/support/health.rs"]
mod health;
use health::Health;

fn benches(c: &mut Criterion) {
    let input = [("HEALTH", "30")];
    let rules = Health(30);
    c.bench_function("Settings/apply", |b| {
        b.iter_batched_ref(
            Health::default,
            |r| r.apply(black_box("HEALTH"), black_box("30")),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Settings/validate", |b| {
        b.iter(|| black_box(&rules).validate())
    });
    c.bench_function("Settings/from_process", |b| {
        b.iter(|| vonk_config::from_process::<Health>(black_box(&input), "VONK_BENCH_"))
    });
    let overrides = &[("HEALTH", "45")];
    c.bench_function("Settings/resolve", |b| {
        b.iter(|| resolve::<Health>(black_box(&input), overrides))
    });
    let environment = [("GAME_HEALTH", "45")];
    c.bench_function("Settings/from_env", |b| {
        b.iter(|| from_env::<Health>(black_box(&input), "GAME_", environment))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
