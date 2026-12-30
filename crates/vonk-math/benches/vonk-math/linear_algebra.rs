use criterion::Criterion;
#[path = "../../tests/support/rows.rs"]
mod rows;
use std::hint::black_box;
use vonk_math::*;

#[path = "../../tests/support/factors.rs"]
mod factors;

pub fn bench(c: &mut Criterion) {
    diagonal_matrix(c);
    eigen_decomposition(c);
    ludecomposition(c);
    matrix(c);
    matrix2(c);
    matrix3(c);
    matrix4(c);
    qrdecomposition(c);
    singular_value_decomposition(c);
    symmetric_matrix3(c);
    vector_n(c);
    product_sum(c);
}

fn diagonal_matrix(c: &mut Criterion) {
    let input0 = [2_f32, -4., 8.];
    let value = DiagonalMatrix::new(input0);
    c.bench_function("DiagonalMatrix/new", |b| {
        b.iter(|| DiagonalMatrix::new(black_box(input0)))
    });
    c.bench_function("DiagonalMatrix/to_matrix", |b| {
        b.iter(|| black_box(value).to_matrix())
    });
    c.bench_function("DiagonalMatrix/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
}

fn eigen_decomposition(c: &mut Criterion) {
    let input0 = Matrix::from_array([[4_f64, 1., 0.], [1., 3., 1.], [0., 1., 2.]]);
    let value = EigenDecomposition::try_new(Matrix::from_array([
        [4_f64, 1., 0.],
        [1., 3., 1.],
        [0., 1., 2.],
    ]))
    .unwrap();
    c.bench_function("EigenDecomposition/with_max_sweeps", |b| {
        b.iter(|| EigenDecomposition::with_max_sweeps(black_box(input0), black_box(16)))
    });
    c.bench_function("EigenDecomposition/values", |b| {
        b.iter(|| black_box(&value).values())
    });
    c.bench_function("EigenDecomposition/vectors", |b| {
        b.iter(|| black_box(&value).vectors())
    });
    c.bench_function("EigenDecomposition/diagonal", |b| {
        b.iter(|| black_box(&value).diagonal())
    });
}

fn ludecomposition(c: &mut Criterion) {
    let value = LUDecomposition::try_new(factors::PIVOTED).unwrap();
    c.bench_function("LUDecomposition/permutation", |b| {
        b.iter(|| black_box(&value).permutation())
    });
    c.bench_function("LUDecomposition/lower", |b| {
        b.iter(|| black_box(&value).lower())
    });
    c.bench_function("LUDecomposition/upper", |b| {
        b.iter(|| black_box(&value).upper())
    });
}

fn matrix(c: &mut Criterion) {
    let input0 = [[1_f32, -2., 3.], [4., 5., -6.]];
    let value = Matrix2x3::from_array(input0);
    let input2 = Matrix3x4::from_array([[1., 0., 0., 1.], [0., 1., 0., 2.], [0., 0., 1., 3.]]);
    c.bench_function("Matrix/from_array", |b| {
        b.iter(|| Matrix::from_array(black_box(input0)))
    });
    c.bench_function("Matrix/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Matrix/transpose", |b| {
        b.iter(|| black_box(value).transpose())
    });
    c.bench_function("Matrix/to_matrix3", |b| {
        b.iter(|| black_box(value).to_matrix3())
    });
    c.bench_function("Matrix/to_matrix4", |b| {
        b.iter(|| black_box(input2).to_matrix4())
    });
}

fn matrix2(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let input1 = rows::TWO;
    let value = Matrix2::from_array(input1);
    let input3 = input1.map(Vector2::from_array);
    let near = value + Matrix2::splat(0.0005);
    let input4 = Vector2::new(1.25, 2.5);
    c.bench_function("Matrix2/from_angle", |b| {
        b.iter(|| Matrix2::from_angle(black_box(input0)))
    });
    c.bench_function("Matrix2/new", |b| {
        b.iter(|| Matrix2::new(black_box(input3[0]), black_box(input3[1])))
    });
    c.bench_function("Matrix2/from_rotation", |b| {
        b.iter(|| Matrix2::from_rotation(black_box(0.5)))
    });
    c.bench_function("Matrix2/splat", |b| {
        b.iter(|| Matrix2::splat(black_box(0.5)))
    });
    c.bench_function("Matrix2/from_array", |b| {
        b.iter(|| Matrix2::from_array(black_box(input1)))
    });
    c.bench_function("Matrix2/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Matrix2/from_cols", |b| {
        b.iter(|| Matrix2::from_cols(black_box(input3)))
    });
    c.bench_function("Matrix2/from_diagonal", |b| {
        b.iter(|| Matrix2::from_diagonal(black_box(input4)))
    });
    c.bench_function("Matrix2/transpose", |b| {
        b.iter(|| black_box(value).transpose())
    });
    c.bench_function("Matrix2/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Matrix2/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Matrix2/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(near), black_box(0.001)))
    });
    c.bench_function("Matrix2/trace", |b| b.iter(|| black_box(value).trace()));
    c.bench_function("Matrix2/adjugate", |b| {
        b.iter(|| black_box(value).adjugate())
    });
    c.bench_function("Matrix2/determinant", |b| {
        b.iter(|| black_box(value).determinant())
    });
    c.bench_function("Matrix2/inverse", |b| b.iter(|| black_box(value).inverse()));
}

