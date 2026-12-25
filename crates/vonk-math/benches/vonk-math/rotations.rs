//! Radian arithmetic, conversions and trigonometry.

use criterion::Criterion;
use std::hint::black_box;
use vonk_math::Radians;

pub(super) fn benchmarks(c: &mut Criterion) {
    let angle = Radians::new(0.5);
    let other = Radians::new(-1.25);
    let a = || black_box(angle);
    let b = || black_box(other);
    let scale = || black_box(-2.0_f32);
    let mut group = c.benchmark_group("Radians");
    value_cases!(group, Radians, a);
    arithmetic_cases!(group, a, b, scale);
    bench!(group, "new", Radians::new(black_box(0.5)));
    bench!(
        group,
        "from_degrees",
        Radians::from_degrees(black_box(47.0))
    );
    bench!(group, "to_radians", a().to_radians());
    bench!(group, "to_degrees", a().to_degrees());
    bench!(group, "sin_cos", a().sin_cos());
    group.finish();
}
