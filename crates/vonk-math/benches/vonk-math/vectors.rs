//! Single-vector arithmetic and geometry, plus throughput for batch updates.
//!
//! Extreme and subnormal inputs exercise normalization where squaring
//! components directly in `f32` would overflow or underflow.
//!
//! The batch cases use the same operation across several lengths. Compare them
//! by elements processed rather than treating a whole slice as one vector.

use super::batches;
use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Vector2, Vector3, Vector4};

macro_rules! vector_cases {
    ($group:ident, $vector:ident, $first:expr, $second:expr) => {{
        let (first, second) = ($first, $second);
        let unit = second.normalize();
        let a = || black_box(first);
        let b = || black_box(second);
        let scale = || black_box(-2.0_f32);
        let lower = $vector::splat(-3.0);
        let upper = $vector::splat(3.0);
        let extreme = $vector::splat(f32::MAX);
        let subnormal = $vector::splat(f32::from_bits(1));

        component_cases!($group, $vector, first, a, b, scale);
        bench!($group, "abs", a().abs());
        bench!($group, "min", a().min(b()));
        bench!($group, "max", a().max(b()));
        bench!(
            $group,
            "clamp",
            a().clamp(black_box(lower), black_box(upper))
        );
        bench!($group, "component_mul", a().component_mul(b()));
        bench!($group, "component_div", a().component_div(b()));
        bench!($group, "floor", a().floor());
        bench!($group, "ceil", a().ceil());
        bench!($group, "round", a().round());
        bench!($group, "dot", a().dot(b()));
        bench!($group, "length", a().length());
        bench!($group, "length_squared", a().length_squared());
        bench!($group, "distance", a().distance(b()));
        bench!($group, "distance_squared", a().distance_squared(b()));
        bench!($group, "normalize", a().normalize());
        bench!(
            $group,
            "normalize",
            "extreme",
            black_box(extreme).normalize()
        );
        bench!(
            $group,
            "normalize",
            "subnormal",
            black_box(subnormal).normalize()
        );
        bench!($group, "try_normalize", a().try_normalize());
        bench!(
            $group,
            "try_normalize",
            "zero",
            black_box($vector::ZERO).try_normalize()
        );
        bench!($group, "normalize_or_zero", a().normalize_or_zero());
        bench!(
            $group,
            "normalize_or_zero",
            "zero",
            black_box($vector::ZERO).normalize_or_zero()
        );
        bench!($group, "lerp", a().lerp(b(), black_box(0.25)));
        bench!($group, "project_onto", a().project_onto(b()));
        bench!($group, "reflect", a().reflect(b()));
        // Use the same precomputed direction on both sides of each comparison.
        bench!(
            $group,
            "project_onto",
            "unit",
            a().project_onto(black_box(unit))
        );
        bench!(
            $group,
            "project_onto_unit",
            a().project_onto_unit(black_box(unit))
        );
        bench!($group, "reflect", "unit", a().reflect(black_box(unit)));
        bench!($group, "reflect_unit", a().reflect_unit(black_box(unit)));
    }};
}

/// Registers scalar-vector and batch cases for the supported dimensions.
pub(super) fn benchmarks(c: &mut Criterion) {
    let a = Vector2::new(3.25, -4.5);
    let b = Vector2::new(-1.0, 2.0);
    let x = a.extend(7.0);
    let y = b.extend(6.0);
    let p = x.extend(-9.0);
    let q = y.extend(8.0);
    let rotation = 0.5_f32.sin_cos();

    let mut group = c.benchmark_group("Vector2");
    vector_cases!(group, Vector2, a, b);
    bench!(group, "new", Vector2::new(black_box(a.x), black_box(a.y)));
    bench!(group, "perp", black_box(a).perp());
    bench!(group, "perp_dot", black_box(a).perp_dot(black_box(b)));
    bench!(group, "rotate", black_box(a).rotate(black_box(0.5)));
    let angle = vonk_math::Radians::new(0.5);
    bench!(
        group,
        "rotate_angle",
        black_box(a).rotate_angle(black_box(angle))
    );
    bench!(
        group,
        "rotate_sin_cos",
        black_box(a).rotate_sin_cos(black_box(rotation))
    );
    bench!(group, "extend", black_box(a).extend(black_box(7.0)));
    batches::vector2(&mut group);
    group.finish();

    let mut group = c.benchmark_group("Vector3");
    vector_cases!(group, Vector3, x, y);
    bench!(
        group,
        "new",
        Vector3::new(black_box(x.x), black_box(x.y), black_box(x.z))
    );
    bench!(group, "cross", black_box(x).cross(black_box(y)));
    let a64 = x.to_array().map(f64::from);
    let b64 = y.to_array().map(f64::from);
    bench!(
        group,
        "cross_f64",
        Vector3::cross_f64(black_box(a64), black_box(b64))
    );
    bench!(group, "extend", black_box(x).extend(black_box(1.0)));
    bench!(group, "truncate", black_box(x).truncate());
    batches::vector3(&mut group);
    group.finish();

    let mut group = c.benchmark_group("Vector4");
    vector_cases!(group, Vector4, p, q);
    bench!(
        group,
        "new",
        Vector4::new(
            black_box(p.x),
            black_box(p.y),
            black_box(p.z),
            black_box(p.w)
        )
    );
    bench!(group, "truncate", black_box(p).truncate());
    batches::vector4(&mut group);
}