fn matrix3(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let input1 = Vector2::new(1.25, 2.5);
    let input3 = rows::THREE;
    let value = Matrix3::from_array(input3);
    let input4 = input3.map(Vector3::from_array);
    let near = value + Matrix3::splat(0.0005);
    let input5 = Vector3::new(1.25, 2.5, 3.75);
    let input6 = Point2::from_vector(Vector2::X);
    let input7 = Normal2::try_new(Vector2::ONE).unwrap();
    let affine = super::samples::planar().to_affine().to_matrix3();
    c.bench_function("Matrix3/from_angle", |b| {
        b.iter(|| Matrix3::from_angle(black_box(input0)))
    });
    c.bench_function("Matrix3/from_rotation", |b| {
        b.iter(|| Matrix3::from_rotation(black_box(0.5)))
    });
    c.bench_function("Matrix3/from_angle_x", |b| {
        b.iter(|| Matrix3::from_angle_x(black_box(input0)))
    });
    c.bench_function("Matrix3/from_angle_y", |b| {
        b.iter(|| Matrix3::from_angle_y(black_box(input0)))
    });
    c.bench_function("Matrix3/from_angle_z", |b| {
        b.iter(|| Matrix3::from_angle_z(black_box(input0)))
    });
    c.bench_function("Matrix3/new", |b| {
        b.iter(|| {
            Matrix3::new(
                black_box(input4[0]),
                black_box(input4[1]),
                black_box(input4[2]),
            )
        })
    });
    c.bench_function("Matrix3/from_rotation_x", |b| {
        b.iter(|| Matrix3::from_rotation_x(black_box(0.5)))
    });
    c.bench_function("Matrix3/from_rotation_y", |b| {
        b.iter(|| Matrix3::from_rotation_y(black_box(0.5)))
    });
    c.bench_function("Matrix3/from_rotation_z", |b| {
        b.iter(|| Matrix3::from_rotation_z(black_box(0.5)))
    });
    c.bench_function("Matrix3/from_translation", |b| {
        b.iter(|| Matrix3::from_translation(black_box(input1)))
    });
    c.bench_function("Matrix3/from_scale", |b| {
        b.iter(|| Matrix3::from_scale(black_box(input1)))
    });
    c.bench_function("Matrix3/transform_point2", |b| {
        b.iter(|| black_box(affine).transform_point2(black_box(input1)))
    });
    c.bench_function("Matrix3/transform_vector2", |b| {
        b.iter(|| black_box(affine).transform_vector2(black_box(input1)))
    });
    c.bench_function("Matrix3/splat", |b| {
        b.iter(|| Matrix3::splat(black_box(0.5)))
    });
    c.bench_function("Matrix3/from_array", |b| {
        b.iter(|| Matrix3::from_array(black_box(input3)))
    });
    c.bench_function("Matrix3/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Matrix3/from_cols", |b| {
        b.iter(|| Matrix3::from_cols(black_box(input4)))
    });
    c.bench_function("Matrix3/from_diagonal", |b| {
        b.iter(|| Matrix3::from_diagonal(black_box(input5)))
    });
    c.bench_function("Matrix3/transpose", |b| {
        b.iter(|| black_box(value).transpose())
    });
    c.bench_function("Matrix3/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Matrix3/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Matrix3/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(near), black_box(0.001)))
    });
    c.bench_function("Matrix3/trace", |b| b.iter(|| black_box(value).trace()));
    c.bench_function("Matrix3/adjugate", |b| {
        b.iter(|| black_box(value).adjugate())
    });
    c.bench_function("Matrix3/inverse", |b| b.iter(|| black_box(value).inverse()));
    c.bench_function("Matrix3/transform_point", |b| {
        b.iter(|| black_box(affine).transform_point(black_box(input6)))
    });
    c.bench_function("Matrix3/transform_vector", |b| {
        b.iter(|| black_box(affine).transform_vector(black_box(input1)))
    });
    c.bench_function("Matrix3/transform_normal", |b| {
        b.iter(|| black_box(affine).transform_normal(black_box(input7)))
    });
}

