//! Angle arithmetic, quaternion products and unit rotations.
//!
//! Zero quaternions exercise rejection in normalization and inversion.
//! Keep those timings separate from operations on valid rotations.
//!
//! Unit rotation application assumes validation has already succeeded. Include
//! construction separately when starting from raw quaternion components.

use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Quaternion, Radians, UnitQuaternion, Vector3};

/// Measures rotation construction, composition and application on prepared values.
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

    let array = [0.5, 2.0, -1.0, 3.0];
    let [x, y, z, w] = array;
    let first = Quaternion::from_array(array);
    let second = Quaternion::new(3.0, 1.0, 2.0, -1.0);
    let a = || black_box(first);
    let b = || black_box(second);
    let mut group = c.benchmark_group("Quaternion");
    value_cases!(group, Quaternion, a);
    arithmetic_cases!(group, a, b, scale);
    bench!(
        group,
        "new",
        Quaternion::new(black_box(x), black_box(y), black_box(z), black_box(w))
    );
    bench!(
        group,
        "from_array",
        Quaternion::from_array(black_box(array))
    );
    bench!(group, "to_array", a().to_array());
    bench!(group, "abs_diff_eq", a().abs_diff_eq(a(), black_box(1e-6)));
    bench!(
        group,
        "abs_diff_eq",
        "mismatch",
        a().abs_diff_eq(b(), black_box(1e-6))
    );
    bench!(group, "conjugate", a().conjugate());
    bench!(group, "dot", a().dot(b()));
    bench!(group, "length", a().length());
    bench!(group, "length_squared", a().length_squared());
    bench!(group, "mul_quaternion", a() * b());
    bench!(group, "try_normalize", a().try_normalize());
    bench!(
        group,
        "try_normalize",
        "zero",
        black_box(Quaternion::ZERO).try_normalize()
    );
    bench!(group, "try_inverse", a().try_inverse());
    bench!(
        group,
        "try_inverse",
        "zero",
        black_box(Quaternion::ZERO).try_inverse()
    );
    group.finish();

    let axis = Vector3::new(3.25, -4.5, 7.0);
    let rotation = UnitQuaternion::try_from_axis_angle(axis, angle).expect("finite nonzero axis");
    let next = UnitQuaternion::from_rotation_y(other);
    let a = || black_box(rotation);
    let mut group = c.benchmark_group("UnitQuaternion");
    value_cases!(group, UnitQuaternion, a);
    bench!(
        group,
        "try_from_axis_angle",
        UnitQuaternion::try_from_axis_angle(black_box(axis), black_box(angle))
    );
    bench!(
        group,
        "try_from_axis_angle",
        "zero_axis",
        UnitQuaternion::try_from_axis_angle(black_box(Vector3::ZERO), black_box(angle))
    );
    bench!(
        group,
        "from_rotation_x",
        UnitQuaternion::from_rotation_x(black_box(angle))
    );
    bench!(
        group,
        "from_rotation_y",
        UnitQuaternion::from_rotation_y(black_box(angle))
    );
    bench!(
        group,
        "from_rotation_z",
        UnitQuaternion::from_rotation_z(black_box(angle))
    );
    bench!(group, "to_quaternion", a().to_quaternion());
    bench!(group, "to_matrix3", a().to_matrix3());
    bench!(group, "inverse", a().inverse());
    bench!(group, "mul_unit_quaternion", a() * black_box(next));
    bench!(
        group,
        "mul_vector",
        a() * black_box(Vector3::new(-2.0, 1.5, 0.75))
    );
}
