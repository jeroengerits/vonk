//! Spatial benchmarks use `Type/operation` IDs with an optional input case.
//!
//! Keep the case names stable so baseline comparisons match the same
//! inputs across runs. See `../../BENCHMARKS.md` for filters and baselines.
//!
//! Compare queries with the same dimension and distribution. Clustered points
//! and sparse boxes exercise different pruning behavior.

use criterion::{Criterion, criterion_group, criterion_main};
use std::time::Duration;

// The operation runs on every iteration. Prepare fixtures at the call site
// and obscure their values with `black_box` to prevent constant folding.
macro_rules! bench {
    ($group:ident, $name:expr, $operation:expr $(,)?) => {
        $group.bench_function($name, |b| b.iter(|| $operation));
    };
    ($group:ident, $name:literal, $case:literal, $operation:expr $(,)?) => {
        bench!(
            $group,
            criterion::BenchmarkId::new($name, $case),
            $operation
        );
    };
}

mod spatial;
mod sweep_and_prune;

criterion_group! {
    name = spatial_benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(20))
        .measurement_time(Duration::from_millis(100))
        .sample_size(30)
        .nresamples(10_000);
    targets = spatial::benchmarks, sweep_and_prune::benchmarks
}
criterion_main!(spatial_benches);
