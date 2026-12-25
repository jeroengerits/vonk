use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_config::{SettingError, Settings, from_env, from_process, resolve};

#[derive(Default)]
struct Rules(u16);

impl Settings for Rules {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        if key != "HEALTH" {
            return Err(SettingError::UnknownKey);
        }
        self.0 = value.parse().map_err(|_| SettingError::InvalidValue)?;
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.0 == 0 {
            return Err(SettingError::InvalidValue);
        }
        Ok(())
    }
}

fn operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("Settings");
    let rules = Rules(30);
    let supplied = [("HEALTH", "25")];
    let overrides = [("HEALTH", "30")];
    let environment = [("OTHER", "ignored"), ("GAME_HEALTH", "30")];
    group.bench_function("apply", |b| {
        b.iter_batched_ref(
            Rules::default,
            |candidate| candidate.apply(black_box("HEALTH"), black_box("30")),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("validate", |b| b.iter(|| black_box(&rules).validate()));
    group.bench_function("resolve", |b| {
        b.iter(|| resolve::<Rules>(black_box(&supplied), black_box(&overrides)));
    });
    group.bench_function("from_env", |b| {
        b.iter(|| from_env::<Rules>(black_box(&supplied), "GAME_", black_box(environment)));
    });
    group.bench_function("from_process", |b| {
        b.iter(|| from_process::<Rules>(black_box(&supplied), "VONK_CONFIG_BENCH_"));
    });
    group.finish();
}

criterion_group!(benches, operations);
criterion_main!(benches);
