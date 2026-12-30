use criterion::Criterion;
use std::hint::black_box;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    scalars(c);
    complex(c);
    fraction(c);
    interval(c);
    unit_interval(c);
    approx_eq(c);
}

fn scalars(c: &mut Criterion) {
    c.bench_function("Scalar/clamp", |b| {
        b.iter(|| clamp(black_box(3.), black_box(0.), black_box(2.)))
    });
    c.bench_function("Scalar/inverse_lerp", |b| {
        b.iter(|| inverse_lerp(black_box(-2.), black_box(4.), black_box(2.5)))
    });
    c.bench_function("Scalar/is_near_zero", |b| {
        b.iter(|| is_near_zero(black_box(0.5), black_box(0.001)))
    });
    c.bench_function("Scalar/lerp", |b| {
        b.iter(|| lerp(black_box(-2.), black_box(4.), black_box(0.75)))
    });
    c.bench_function("Scalar/remap", |b| {
        b.iter(|| {
            remap(
                black_box(0.5),
                black_box(0.),
                black_box(1.),
                black_box(-2.),
                black_box(4.),
            )
        })
    });
    c.bench_function("Scalar/rsqrt", |b| b.iter(|| rsqrt(black_box(0.5))));
    c.bench_function("Scalar/saturate", |b| b.iter(|| saturate(black_box(-0.5))));
    c.bench_function("Scalar/sign", |b| b.iter(|| sign(black_box(0.5))));
    c.bench_function("Scalar/smootherstep", |b| {
        b.iter(|| smootherstep(black_box(0.), black_box(1.), black_box(0.25)))
    });
    c.bench_function("Scalar/smoothstep", |b| {
        b.iter(|| smoothstep(black_box(0.), black_box(1.), black_box(0.25)))
    });
    c.bench_function("Scalar/wrap", |b| {
        b.iter(|| wrap(black_box(-4.5), black_box(0.), black_box(2.)))
    });
}

fn complex(c: &mut Criterion) {
    let value = Complex::new(1., 2.);
    let divisor = Complex::new(2., -1.);
    c.bench_function("Complex/new", |b| {
        b.iter(|| Complex::new(black_box(1.), black_box(2.)))
    });
    c.bench_function("Complex/conjugate", |b| {
        b.iter(|| black_box(value).conjugate())
    });
    c.bench_function("Complex/magnitude", |b| {
        b.iter(|| black_box(value).magnitude())
    });
    c.bench_function("Complex/argument", |b| {
        b.iter(|| black_box(value).argument())
    });
    c.bench_function("Complex/try_div", |b| {
        b.iter(|| black_box(value).try_div(black_box(divisor)))
    });
}

fn fraction(c: &mut Criterion) {
    let value = Fraction::try_new(3, 5).unwrap();
    let other = Fraction::try_new(2, 3).unwrap();
    c.bench_function("Fraction/try_new", |b| {
        b.iter(|| Fraction::try_new(black_box(-6), black_box(-10)))
    });
    c.bench_function("Fraction/terms", |b| b.iter(|| black_box(value).terms()));
    c.bench_function("Fraction/checked_add", |b| {
        b.iter(|| black_box(value).checked_add(black_box(other)))
    });
    c.bench_function("Fraction/checked_sub", |b| {
        b.iter(|| black_box(value).checked_sub(black_box(other)))
    });
    c.bench_function("Fraction/checked_mul", |b| {
        b.iter(|| black_box(value).checked_mul(black_box(other)))
    });
    c.bench_function("Fraction/checked_div", |b| {
        b.iter(|| black_box(value).checked_div(black_box(other)))
    });
}

fn interval(c: &mut Criterion) {
    let value = Interval::try_new(0., 2.).unwrap();
    let other = Interval::try_new(1., 3.).unwrap();
    c.bench_function("Interval/try_new", |b| {
        b.iter(|| Interval::try_new(black_box(0.), black_box(2.)))
    });
    c.bench_function("Interval/bounds", |b| b.iter(|| black_box(value).bounds()));
    c.bench_function("Interval/contains", |b| {
        b.iter(|| black_box(value).contains(black_box(0.5)))
    });
    c.bench_function("Interval/intersection", |b| {
        b.iter(|| black_box(value).intersection(black_box(other)))
    });
    c.bench_function("Interval/clamp", |b| {
        b.iter(|| black_box(value).clamp(black_box(-0.5)))
    });
}

fn unit_interval(c: &mut Criterion) {
    let value = UnitInterval::try_new(0.4).unwrap();
    c.bench_function("UnitInterval/try_new", |b| {
        b.iter(|| UnitInterval::try_new(black_box(0.5)))
    });
    c.bench_function("UnitInterval/saturate", |b| {
        b.iter(|| UnitInterval::saturate(black_box(1.5)))
    });
    c.bench_function("UnitInterval/get", |b| b.iter(|| black_box(value).get()));
}

fn approx_eq(c: &mut Criterion) {
    let value = 1.0_f32;
    let adjacent = value.next_up();
    c.bench_function("ApproxEq/relative_eq", |b| {
        b.iter(|| black_box(value).relative_eq(black_box(2.), black_box(0.), black_box(0.5)))
    });
    c.bench_function("ApproxEq/ulps_eq", |b| {
        b.iter(|| black_box(value).ulps_eq(black_box(adjacent), black_box(1)))
    });
    c.bench_function("ApproxEq/approx_eq", |b| {
        b.iter(|| black_box(value).approx_eq(black_box(adjacent)))
    });
    c.bench_function("ApproxEq/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(1.125), black_box(0.125)))
    });
}