fn matrix4(c: &mut Criterion) {
    let input0 = Radians::new(0.5);
    let input1 = Vector3::new(1.25, 2.5, 3.75);
    let input3 = rows::FOUR;
    let value = Matrix4::from_array(input3);
    let input4 = input3.map(Vector4::from_array);
    let near = value + Matrix4::splat(0.0005);
    let input5 = Vector4::new(1.25, 2.5, 3.75, 4.5);
    let input6 = Point3::from_vector(Vector3::X);
    let input7 = Normal3::try_new(Vector3::X + Vector3::Y).unwrap();
    let affine = super::samples::spatial().to_affine().to_matrix4();
    c.bench_function("Matrix4/from_angle_x", |b| {
        b.iter(|| Matrix4::from_angle_x(black_box(input0)))
    });
    c.bench_function("Matrix4/from_angle_y", |b| {
        b.iter(|| Matrix4::from_angle_y(black_box(input0)))
    });
    c.bench_function("Matrix4/from_angle_z", |b| {
        b.iter(|| Matrix4::from_angle_z(black_box(input0)))
    });
    c.bench_function("Matrix4/new", |b| {
        b.iter(|| {
            Matrix4::new(
                black_box(input4[0]),
                black_box(input4[1]),
                black_box(input4[2]),
                black_box(input4[3]),
            )
        })
    });
    c.bench_function("Matrix4/from_rotation_x", |b| {
        b.iter(|| Matrix4::from_rotation_x(black_box(0.5)))
    });
    c.bench_function("Matrix4/from_rotation_y", |b| {
        b.iter(|| Matrix4::from_rotation_y(black_box(0.5)))
    });
    c.bench_function("Matrix4/from_rotation_z", |b| {
        b.iter(|| Matrix4::from_rotation_z(black_box(0.5)))
    });
    c.bench_function("Matrix4/from_translation", |b| {
        b.iter(|| Matrix4::from_translation(black_box(input1)))
    });
    c.bench_function("Matrix4/from_scale", |b| {
        b.iter(|| Matrix4::from_scale(black_box(input1)))
    });
    c.bench_function("Matrix4/transform_point3", |b| {
        b.iter(|| black_box(affine).transform_point3(black_box(input1)))
    });
    c.bench_function("Matrix4/transform_vector3", |b| {
        b.iter(|| black_box(affine).transform_vector3(black_box(input1)))
    });
    c.bench_function("Matrix4/splat", |b| {
        b.iter(|| Matrix4::splat(black_box(0.5)))
    });
    c.bench_function("Matrix4/from_array", |b| {
        b.iter(|| Matrix4::from_array(black_box(input3)))
    });
    c.bench_function("Matrix4/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
    c.bench_function("Matrix4/from_cols", |b| {
        b.iter(|| Matrix4::from_cols(black_box(input4)))
    });
    c.bench_function("Matrix4/from_diagonal", |b| {
        b.iter(|| Matrix4::from_diagonal(black_box(input5)))
    });
    c.bench_function("Matrix4/transpose", |b| {
        b.iter(|| black_box(value).transpose())
    });
    c.bench_function("Matrix4/is_finite", |b| {
        b.iter(|| black_box(value).is_finite())
    });
    c.bench_function("Matrix4/is_nan", |b| b.iter(|| black_box(value).is_nan()));
    c.bench_function("Matrix4/abs_diff_eq", |b| {
        b.iter(|| black_box(value).abs_diff_eq(black_box(near), black_box(0.001)))
    });
    c.bench_function("Matrix4/trace", |b| b.iter(|| black_box(value).trace()));
    c.bench_function("Matrix4/adjugate", |b| {
        b.iter(|| black_box(value).adjugate())
    });
    c.bench_function("Matrix4/determinant", |b| {
        b.iter(|| black_box(value).determinant())
    });
    c.bench_function("Matrix4/try_inverse", |b| {
        b.iter(|| black_box(value).try_inverse())
    });
    c.bench_function("Matrix4/inverse", |b| b.iter(|| black_box(value).inverse()));
    c.bench_function("Matrix4/transform_point", |b| {
        b.iter(|| black_box(affine).transform_point(black_box(input6)))
    });
    c.bench_function("Matrix4/transform_vector", |b| {
        b.iter(|| black_box(affine).transform_vector(black_box(input1)))
    });
    c.bench_function("Matrix4/transform_normal", |b| {
        b.iter(|| black_box(affine).transform_normal(black_box(input7)))
    });
}

fn qrdecomposition(c: &mut Criterion) {
    let value = QRDecomposition::try_new(factors::PIVOTED).unwrap();
    c.bench_function("QRDecomposition/q", |b| b.iter(|| black_box(&value).q()));
    c.bench_function("QRDecomposition/r", |b| b.iter(|| black_box(&value).r()));
}

fn singular_value_decomposition(c: &mut Criterion) {
    let input0 = factors::PIVOTED;
    let value = SingularValueDecomposition::try_new(input0).unwrap();
    c.bench_function("SingularValueDecomposition/with_max_sweeps", |b| {
        b.iter(|| SingularValueDecomposition::with_max_sweeps(black_box(input0), black_box(16)))
    });
    c.bench_function("SingularValueDecomposition/u", |b| {
        b.iter(|| black_box(&value).u())
    });
    c.bench_function("SingularValueDecomposition/v", |b| {
        b.iter(|| black_box(&value).v())
    });
    c.bench_function("SingularValueDecomposition/sigma", |b| {
        b.iter(|| black_box(&value).sigma())
    });
    c.bench_function("SingularValueDecomposition/rank", |b| {
        b.iter(|| black_box(&value).rank())
    });
}

fn symmetric_matrix3(c: &mut Criterion) {
    let input0 = Matrix3::from_array([[1., 2., 3.], [2., 4., 5.], [3., 5., 6.]]);
    let value = SymmetricMatrix3::try_from_matrix3(input0).unwrap();
    c.bench_function("SymmetricMatrix3/new", |b| {
        b.iter(|| {
            SymmetricMatrix3::new(
                black_box(1.),
                black_box(2.),
                black_box(3.),
                black_box(4.),
                black_box(5.),
                black_box(6.),
            )
        })
    });
    c.bench_function("SymmetricMatrix3/try_from_matrix3", |b| {
        b.iter(|| SymmetricMatrix3::try_from_matrix3(black_box(input0)))
    });
    c.bench_function("SymmetricMatrix3/to_matrix3", |b| {
        b.iter(|| black_box(value).to_matrix3())
    });
}

fn vector_n(c: &mut Criterion) {
    let input1 = [1_f32, -2., 3.];
    let value = VectorN::from_array(input1);
    let other = VectorN::from_array([3., 2., 1.]);
    c.bench_function("VectorN/dot", |b| {
        b.iter(|| black_box(value).dot(black_box(other)))
    });
    c.bench_function("VectorN/from_array", |b| {
        b.iter(|| VectorN::from_array(black_box(input1)))
    });
    c.bench_function("VectorN/to_array", |b| {
        b.iter(|| black_box(value).to_array())
    });
}

fn product_sum(c: &mut Criterion) {
    let input0 = [16777216_f32, 1., -16777216.];
    let ones = [1_f32; 3];
    c.bench_function("ProductSum/sum_products", |b| {
        b.iter(|| f32::sum_products(black_box(input0), black_box(ones)))
    });
}
