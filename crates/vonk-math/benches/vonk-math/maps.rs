use criterion::Criterion;
use std::hint::black_box;
use vonk_math::*;

pub fn bench(c: &mut Criterion) {
    affine2(c);
    affine3(c);
    isometry2(c);
    isometry3(c);
    normal2(c);
    normal3(c);
    orthonormal_basis2(c);
    orthonormal_basis3(c);
    projection3(c);
    scale2(c);
    scale3(c);
    shear2(c);
    shear3(c);
    similarity2(c);
    similarity3(c);
    transform2(c);
    transform3(c);
    translation2(c);
    translation3(c);
}

fn affine2(c: &mut Criterion) {
    let value = super::samples::planar().to_affine();
    let next = Affine2::new(Matrix2::IDENTITY * 2., Vector2::Y);
    let input1 = Vector2::new(1.25, 2.5);
    let input2 = Matrix2::from_diagonal(Vector2::new(2., 3.));
    let input3 = Normal2::try_new(Vector2::ONE).unwrap();
    let input4 = Point2::from_vector(Vector2::X);
    let input5 = Radians::new(0.5);
    c.bench_function("Affine2/to_matrix3", |b| {
        b.iter(|| black_box(value).to_matrix3())
    });
    c.bench_function("Affine2/transform_point2", |b| {
        b.iter(|| black_box(value).transform_point2(black_box(input1)))
    });
    c.bench_function("Affine2/new", |b| {
        b.iter(|| Affine2::new(black_box(input2), black_box(Vector2::X)))
    });
    c.bench_function("Affine2/transform_vector2", |b| {
        b.iter(|| black_box(value).transform_vector2(black_box(input1)))
    });
    c.bench_function("Affine2/try_transform_normal", |b| {
        b.iter(|| black_box(value).try_transform_normal(black_box(input3)))
    });
    c.bench_function("Affine2/transform_point", |b| {
        b.iter(|| black_box(value).transform_point(black_box(input4)))
    });
    c.bench_function("Affine2/transform_vector", |b| {
        b.iter(|| black_box(value).transform_vector(black_box(input1)))
    });
    c.bench_function("Affine2/transform_normal", |b| {
        b.iter(|| black_box(value).transform_normal(black_box(input3)))
    });
    c.bench_function("Affine2/then", |b| {
        b.iter(|| black_box(value).then(black_box(next)))
    });
    c.bench_function("Affine2/then_translate", |b| {
        b.iter(|| black_box(value).then_translate(black_box(input1)))
    });
    c.bench_function("Affine2/pre_translate", |b| {
        b.iter(|| black_box(value).pre_translate(black_box(input1)))
    });
    c.bench_function("Affine2/then_rotate", |b| {
        b.iter(|| black_box(value).then_rotate(black_box(input5)))
    });
    c.bench_function("Affine2/pre_rotate", |b| {
        b.iter(|| black_box(value).pre_rotate(black_box(input5)))
    });
    c.bench_function("Affine2/then_scale", |b| {
        b.iter(|| black_box(value).then_scale(black_box(input1)))
    });
    c.bench_function("Affine2/pre_scale", |b| {
        b.iter(|| black_box(value).pre_scale(black_box(input1)))
    });
}

