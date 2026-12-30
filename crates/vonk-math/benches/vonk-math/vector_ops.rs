use criterion::Criterion;
use std::hint::black_box;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    unit(c);
    vector2(c);
    vector3(c);
    vector4(c);
}

fn unit(c: &mut Criterion) {
    let value = UnitVector4::try_new(Vector4::W).unwrap();
    let input1 = Vector4::new(1.25, 2.5, 3.75, 4.5);
    c.bench_function("Unit/into_inner", |b| {
        b.iter(|| black_box(value).into_inner())
    });
    c.bench_function("Unit/try_new/2d", |b| {
        b.iter(|| UnitVector2::try_new(black_box(Vector2::ONE)))
    });
    c.bench_function("Unit/try_new/3d", |b| {
        b.iter(|| UnitVector3::try_new(black_box(Vector3::ONE)))
    });
    c.bench_function("Unit/try_new/4d", |b| {
        b.iter(|| UnitVector4::try_new(black_box(input1)))
    });
}

fn vector2(c: &mut Criterion) {
    let value = Vector2::new(1.25, 2.5);
    let input1 = Radians::new(0.5);
    let input2 = 0.5_f32.sin_cos();
    let input3 = value.to_array();
    let input4 = [Vector2::X, Vector2::X + Vector2::Y];
    let divisor = Vector2::splat(2.);
    c.bench_function("Vector2/new", |b| {
        b.iter(|| Vector2::new(black_box(1.25), black_box(2.5)))
    });
    c.bench_function("Vector2/perp", |b| b.iter(|| black_box(value).perp()));
    c.bench_function("Vector2/perp_dot", |b| {
        b.iter(|| black_box(value).perp_dot(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/rotate_angle", |b| {
        b.iter(|| black_box(value).rotate_angle(black_box(input1)))
    });
    c.bench_function("Vector2/rotate_sin_cos", |b| {
        b.iter(|| black_box(value).rotate_sin_cos(black_box(input2)))
    });
    c.bench_function("Vector2/extend", |b| {
        b.iter(|| black_box(value).extend(black_box(0.5)))
    });
    c.bench_function("Vector2/splat", |b| {
        b.iter(|| Vector2::splat(black_box(0.5)))
    });
    c.bench_function("Vector2/from_array", |b| {
        b.iter(|| Vector2::from_array(black_box(input3)))
    });
    c.bench_function("Vector2/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Vector2/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Vector2/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Vector2/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(Vector2::Y), black_box(0.001)))
    });
    c.bench_function("Vector2/abs", |b| b.iter(|| black_box(value).abs()));
    c.bench_function("Vector2/min", |b| {
        b.iter(|| black_box(value).min(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/max", |b| {
        b.iter(|| black_box(value).max(black_box(Vector2::Y)))
    });
    let upper = Vector2::splat(2.);
    c.bench_function("Vector2/clamp", |b| {
        b.iter(|| black_box(value).clamp(black_box(Vector2::ZERO), black_box(upper)))
    });
    c.bench_function("Vector2/component_mul", |b| {
        b.iter(|| black_box(value).component_mul(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/component_div", |b| {
        b.iter(|| black_box(value).component_div(black_box(divisor)))
    });
    c.bench_function("Vector2/floor", |b| b.iter(|| black_box(value).floor()));
    c.bench_function("Vector2/ceil", |b| b.iter(|| black_box(value).ceil()));
    c.bench_function("Vector2/round", |b| b.iter(|| black_box(value).round()));
    c.bench_function("Vector2/fract", |b| b.iter(|| black_box(value).fract()));
    c.bench_function("Vector2/recip", |b| b.iter(|| black_box(value).recip()));
    c.bench_function("Vector2/rsqrt", |b| b.iter(|| black_box(value).rsqrt()));
    c.bench_function("Vector2/is_near_zero", |b| {
        b.iter(|| black_box(value).is_near_zero(black_box(0.001)))
    });
    c.bench_function("Vector2/reject", |b| {
        b.iter(|| black_box(value).reject(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/angle_between", |b| {
        b.iter(|| black_box(value).angle_between(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/nlerp", |b| {
        b.iter(|| black_box(value).nlerp(black_box(Vector2::Y), black_box(0.5)))
    });
    c.bench_function("Vector2/slerp", |b| {
        b.iter(|| black_box(value).slerp(black_box(Vector2::Y), black_box(0.25)))
    });
    c.bench_function("Vector2/orthogonal", |b| {
        b.iter(|| black_box(value).orthogonal())
    });
    c.bench_function("Vector2/orthonormalize", |b| {
        b.iter(|| black_box(value).orthonormalize(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/gram_schmidt", |b| {
        b.iter(|| Vector2::gram_schmidt(black_box(input4)))
    });
    c.bench_function("Vector2/length_squared", |b| {
        b.iter(|| black_box(value).length_squared())
    });
    c.bench_function("Vector2/length", |b| b.iter(|| black_box(value).length()));
    c.bench_function("Vector2/distance_squared", |b| {
        b.iter(|| black_box(value).distance_squared(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/distance", |b| {
        b.iter(|| black_box(value).distance(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/normalize", |b| {
        b.iter(|| black_box(value).normalize())
    });
    c.bench_function("Vector2/normalize_or_zero", |b| {
        b.iter(|| black_box(value).normalize_or_zero())
    });
    c.bench_function("Vector2/lerp", |b| {
        b.iter(|| black_box(value).lerp(black_box(Vector2::Y), black_box(0.5)))
    });
    c.bench_function("Vector2/project_onto", |b| {
        b.iter(|| black_box(value).project_onto(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/project_onto_unit", |b| {
        b.iter(|| black_box(value).project_onto_unit(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/reflect", |b| {
        b.iter(|| black_box(value).reflect(black_box(Vector2::Y)))
    });
    c.bench_function("Vector2/reflect_unit", |b| {
        b.iter(|| black_box(value).reflect_unit(black_box(Vector2::Y)))
    });
}

fn vector3(c: &mut Criterion) {
    let value = Vector3::new(1.25, 2.5, 3.75);
    let input1 = [1_f64, 2., 3.];
    let input2 = [3_f64, 2., 1.];
    let input3 = value.to_array();
    let input4 = [Vector3::X, Vector3::X + Vector3::Y];
    let divisor = Vector3::splat(2.);
    let input5 = [Vector3::Y; 256];
    c.bench_function("Vector3/refract", |b| {
        b.iter(|| black_box(value).refract(black_box(-Vector3::Y), black_box(0.5)))
    });
    c.bench_function("Vector3/new", |b| {
        b.iter(|| Vector3::new(black_box(1.25), black_box(2.5), black_box(3.75)))
    });
    c.bench_function("Vector3/cross", |b| {
        b.iter(|| black_box(value).cross(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/cross_f64", |b| {
        b.iter(|| Vector3::cross_f64(black_box(input1), black_box(input2)))
    });
    c.bench_function("Vector3/extend", |b| {
        b.iter(|| black_box(value).extend(black_box(0.5)))
    });
    c.bench_function("Vector3/truncate", |b| {
        b.iter(|| black_box(value).truncate())
    });
    c.bench_function("Vector3/splat", |b| {
        b.iter(|| Vector3::splat(black_box(0.5)))
    });
    c.bench_function("Vector3/from_array", |b| {
        b.iter(|| Vector3::from_array(black_box(input3)))
    });
    c.bench_function("Vector3/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Vector3/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Vector3/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Vector3/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(Vector3::Y), black_box(0.001)))
    });
    c.bench_function("Vector3/abs", |b| b.iter(|| black_box(value).abs()));
    c.bench_function("Vector3/min", |b| {
        b.iter(|| black_box(value).min(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/max", |b| {
        b.iter(|| black_box(value).max(black_box(Vector3::Y)))
    });
    let upper = Vector3::splat(2.);
    c.bench_function("Vector3/clamp", |b| {
        b.iter(|| black_box(value).clamp(black_box(Vector3::ZERO), black_box(upper)))
    });
    c.bench_function("Vector3/component_mul", |b| {
        b.iter(|| black_box(value).component_mul(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/component_div", |b| {
        b.iter(|| black_box(value).component_div(black_box(divisor)))
    });
    c.bench_function("Vector3/floor", |b| b.iter(|| black_box(value).floor()));
    c.bench_function("Vector3/ceil", |b| b.iter(|| black_box(value).ceil()));
    c.bench_function("Vector3/round", |b| b.iter(|| black_box(value).round()));
    c.bench_function("Vector3/fract", |b| b.iter(|| black_box(value).fract()));
    c.bench_function("Vector3/recip", |b| b.iter(|| black_box(value).recip()));
    c.bench_function("Vector3/rsqrt", |b| b.iter(|| black_box(value).rsqrt()));
    c.bench_function("Vector3/is_near_zero", |b| {
        b.iter(|| black_box(value).is_near_zero(black_box(0.001)))
    });
    c.bench_function("Vector3/reject", |b| {
        b.iter(|| black_box(value).reject(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/angle_between", |b| {
        b.iter(|| black_box(value).angle_between(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/nlerp", |b| {
        b.iter(|| black_box(value).nlerp(black_box(Vector3::Y), black_box(0.5)))
    });
    c.bench_function("Vector3/slerp", |b| {
        b.iter(|| black_box(value).slerp(black_box(Vector3::Y), black_box(0.25)))
    });
    c.bench_function("Vector3/orthogonal", |b| {
        b.iter(|| black_box(value).orthogonal())
    });
    c.bench_function("Vector3/orthonormalize", |b| {
        b.iter(|| black_box(value).orthonormalize(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/gram_schmidt", |b| {
        b.iter(|| Vector3::gram_schmidt(black_box(input4)))
    });
    c.bench_function("Vector3/dot", |b| {
        b.iter(|| black_box(value).dot(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/length_squared", |b| {
        b.iter(|| black_box(value).length_squared())
    });
    c.bench_function("Vector3/length", |b| b.iter(|| black_box(value).length()));
    c.bench_function("Vector3/distance_squared", |b| {
        b.iter(|| black_box(value).distance_squared(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/distance", |b| {
        b.iter(|| black_box(value).distance(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/try_normalize", |b| {
        b.iter(|| black_box(value).try_normalize())
    });
    c.bench_function("Vector3/normalize", |b| {
        b.iter(|| black_box(value).normalize())
    });
    c.bench_function("Vector3/normalize_or_zero", |b| {
        b.iter(|| black_box(value).normalize_or_zero())
    });
    c.bench_function("Vector3/normalize_or_zero_batch/256", |b| {
        b.iter_batched_ref(
            || [value; 256],
            |items| Vector3::normalize_or_zero_batch(items),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Vector3/add_scaled_batch/256", |b| {
        b.iter_batched_ref(
            || [Vector3::X; 256],
            |items| Vector3::add_scaled_batch(items, &input5, 0.25),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Vector3/lerp", |b| {
        b.iter(|| black_box(value).lerp(black_box(Vector3::Y), black_box(0.5)))
    });
    c.bench_function("Vector3/project_onto", |b| {
        b.iter(|| black_box(value).project_onto(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/project_onto_unit", |b| {
        b.iter(|| black_box(value).project_onto_unit(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/reflect", |b| {
        b.iter(|| black_box(value).reflect(black_box(Vector3::Y)))
    });
    c.bench_function("Vector3/reflect_unit", |b| {
        b.iter(|| black_box(value).reflect_unit(black_box(Vector3::Y)))
    });
}

fn vector4(c: &mut Criterion) {
    let value = Vector4::new(1.25, 2.5, 3.75, 4.5);
    let input1 = value.to_array();
    let input2 = [Vector4::X, Vector4::X + Vector4::Y];
    let divisor = Vector4::splat(2.);
    let input3 = [Vector4::Y; 256];
    c.bench_function("Vector4/new", |b| {
        b.iter(|| {
            Vector4::new(
                black_box(1.25),
                black_box(2.5),
                black_box(3.75),
                black_box(4.5),
            )
        })
    });
    c.bench_function("Vector4/truncate", |b| {
        b.iter(|| black_box(value).truncate())
    });
    c.bench_function("Vector4/splat", |b| {
        b.iter(|| Vector4::splat(black_box(0.5)))
    });
    c.bench_function("Vector4/from_array", |b| {
        b.iter(|| Vector4::from_array(black_box(input1)))
    });
    c.bench_function("Vector4/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Vector4/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Vector4/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Vector4/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(Vector4::Y), black_box(0.001)))
    });
    c.bench_function("Vector4/abs", |b| b.iter(|| black_box(value).abs()));
    c.bench_function("Vector4/min", |b| {
        b.iter(|| black_box(value).min(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/max", |b| {
        b.iter(|| black_box(value).max(black_box(Vector4::Y)))
    });
    let upper = Vector4::splat(2.);
    c.bench_function("Vector4/clamp", |b| {
        b.iter(|| black_box(value).clamp(black_box(Vector4::ZERO), black_box(upper)))
    });
    c.bench_function("Vector4/component_mul", |b| {
        b.iter(|| black_box(value).component_mul(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/component_div", |b| {
        b.iter(|| black_box(value).component_div(black_box(divisor)))
    });
    c.bench_function("Vector4/floor", |b| b.iter(|| black_box(value).floor()));
    c.bench_function("Vector4/ceil", |b| b.iter(|| black_box(value).ceil()));
    c.bench_function("Vector4/round", |b| b.iter(|| black_box(value).round()));
    c.bench_function("Vector4/fract", |b| b.iter(|| black_box(value).fract()));
    c.bench_function("Vector4/recip", |b| b.iter(|| black_box(value).recip()));
    c.bench_function("Vector4/rsqrt", |b| b.iter(|| black_box(value).rsqrt()));
    c.bench_function("Vector4/is_near_zero", |b| {
        b.iter(|| black_box(value).is_near_zero(black_box(0.001)))
    });
    c.bench_function("Vector4/reject", |b| {
        b.iter(|| black_box(value).reject(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/angle_between", |b| {
        b.iter(|| black_box(value).angle_between(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/nlerp", |b| {
        b.iter(|| black_box(value).nlerp(black_box(Vector4::Y), black_box(0.5)))
    });
    c.bench_function("Vector4/slerp", |b| {
        b.iter(|| black_box(value).slerp(black_box(Vector4::Y), black_box(0.25)))
    });
    c.bench_function("Vector4/orthogonal", |b| {
        b.iter(|| black_box(value).orthogonal())
    });
    c.bench_function("Vector4/orthonormalize", |b| {
        b.iter(|| black_box(value).orthonormalize(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/gram_schmidt", |b| {
        b.iter(|| Vector4::gram_schmidt(black_box(input2)))
    });
    c.bench_function("Vector4/dot", |b| {
        b.iter(|| black_box(value).dot(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/length_squared", |b| {
        b.iter(|| black_box(value).length_squared())
    });
    c.bench_function("Vector4/length", |b| b.iter(|| black_box(value).length()));
    c.bench_function("Vector4/distance_squared", |b| {
        b.iter(|| black_box(value).distance_squared(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/distance", |b| {
        b.iter(|| black_box(value).distance(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/try_normalize", |b| {
        b.iter(|| black_box(value).try_normalize())
    });
    c.bench_function("Vector4/normalize", |b| {
        b.iter(|| black_box(value).normalize())
    });
    c.bench_function("Vector4/normalize_or_zero", |b| {
        b.iter(|| black_box(value).normalize_or_zero())
    });
    c.bench_function("Vector4/normalize_or_zero_batch/256", |b| {
        b.iter_batched_ref(
            || [value; 256],
            |items| Vector4::normalize_or_zero_batch(items),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Vector4/add_scaled_batch/256", |b| {
        b.iter_batched_ref(
            || [Vector4::X; 256],
            |items| Vector4::add_scaled_batch(items, &input3, 0.25),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Vector4/lerp", |b| {
        b.iter(|| black_box(value).lerp(black_box(Vector4::Y), black_box(0.5)))
    });
    c.bench_function("Vector4/project_onto", |b| {
        b.iter(|| black_box(value).project_onto(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/project_onto_unit", |b| {
        b.iter(|| black_box(value).project_onto_unit(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/reflect", |b| {
        b.iter(|| black_box(value).reflect(black_box(Vector4::Y)))
    });
    c.bench_function("Vector4/reflect_unit", |b| {
        b.iter(|| black_box(value).reflect_unit(black_box(Vector4::Y)))
    });
}
