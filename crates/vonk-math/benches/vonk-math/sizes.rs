//! Width, height and depth are distinct fixture values. The `f32` cases compare
//! array and vector conversions with direct construction in axis order.

use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Size2, Size3, Vector2, Vector3};

macro_rules! size_cases {
    ($c:ident, $size:ident, $vector:ident, $($dimension:expr),+) => {{
        let value = $size::new($($dimension),+);
        let array = value.to_array();
        let vector = $vector::new($($dimension),+);
        let a = || black_box(value);
        let mut group = $c.benchmark_group(stringify!($size));
        bench!(group, "default", $size::<f32>::default());
        bench!(group, "eq", a() == a());
        bench!(group, "new", $size::new($(black_box($dimension)),+));
        bench!(group, "from_array", $size::from_array(black_box(array)));
        bench!(group, "to_array", a().to_array());
        bench!(group, "from_vector", $size::from_vector(black_box(vector)));
        bench!(group, "to_vector", a().to_vector());
        bench!(group, "is_empty", a().is_empty());
        group.finish();
    }};
}

/// Registers extent and conversion operations for both size dimensions.
pub(super) fn benchmarks(c: &mut Criterion) {
    size_cases!(c, Size2, Vector2, 1920_f32, 1080_f32);
    size_cases!(c, Size3, Vector3, 32_f32, 16_f32, 8_f32);
}
