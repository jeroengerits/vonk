use criterion::Criterion;
use std::hint::black_box;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    axis_angle(c);
    degrees(c);
    dual_quaternion(c);
    euler_angles(c);
    quaternion(c);
    radians(c);
    rotation2(c);
    turns(c);
    unit_quaternion(c);
}

fn axis_angle(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let value = AxisAngle::try_new(Vector3::Z, Radians::new(0.5)).unwrap();
    let input2 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    c.bench_function("AxisAngle/try_new", |b| {
        b.iter(|| AxisAngle::try_new(black_box(Vector3::Y), black_box(input0)))
    });
    c.bench_function("AxisAngle/axis", |b| b.iter(|| black_box(value).axis()));
    c.bench_function("AxisAngle/angle", |b| b.iter(|| black_box(value).angle()));
    c.bench_function("AxisAngle/from_rotation", |b| {
        b.iter(|| AxisAngle::from_rotation(black_box(input2)))
    });
    c.bench_function("AxisAngle/to_rotation", |b| {
        b.iter(|| black_box(value).to_rotation())
    });
}

fn degrees(c: &mut Criterion) {
    let other = Degrees::new(315.);
    let value = Degrees::new(45.);
    c.bench_function("Degrees/new", |b| b.iter(|| Degrees::new(black_box(0.5))));
    c.bench_function("Degrees/to_degrees", |b| {
        b.iter(|| black_box(value).to_degrees())
    });
    c.bench_function("Degrees/to_radians", |b| {
        b.iter(|| black_box(value).to_radians())
    });
    c.bench_function("Degrees/normalize_angle", |b| {
        b.iter(|| black_box(other).normalize_angle())
    });
    c.bench_function("Degrees/shortest_angle_delta", |b| {
        b.iter(|| black_box(value).shortest_angle_delta(black_box(other)))
    });
    c.bench_function("Degrees/lerp_angle", |b| {
        b.iter(|| black_box(value).lerp_angle(black_box(other), black_box(0.5)))
    });
}

