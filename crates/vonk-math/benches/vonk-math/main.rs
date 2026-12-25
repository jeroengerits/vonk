//! Math benchmarks use `Type/operation` IDs with an optional input case.
//!
//! Keep the case names stable so baseline comparisons match the same
//! inputs across runs. See `../../BENCHMARKS.md` for filters and baselines.
//!
//! Vector cases also register slice updates. Use the input-size suffix to
//! compare like-sized batches across layouts.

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

macro_rules! value_cases {
    ($group:ident, $type:ident, $a:ident) => {
        bench!($group, "default", $type::default());
        bench!($group, "eq", $a() == $a());
    };
}

macro_rules! arithmetic_cases {
    ($group:ident, $a:ident, $b:ident, $scale:ident) => {
        bench!($group, "add", $a() + $b());
        bench!($group, "sub", $a() - $b());
        bench!($group, "mul_scalar", $a() * $scale());
        bench!($group, "div_scalar", $a() / $scale());
        bench!($group, "neg", -$a());
    };
}

macro_rules! component_cases {
    ($group:ident, $type:ident, $first:ident, $a:ident, $b:ident, $scale:ident) => {
        value_cases!($group, $type, $a);
        arithmetic_cases!($group, $a, $b, $scale);
        bench!($group, "mul_scalar_left", $scale() * $a());
        bench!($group, "add_assign", {
            let mut value = $a();
            value += $b();
            value
        });
        bench!($group, "sub_assign", {
            let mut value = $a();
            value -= $b();
            value
        });
        bench!($group, "mul_assign_scalar", {
            let mut value = $a();
            value *= $scale();
            value
        });
        bench!($group, "div_assign_scalar", {
            let mut value = $a();
            value /= $scale();
            value
        });
        let array = $first.to_array();
        bench!($group, "from_array", $type::from_array(black_box(array)));
        bench!($group, "to_array", $a().to_array());
        bench!($group, "from_array_trait", $type::from(black_box(array)));
        bench!($group, "into_array_trait", <[_; _]>::from($a()));
        bench!($group, "splat", $type::splat($scale()));
        bench!($group, "is_finite", $a().is_finite());
        bench!($group, "is_nan", $a().is_nan());
        bench!(
            $group,
            "abs_diff_eq",
            $a().abs_diff_eq($a(), black_box(1e-6))
        );
        bench!(
            $group,
            "abs_diff_eq",
            "mismatch",
            $a().abs_diff_eq($b(), black_box(1e-6))
        );
    };
}

mod batches;
mod extended;
mod matrices;
mod rotations;
mod sizes;
mod transforms;
mod vectors;

criterion_group! {
    name = math_benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(20))
        .measurement_time(Duration::from_millis(100))
        .sample_size(30)
        .nresamples(10_000);
    targets = vectors::benchmarks, matrices::benchmarks, rotations::benchmarks, transforms::benchmarks, extended::benchmarks, sizes::benchmarks
}
criterion_main!(math_benches);