fn affine3(c: &mut Criterion) {
    let value = super::samples::spatial().to_affine();
    let next = Affine3::new(Matrix3::IDENTITY * 2., Vector3::Y);
    let input1 = Vector3::new(1.25, 2.5, 3.75);
    let input2 = Matrix3::from_diagonal(Vector3::new(2., 3., 4.));
    let input3 = Normal3::try_new(Vector3::X + Vector3::Y).unwrap();
    let input4 = Point3::from_vector(Vector3::X);
    let input5 = UnitQuaternion::from_rotation_z(Radians::new(0.5));
    c.bench_function("Affine3/to_matrix4", |b| {
        b.iter(|| black_box(value).to_matrix4())
    });
    c.bench_function("Affine3/transform_point3", |b| {
        b.iter(|| black_box(value).transform_point3(black_box(input1)))
    });
    c.bench_function("Affine3/new", |b| {
        b.iter(|| Affine3::new(black_box(input2), black_box(Vector3::X)))
    });
    c.bench_function("Affine3/transform_vector3", |b| {
        b.iter(|| black_box(value).transform_vector3(black_box(input1)))
    });
    c.bench_function("Affine3/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
    c.bench_function("Affine3/try_transform_normal", |b| {
        b.iter(|| black_box(value).try_transform_normal(black_box(input3)))
    });
    c.bench_function("Affine3/transform_point", |b| {
        b.iter(|| black_box(value).transform_point(black_box(input4)))
    });
    c.bench_function("Affine3/transform_vector", |b| {
        b.iter(|| black_box(value).transform_vector(black_box(input1)))
    });
    c.bench_function("Affine3/transform_normal", |b| {
        b.iter(|| black_box(value).transform_normal(black_box(input3)))
    });
    c.bench_function("Affine3/then", |b| {
        b.iter(|| black_box(value).then(black_box(next)))
    });
    c.bench_function("Affine3/then_translate", |b| {
        b.iter(|| black_box(value).then_translate(black_box(input1)))
    });
    c.bench_function("Affine3/pre_translate", |b| {
        b.iter(|| black_box(value).pre_translate(black_box(input1)))
    });
    c.bench_function("Affine3/then_rotate", |b| {
        b.iter(|| black_box(value).then_rotate(black_box(input5)))
    });
    c.bench_function("Affine3/pre_rotate", |b| {
        b.iter(|| black_box(value).pre_rotate(black_box(input5)))
    });
    c.bench_function("Affine3/then_scale", |b| {
        b.iter(|| black_box(value).then_scale(black_box(input1)))
    });
    c.bench_function("Affine3/pre_scale", |b| {
        b.iter(|| black_box(value).pre_scale(black_box(input1)))
    });
}

fn isometry2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let input1 = Rotation2::try_new(Radians::new(0.3)).unwrap();
    let value = Isometry2::new(input0, input1);
    c.bench_function("Isometry2/new", |b| {
        b.iter(|| Isometry2::new(black_box(input0), black_box(input1)))
    });
    c.bench_function("Isometry2/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("Isometry2/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}

fn isometry3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let input1 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    let value = Isometry3::new(input0, input1);
    c.bench_function("Isometry3/new", |b| {
        b.iter(|| Isometry3::new(black_box(input0), black_box(input1)))
    });
    c.bench_function("Isometry3/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("Isometry3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}

fn normal2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let value = Normal2::try_new(input0).unwrap();
    c.bench_function("Normal2/try_new", |b| {
        b.iter(|| Normal2::try_new(black_box(input0)))
    });
    c.bench_function("Normal2/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}

fn normal3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let value = Normal3::try_new(input0).unwrap();
    c.bench_function("Normal3/try_new", |b| {
        b.iter(|| Normal3::try_new(black_box(input0)))
    });
    c.bench_function("Normal3/to_vector", |b| {
        b.iter(|| black_box(value).to_vector())
    });
}

fn orthonormal_basis2(c: &mut Criterion) {
    let input0 = Rotation2::try_new(Radians::new(0.3)).unwrap();
    let value = OrthonormalBasis2::from_rotation(input0);
    let input2 = Vector2::new(1.25, 2.5);
    c.bench_function("OrthonormalBasis2/try_new", |b| {
        b.iter(|| OrthonormalBasis2::try_new(black_box(Vector2::X), black_box(Vector2::Y)))
    });
    c.bench_function("OrthonormalBasis2/from_rotation", |b| {
        b.iter(|| OrthonormalBasis2::from_rotation(black_box(input0)))
    });
    c.bench_function("OrthonormalBasis2/to_rotation", |b| {
        b.iter(|| black_box(value).to_rotation())
    });
    c.bench_function("OrthonormalBasis2/axes", |b| {
        b.iter(|| black_box(value).axes())
    });
    c.bench_function("OrthonormalBasis2/to_world", |b| {
        b.iter(|| black_box(value).to_world(black_box(input2)))
    });
    c.bench_function("OrthonormalBasis2/to_local", |b| {
        b.iter(|| black_box(value).to_local(black_box(input2)))
    });
}

fn orthonormal_basis3(c: &mut Criterion) {
    let input0 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    let value = OrthonormalBasis3::from_rotation(input0);
    let input2 = Vector3::new(1.25, 2.5, 3.75);
    c.bench_function("OrthonormalBasis3/try_new", |b| {
        b.iter(|| {
            OrthonormalBasis3::try_new(
                black_box(Vector3::X),
                black_box(Vector3::Y),
                black_box(Vector3::Z),
            )
        })
    });
    c.bench_function("OrthonormalBasis3/look_at", |b| {
        b.iter(|| OrthonormalBasis3::look_at(black_box(Vector3::Z), black_box(Vector3::Y)))
    });
    c.bench_function("OrthonormalBasis3/from_rotation", |b| {
        b.iter(|| OrthonormalBasis3::from_rotation(black_box(input0)))
    });
    c.bench_function("OrthonormalBasis3/to_rotation", |b| {
        b.iter(|| black_box(value).to_rotation())
    });
    c.bench_function("OrthonormalBasis3/axes", |b| {
        b.iter(|| black_box(value).axes())
    });
    c.bench_function("OrthonormalBasis3/to_world", |b| {
        b.iter(|| black_box(value).to_world(black_box(input2)))
    });
    c.bench_function("OrthonormalBasis3/to_local", |b| {
        b.iter(|| black_box(value).to_local(black_box(input2)))
    });
}

fn projection3(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let value = Projection3::perspective(Radians::new(1.), 1.5, 0.1, 50.).unwrap();
    let input2 = Point3::new(0.125, -0.25, -0.5);
    let projected = value.project(input2).unwrap();
    c.bench_function("Projection3/perspective", |b| {
        b.iter(|| {
            Projection3::perspective(
                black_box(input0),
                black_box(0.5),
                black_box(0.1),
                black_box(100.),
            )
        })
    });
    c.bench_function("Projection3/orthographic", |b| {
        b.iter(|| {
            Projection3::orthographic(
                black_box(-1.),
                black_box(1.),
                black_box(-1.),
                black_box(1.),
                black_box(0.1),
                black_box(100.),
            )
        })
    });
    c.bench_function("Projection3/to_matrix4", |b| {
        b.iter(|| black_box(value).to_matrix4())
    });
    c.bench_function("Projection3/project", |b| {
        b.iter(|| black_box(value).project(black_box(input2)))
    });
    c.bench_function("Projection3/unproject", |b| {
        b.iter(|| black_box(value).unproject(black_box(projected)))
    });
}

fn scale2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let value = Scale2::new(input0);
    c.bench_function("Scale2/new", |b| b.iter(|| Scale2::new(black_box(input0))));
    c.bench_function("Scale2/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
    c.bench_function("Scale2/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn scale3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let value = Scale3::new(input0);
    c.bench_function("Scale3/new", |b| b.iter(|| Scale3::new(black_box(input0))));
    c.bench_function("Scale3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
    c.bench_function("Scale3/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn shear2(c: &mut Criterion) {
    let value = Shear2::new(0.25);
    c.bench_function("Shear2/new", |b| b.iter(|| Shear2::new(black_box(0.5))));
    c.bench_function("Shear2/inverse", |b| b.iter(|| black_box(value).inverse()));
    c.bench_function("Shear2/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}

fn shear3(c: &mut Criterion) {
    let value = Shear3::new(0.1, 0.2, 0.3);
    c.bench_function("Shear3/new", |b| {
        b.iter(|| Shear3::new(black_box(0.1), black_box(0.2), black_box(0.3)))
    });
    c.bench_function("Shear3/inverse", |b| b.iter(|| black_box(value).inverse()));
    c.bench_function("Shear3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}

fn similarity2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let input1 = Rotation2::try_new(Radians::new(0.3)).unwrap();
    let value = Similarity2::new(input0, input1, 0.5);
    c.bench_function("Similarity2/new", |b| {
        b.iter(|| Similarity2::new(black_box(input0), black_box(input1), black_box(0.5)))
    });
    c.bench_function("Similarity2/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
    c.bench_function("Similarity2/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn similarity3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let input1 = UnitQuaternion::from_rotation_y(Radians::new(0.2));
    let value = Similarity3::new(input0, input1, 0.5);
    c.bench_function("Similarity3/new", |b| {
        b.iter(|| Similarity3::new(black_box(input0), black_box(input1), black_box(0.5)))
    });
    c.bench_function("Similarity3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
    c.bench_function("Similarity3/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn transform2(c: &mut Criterion) {
    let value = super::samples::planar();
    let next = Affine2::new(Matrix2::IDENTITY * 2., Vector2::Y);
    let input1 = Point2::from_vector(Vector2::X);
    let input2 = Vector2::new(1.25, 2.5);
    let input3 = Normal2::try_new(Vector2::ONE).unwrap();
    let input4 = Radians::new(0.5);
    c.bench_function("Transform2/transform_point", |b| {
        b.iter(|| black_box(value).transform_point(black_box(input1)))
    });
    c.bench_function("Transform2/transform_vector", |b| {
        b.iter(|| black_box(value).transform_vector(black_box(input2)))
    });
    c.bench_function("Transform2/transform_normal", |b| {
        b.iter(|| black_box(value).transform_normal(black_box(input3)))
    });
    c.bench_function("Transform2/then", |b| {
        b.iter(|| black_box(value).then(black_box(next)))
    });
    c.bench_function("Transform2/then_translate", |b| {
        b.iter(|| black_box(value).then_translate(black_box(input2)))
    });
    c.bench_function("Transform2/pre_translate", |b| {
        b.iter(|| black_box(value).pre_translate(black_box(input2)))
    });
    c.bench_function("Transform2/then_rotate", |b| {
        b.iter(|| black_box(value).then_rotate(black_box(input4)))
    });
    c.bench_function("Transform2/pre_rotate", |b| {
        b.iter(|| black_box(value).pre_rotate(black_box(input4)))
    });
    c.bench_function("Transform2/then_scale", |b| {
        b.iter(|| black_box(value).then_scale(black_box(input2)))
    });
    c.bench_function("Transform2/pre_scale", |b| {
        b.iter(|| black_box(value).pre_scale(black_box(input2)))
    });
    c.bench_function("Transform2/new", |b| {
        b.iter(|| Transform2::new(black_box(Vector2::X), black_box(input4), black_box(input2)))
    });
    c.bench_function("Transform2/transform_vector2", |b| {
        b.iter(|| black_box(value).transform_vector2(black_box(input2)))
    });
}

fn transform3(c: &mut Criterion) {
    let value = super::samples::spatial();
    let next = Affine3::new(Matrix3::IDENTITY * 2., Vector3::Y);
    let input1 = Point3::from_vector(Vector3::X);
    let input2 = Vector3::new(1.25, 2.5, 3.75);
    let input3 = Normal3::try_new(Vector3::X + Vector3::Y).unwrap();
    let input4 = UnitQuaternion::from_rotation_z(Radians::new(0.5));
    c.bench_function("Transform3/transform_point", |b| {
        b.iter(|| black_box(value).transform_point(black_box(input1)))
    });
    c.bench_function("Transform3/transform_vector", |b| {
        b.iter(|| black_box(value).transform_vector(black_box(input2)))
    });
    c.bench_function("Transform3/transform_normal", |b| {
        b.iter(|| black_box(value).transform_normal(black_box(input3)))
    });
    c.bench_function("Transform3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
    c.bench_function("Transform3/then", |b| {
        b.iter(|| black_box(value).then(black_box(next)))
    });
    c.bench_function("Transform3/then_translate", |b| {
        b.iter(|| black_box(value).then_translate(black_box(input2)))
    });
    c.bench_function("Transform3/pre_translate", |b| {
        b.iter(|| black_box(value).pre_translate(black_box(input2)))
    });
    c.bench_function("Transform3/then_rotate", |b| {
        b.iter(|| black_box(value).then_rotate(black_box(input4)))
    });
    c.bench_function("Transform3/pre_rotate", |b| {
        b.iter(|| black_box(value).pre_rotate(black_box(input4)))
    });
    c.bench_function("Transform3/then_scale", |b| {
        b.iter(|| black_box(value).then_scale(black_box(input2)))
    });
    c.bench_function("Transform3/pre_scale", |b| {
        b.iter(|| black_box(value).pre_scale(black_box(input2)))
    });
    c.bench_function("Transform3/new", |b| {
        b.iter(|| Transform3::new(black_box(Vector3::X), black_box(input4), black_box(input2)))
    });
    c.bench_function("Transform3/transform_point3", |b| {
        b.iter(|| black_box(value).transform_point3(black_box(input2)))
    });
    c.bench_function("Transform3/transform_vector3", |b| {
        b.iter(|| black_box(value).transform_vector3(black_box(input2)))
    });
}

fn translation2(c: &mut Criterion) {
    let input0 = Vector2::new(1.25, 2.5);
    let value = Translation2::new(input0);
    c.bench_function("Translation2/new", |b| {
        b.iter(|| Translation2::new(black_box(input0)))
    });
    c.bench_function("Translation2/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("Translation2/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}

fn translation3(c: &mut Criterion) {
    let input0 = Vector3::new(1.25, 2.5, 3.75);
    let value = Translation3::new(input0);
    c.bench_function("Translation3/new", |b| {
        b.iter(|| Translation3::new(black_box(input0)))
    });
    c.bench_function("Translation3/inverse", |b| {
        b.iter(|| black_box(value).inverse())
    });
    c.bench_function("Translation3/to_affine", |b| {
        b.iter(|| black_box(value).to_affine())
    });
}