fn dual_quaternion(c: &mut Criterion) {
    let input0 = Quaternion::new(0., 1., 0., 0.);
    let pose = Isometry3::new(Vector3::Y * 2., UnitQuaternion::IDENTITY);
    let value = DualQuaternion::try_from_isometry(pose).unwrap();
    let turn = DualQuaternion::try_from_isometry(Isometry3::new(
        Vector3::X,
        UnitQuaternion::from_rotation_z(Radians::new(PI / 2.)),
    ))
    .unwrap();
    c.bench_function("DualQuaternion/try_new", |b| {
        b.iter(|| DualQuaternion::try_new(black_box(Quaternion::IDENTITY), black_box(input0)))
    });
    c.bench_function("DualQuaternion/try_from_isometry", |b| {
        b.iter(|| DualQuaternion::try_from_isometry(black_box(pose)))
    });
    c.bench_function("DualQuaternion/real", |b| {
        b.iter(|| black_box(value).real())
    });
    c.bench_function("DualQuaternion/dual", |b| {
        b.iter(|| black_box(value).dual())
    });
    c.bench_function("DualQuaternion/to_isometry", |b| {
        b.iter(|| black_box(value).to_isometry())
    });
    c.bench_function("DualQuaternion/try_compose", |b| {
        b.iter(|| black_box(turn).try_compose(black_box(value)))
    });
    c.bench_function("DualQuaternion/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
}

fn euler_angles(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let middle = Radians::new(-0.3);
    let last = Radians::new(0.2);
    let value = EulerAngles::try_new(EulerOrder::XYZ, input0, middle, last).unwrap();
    let matrix = value.to_matrix3();
    let input2 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    c.bench_function("EulerAngles/try_new", |b| {
        b.iter(|| {
            EulerAngles::try_new(
                black_box(EulerOrder::XYZ),
                black_box(input0),
                black_box(middle),
                black_box(last),
            )
        })
    });
    c.bench_function("EulerAngles/order", |b| b.iter(|| black_box(value).order()));
    c.bench_function("EulerAngles/angles", |b| {
        b.iter(|| black_box(value).angles())
    });
    c.bench_function("EulerAngles/to_rotation", |b| {
        b.iter(|| black_box(value).to_rotation())
    });
    c.bench_function("EulerAngles/to_matrix3", |b| {
        b.iter(|| black_box(value).to_matrix3())
    });
    c.bench_function("EulerAngles/from_rotation", |b| {
        b.iter(|| EulerAngles::from_rotation(black_box(EulerOrder::XYZ), black_box(input2)))
    });
    c.bench_function("EulerAngles/try_from_matrix3", |b| {
        b.iter(|| EulerAngles::try_from_matrix3(black_box(EulerOrder::XYZ), black_box(matrix)))
    });
}

fn quaternion(c: &mut Criterion) {
    let input0 = [1_f32, 2., -2., 4.];
    let value = Quaternion::from_array(input0);
    let other = Quaternion::new(2., -1., 3., 1.);
    c.bench_function("Quaternion/new", |b| {
        b.iter(|| Quaternion::new(black_box(1.), black_box(2.), black_box(-2.), black_box(4.)))
    });
    c.bench_function("Quaternion/from_array", |b| {
        b.iter(|| Quaternion::from_array(black_box(input0)))
    });
    c.bench_function("Quaternion/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Quaternion/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(other), black_box(0.001)))
    });
    c.bench_function("Quaternion/conjugate", |b| {
        b.iter(|| black_box(value).conjugate())
    });
    c.bench_function("Quaternion/dot", |b| {
        b.iter(|| black_box(value).dot(black_box(other)))
    });
    c.bench_function("Quaternion/length_squared", |b| {
        b.iter(|| black_box(value).length_squared())
    });
    c.bench_function("Quaternion/length", |b| {
        b.iter(|| black_box(value).length())
    });
    c.bench_function("Quaternion/try_normalize", |b| {
        b.iter(|| black_box(value).try_normalize())
    });
    c.bench_function("Quaternion/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn radians(c: &mut Criterion) {
    let other = Radians::new(5.5);
    let value = Radians::new(0.5);
    c.bench_function("Radians/normalize_angle", |b| {
        b.iter(|| black_box(other).normalize_angle())
    });
    c.bench_function("Radians/shortest_angle_delta", |b| {
        b.iter(|| black_box(value).shortest_angle_delta(black_box(other)))
    });
    c.bench_function("Radians/lerp_angle", |b| {
        b.iter(|| black_box(value).lerp_angle(black_box(other), black_box(0.5)))
    });
    c.bench_function("Radians/new", |b| b.iter(|| Radians::new(black_box(0.5))));
    c.bench_function("Radians/from_degrees", |b| {
        b.iter(|| Radians::from_degrees(black_box(0.5)))
    });
    c.bench_function("Radians/to_radians", |b| {
        b.iter(|| black_box(value).to_radians())
    });
    c.bench_function("Radians/to_degrees", |b| {
        b.iter(|| black_box(value).to_degrees())
    });
    c.bench_function("Radians/sin_cos", |b| b.iter(|| black_box(value).sin_cos()));
}

fn rotation2(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let other = Rotation2::try_new(Radians::new(1.2)).unwrap();
    let value = Rotation2::try_new(Radians::new(0.3)).unwrap();
    let matrix = value.to_matrix2();
    let input2 = Vector2::new(1.25, 2.5);
    c.bench_function("Rotation2/try_new", |b| {
        b.iter(|| Rotation2::try_new(black_box(input0)))
    });
    c.bench_function("Rotation2/angle", |b| b.iter(|| black_box(value).angle()));
    c.bench_function("Rotation2/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("Rotation2/to_matrix2", |b| {
        b.iter(|| black_box(value).to_matrix2())
    });
    c.bench_function("Rotation2/try_from_matrix2", |b| {
        b.iter(|| Rotation2::try_from_matrix2(black_box(matrix)))
    });
    c.bench_function("Rotation2/rotation_between", |b| {
        b.iter(|| Rotation2::rotation_between(black_box(input2), black_box(Vector2::Y)))
    });
    c.bench_function("Rotation2/slerp", |b| {
        b.iter(|| black_box(value).slerp(black_box(other), black_box(0.5)))
    });
    c.bench_function("Rotation2/rotate_towards", |b| {
        b.iter(|| black_box(value).rotate_towards(black_box(other), black_box(input0)))
    });
}

