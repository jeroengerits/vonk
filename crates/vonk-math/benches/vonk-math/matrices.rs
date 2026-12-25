//! Square matrix arithmetic and homogeneous transforms by dimension.
//!
//! Inversion uses separate cases for an invertible matrix and a rank-one
//! matrix so an early return cannot skew the successful case.
//!
//! Compare dimensions within one operation. A homogeneous transform includes
//! the extra row and column needed to represent translation.

use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Matrix2, Matrix3, Matrix4, Normal2, Normal3, Vector2, Vector4};

macro_rules! matrix_cases {
    ($group:ident, $matrix:ident, $first:expr, $vector:expr) => {{
        let first = $first;
        let second = first.transpose();
        let vector = $vector;
        let a = || black_box(first);
        let b = || black_box(second);
        let scale = || black_box(-2.0_f32);
        let singular = $matrix::splat(1.0);
        assert!(first.try_inverse().is_some());
        assert!(singular.try_inverse().is_none());

        component_cases!($group, $matrix, first, a, b, scale);
        bench!($group, "mul_matrix", a() * b());
        bench!($group, "mul_assign_matrix", {
            let mut value = a();
            value *= b();
            value
        });
        bench!($group, "mul_vector", a() * black_box(vector));
        bench!($group, "transpose", a().transpose());
        bench!($group, "determinant", a().determinant());
        bench!($group, "try_inverse", a().try_inverse());
        bench!(
            $group,
            "try_inverse",
            "singular",
            black_box(singular).try_inverse()
        );
        bench!($group, "inverse", a().inverse());
        bench!(
            $group,
            "from_cols",
            $matrix::from_cols(black_box(first.rows))
        );
        bench!(
            $group,
            "from_diagonal",
            $matrix::from_diagonal(black_box(vector))
        );
    }};
}

macro_rules! homogeneous_cases {
    ($group:ident, $matrix:ident, $point:ident, $direction:ident, $normal:ident, $input:ident) => {{
        let angle = || black_box(0.5_f32);
        let transform = $matrix::from_translation($input) * $matrix::from_rotation_z(0.5);
        let normal = $normal::try_new($input).expect("finite nonzero normal");
        bench!(
            $group,
            "transform_normal",
            black_box(transform).transform_normal(black_box(normal))
        );
        bench!(
            $group,
            "transform_vector",
            black_box(transform).transform_vector(black_box($input))
        );
        bench!($group, "from_rotation_x", $matrix::from_rotation_x(angle()));
        bench!($group, "from_rotation_y", $matrix::from_rotation_y(angle()));
        bench!($group, "from_rotation_z", $matrix::from_rotation_z(angle()));
        let typed = vonk_math::Radians::new(0.5);
        bench!(
            $group,
            "from_angle_x",
            $matrix::from_angle_x(black_box(typed))
        );
        bench!(
            $group,
            "from_angle_y",
            $matrix::from_angle_y(black_box(typed))
        );
        bench!(
            $group,
            "from_angle_z",
            $matrix::from_angle_z(black_box(typed))
        );
        bench!(
            $group,
            "from_translation",
            $matrix::from_translation(black_box($input))
        );
        bench!($group, "from_scale", $matrix::from_scale(black_box($input)));
        bench!(
            $group,
            stringify!($point),
            black_box(transform).$point(black_box($input))
        );
        bench!(
            $group,
            stringify!($direction),
            black_box(transform).$direction(black_box($input))
        );
    }};
}

/// Registers square-matrix cases across dimensions so corresponding operations can be compared.
pub(super) fn benchmarks(c: &mut Criterion) {
    let a = Vector4::new(0.5, 2.0, -1.0, 3.0);
    let b = Vector4::new(3.0, 1.0, 2.0, -1.0);
    let d = Vector4::new(1.0, -2.0, 4.0, 1.0);
    let e = Vector4::new(2.0, 1.0, -1.0, 2.0);
    let matrix4 = Matrix4::new(a, b, d, e);
    let matrix3 = Matrix3::new(a.truncate(), b.truncate(), d.truncate());
    let matrix2 = Matrix2::new(matrix3.rows[0].truncate(), matrix3.rows[1].truncate());
    let point2 = Vector2::new(3.25, -4.5);
    let point3 = point2.extend(7.0);

    let mut group = c.benchmark_group("Matrix2");
    let typed = vonk_math::Radians::new(0.5);
    bench!(group, "from_angle", Matrix2::from_angle(black_box(typed)));
    matrix_cases!(group, Matrix2, matrix2, point2);
    let [x, y] = matrix2.rows;
    bench!(group, "new", Matrix2::new(black_box(x), black_box(y)));
    bench!(
        group,
        "from_rotation",
        Matrix2::from_rotation(black_box(0.5))
    );
    group.finish();

    let mut group = c.benchmark_group("Matrix3");
    matrix_cases!(group, Matrix3, matrix3, point3);
    let [x, y, z] = matrix3.rows;
    bench!(
        group,
        "new",
        Matrix3::new(black_box(x), black_box(y), black_box(z))
    );
    homogeneous_cases!(
        group,
        Matrix3,
        transform_point2,
        transform_vector2,
        Normal2,
        point2
    );
    group.finish();

    let mut group = c.benchmark_group("Matrix4");
    matrix_cases!(group, Matrix4, matrix4, point3.extend(1.0));
    bench!(
        group,
        "new",
        Matrix4::new(black_box(a), black_box(b), black_box(d), black_box(e))
    );
    homogeneous_cases!(
        group,
        Matrix4,
        transform_point3,
        transform_vector3,
        Normal3,
        point3
    );
}
