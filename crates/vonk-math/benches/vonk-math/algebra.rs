//! Generic vector and matrix arithmetic, indexing and layout conversions.
//!
//! Each mutable indexing sample starts with a fresh copy so an earlier
//! write cannot change the input to the next sample.
//!
//! Rectangular shapes make the input and output dimensions explicit when
//! comparing conversions with products.

use super::*;
/// Registers generic linear-algebra operations for comparison by matrix and vector shape.
pub(super) fn run(c: &mut Criterion) {
    let x = VectorN::from_array([1., 2., 3.]);
    let a = Matrix::from_array([[2., 1., 3.], [1., 2., -1.], [3., -1., 4.]]);
    macro_rules! arithmetic {
        ($name:ident, $v:ident) => {
            let v = $v;
            let arr = v.to_array();
            cases!(
                c, stringify!($name),
                "from_array" => $name::from_array(bb(arr)),
                "to_array" => bb(v).to_array(),
                "index" => bb(v)[bb(1)],
                "add" => bb(v) + bb(v),
                "sub" => bb(v) - bb(v),
                "neg" => -bb(v),
                "mul_scalar" => bb(v) * bb(2f32),
                "div_scalar" => bb(v) / bb(2f32)
            );
            let mut group = c.benchmark_group(stringify!($name));
            let replacement = v[1];
            group.bench_function("index_mut", |b| {
                b.iter_batched_ref(
                    || v,
                    |x| x[bb(0)] = bb(replacement),
                    criterion::BatchSize::SmallInput,
                )
            });
            group.finish();
            compare!(c, stringify!($name), v, "abs_diff_eq");
        };
    }
    arithmetic!(VectorN, x);
    arithmetic!(Matrix, a);
    cases!(
        c, "VectorN",
        "dot" => bb(x).dot(bb(x))
    );
    cases!(
        c, "ProductSum",
        "sum_products" => f32::sum_products(bb([1., 2.]), bb([2., 3.]))
    );
    cases!(
        c, "Matrix",
        "transpose" => bb(a).transpose(),
        "mul_matrix" => bb(a) * bb(a),
        "mul_vector" => bb(a) * bb(x)
    );
    macro_rules! conversions {
        ($m:ident,$v:ident) => {
            let m = Matrix::from($m::IDENTITY);
            let v = VectorN::from($v::ONE);
            let mut g = c.benchmark_group("Matrix");
            bench!(
                g,
                concat!("from_", stringify!($m)),
                Matrix::from(bb($m::IDENTITY))
            );
            bench!(g, concat!("to_", stringify!($m)), $m::from(bb(m)));
            g.finish();
            let mut g = c.benchmark_group("VectorN");
            bench!(
                g,
                concat!("from_", stringify!($v)),
                VectorN::from(bb($v::ONE))
            );
            bench!(g, concat!("to_", stringify!($v)), $v::from(bb(v)));
            g.finish();
        };
    }
    conversions!(Matrix2, Vector2);
    conversions!(Matrix3, Vector3);
    conversions!(Matrix4, Vector4);
    macro_rules! compact {
        ($ty:ident, $aff:ident, $m:ident, $to:ident, $name:literal) => {
            let a = $ty::from($aff::IDENTITY);
            cases!(
                c, stringify!($ty),
                "from_affine" => $ty::from(bb($aff::IDENTITY)),
                "to_affine" => $aff::from(bb(a)), $name => bb(a).$to(),
                "try_from" => $ty::try_from(bb($m::IDENTITY)),
                "try_from/projective" => $ty::try_from(bb($m::ZERO))
            );
        };
    }
    compact!(Matrix2x3, Affine2, Matrix3, to_matrix3, "to_matrix3");
    compact!(Matrix3x4, Affine3, Matrix4, to_matrix4, "to_matrix4");
    let m = Matrix3::from(a);
    let s = SymmetricMatrix3::try_from_matrix3(m).unwrap();
    cases!(
        c, "SymmetricMatrix3",
        "new" => SymmetricMatrix3::new(bb(1.), bb(2.), bb(3.), bb(4.), bb(5.), bb(6.)),
        "try_from_matrix3" => SymmetricMatrix3::try_from_matrix3(bb(m)),
        "to_matrix3" => bb(s).to_matrix3(),
        "mul_matrix" => bb(s) * bb(s),
        "mul_vector" => bb(s) * bb(Vector3::ONE)
    );
    compare!(c, "SymmetricMatrix3", s, "abs_diff_eq");
}