fn turns(c: &mut Criterion) {
    let other = Turns::new(0.875);
    let value = Turns::new(0.25);
    c.bench_function("Turns/new", |b| b.iter(|| Turns::new(black_box(0.5))));
    c.bench_function("Turns/to_turns", |b| b.iter(|| black_box(value).to_turns()));
    c.bench_function("Turns/normalize_angle", |b| {
        b.iter(|| black_box(other).normalize_angle())
    });
    c.bench_function("Turns/shortest_angle_delta", |b| {
        b.iter(|| black_box(value).shortest_angle_delta(black_box(other)))
    });
    c.bench_function("Turns/lerp_angle", |b| {
        b.iter(|| black_box(value).lerp_angle(black_box(other), black_box(0.5)))
    });
}

fn unit_quaternion(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let value = UnitQuaternion::from_rotation_x(Radians::new(0.5));
    let matrix = value.to_matrix3();
    let input2 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    let input3 = Vector3::new(1.25, 2.5, 3.75);
    c.bench_function("UnitQuaternion/look_at", |b| {
        b.iter(|| UnitQuaternion::look_at(black_box(Vector3::Z), black_box(Vector3::Y)))
    });
    c.bench_function("UnitQuaternion/try_from_axis_angle", |b| {
        b.iter(|| UnitQuaternion::try_from_axis_angle(black_box(Vector3::Y), black_box(input0)))
    });
    c.bench_function("UnitQuaternion/from_rotation_x", |b| {
        b.iter(|| UnitQuaternion::from_rotation_x(black_box(input0)))
    });
    c.bench_function("UnitQuaternion/from_rotation_y", |b| {
        b.iter(|| UnitQuaternion::from_rotation_y(black_box(input0)))
    });
    c.bench_function("UnitQuaternion/from_rotation_z", |b| {
        b.iter(|| UnitQuaternion::from_rotation_z(black_box(input0)))
    });
    c.bench_function("UnitQuaternion/to_quaternion", |b| {
        b.iter(|| black_box(value).to_quaternion())
    });
    c.bench_function("UnitQuaternion/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("UnitQuaternion/to_matrix3", |b| {
        b.iter(|| black_box(value).to_matrix3())
    });
    c.bench_function("UnitQuaternion/try_from_matrix3", |b| {
        b.iter(|| UnitQuaternion::try_from_matrix3(black_box(matrix)))
    });
    c.bench_function("UnitQuaternion/rotation_eq", |b| {
        b.iter(|| black_box(value).rotation_eq(black_box(input2), black_box(0.001)))
    });
    c.bench_function("UnitQuaternion/nlerp", |b| {
        b.iter(|| black_box(value).nlerp(black_box(input2), black_box(0.5)))
    });
    c.bench_function("UnitQuaternion/slerp", |b| {
        b.iter(|| black_box(value).slerp(black_box(input2), black_box(0.25)))
    });
    c.bench_function("UnitQuaternion/rotation_between", |b| {
        b.iter(|| UnitQuaternion::rotation_between(black_box(input3), black_box(Vector3::Y)))
    });
    c.bench_function("UnitQuaternion/rotate_towards", |b| {
        b.iter(|| black_box(value).rotate_towards(black_box(input2), black_box(input0)))
    });
}
