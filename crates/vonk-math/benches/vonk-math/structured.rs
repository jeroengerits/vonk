//! Angle conversions, structured maps, fractions and dense factorizations.
//!
//! Solves and factor access reuse a decomposition so their timings exclude
//! the cost of factoring the coefficient matrix.
//!
//! For a system solved once, include both the factorization and the solve
//! when estimating the total work.

use super::*;
/// Measures structured representations separately from their dense matrix counterparts.
pub(super) fn run(c: &mut Criterion) {
    let t = Turns::new(0.35);
    let d = Degrees::from(t);
    let r = Radians::from(t);
    cases!(
        c, "Turns",
        "new" => Turns::new(bb(0.35)),
        "to_turns" => bb(t).to_turns(),
        "from_degrees" => Turns::from(bb(d)),
        "from_radians" => Turns::from(bb(r)),
        "to_degrees" => Degrees::from(bb(t)),
        "to_radians" => Radians::from(bb(t)),
        "add" => bb(t) + bb(t),
        "sub" => bb(t) - bb(t),
        "neg" => -bb(t),
        "mul" => bb(t) * bb(2.),
        "div" => bb(t) / bb(2.),
        "normalize_angle" => bb(t).normalize_angle(),
        "shortest_angle_delta" => bb(t).shortest_angle_delta(bb(t)),
        "lerp_angle" => bb(t).lerp_angle(bb(t), bb(0.3))
    );
    compare!(c, "Turns", t, "abs_diff_eq");
    macro_rules! maps {
        ($v:ident, $p:ident, $ty:ident, $s:ident, $($x:expr),+) => {
            let v = $v::ONE;
            let p = $p::from_vector(v);
            let t = $ty::new(v);
            let s = $s::new($($x),+);
            cases!(
                c, stringify!($ty),
                "new" => $ty::new(bb(v)),
                "inverse" => bb(t).inverse(),
                "to_affine" => bb(t).to_affine(),
                "mul" => bb(t) * bb(t),
                "mul_point" => bb(t) * bb(p),
                "mul_vector" => bb(t) * bb(v)
            );
            cases!(
                c, stringify!($s),
                "new" => $s::new($(bb($x)),+),
                "inverse" => bb(s).inverse(),
                "to_affine" => bb(s).to_affine(),
                "mul" => bb(s) * bb(s),
                "mul_point" => bb(s) * bb(p),
                "mul_vector" => bb(s) * bb(v)
            );
            compare!(c, stringify!($ty), t, "abs_diff_eq");
            compare!(c, stringify!($s), s, "abs_diff_eq");
        };
    }
    maps!(Vector2, Point2, Translation2, Shear2, 2.);
    maps!(Vector3, Point3, Translation3, Shear3, 2., -1., 0.3);
    let d = DiagonalMatrix::new([2., -1., 3.]);
    let z = DiagonalMatrix::new([0., 1., 1.]);
    let x = VectorN::from_array([1., 2., 3.]);
    cases!(
        c, "DiagonalMatrix",
        "new" => DiagonalMatrix::new(bb([2., -1., 3.])),
        "to_matrix" => bb(d).to_matrix(),
        "mul" => bb(d) * bb(d),
        "mul_vector" => bb(d) * bb(x),
        "try_inverse" => bb(d).try_inverse(),
        "try_inverse/singular" => bb(z).try_inverse()
    );
    let f = Fraction::try_new(4, 7).unwrap();
    let g = Fraction::try_new(-8, 3).unwrap();
    let zero = Fraction::try_new(0, 1).unwrap();
    cases!(
        c, "Fraction",
        "try_new" => Fraction::try_new(bb(-8), bb(12)),
        "try_new/invalid" => Fraction::try_new(bb(1), bb(0)),
        "terms" => bb(f).terms(),
        "checked_add" => bb(f).checked_add(bb(g)),
        "checked_sub" => bb(f).checked_sub(bb(g)),
        "checked_mul" => bb(f).checked_mul(bb(g)),
        "checked_div" => bb(f).checked_div(bb(g)),
        "checked_div/zero" => bb(f).checked_div(bb(zero))
    );
    // Symmetry allows the same input for the eigensolver, while the
    // leading zero forces LU to exchange rows.
    let a = Matrix::from_array([[0., 2., 1.], [2., 4., -1.], [1., -1., 3.]]);
    let b = VectorN::from_array([1., 2., 3.]);
    let zero = Matrix::from_array([[0.; 3]; 3]);
    let l = LUDecomposition::try_new(a).unwrap();
    let q = QRDecomposition::try_new(a).unwrap();
    let e = EigenDecomposition::try_new(a).unwrap();
    let s = SingularValueDecomposition::try_new(a).unwrap();
    cases!(
        c, "LUDecomposition",
        "try_new" => LUDecomposition::try_new(bb(a)),
        "try_new/singular" => LUDecomposition::try_new(bb(zero)),
        "lower" => bb(&l).lower(),
        "upper" => bb(&l).upper(),
        "permutation" => bb(&l).permutation(),
        "solve" => bb(&l).solve(bb(b))
    );
    cases!(
        c, "QRDecomposition",
        "try_new" => QRDecomposition::try_new(bb(a)),
        "try_new/singular" => QRDecomposition::try_new(bb(zero)),
        "q" => bb(&q).q(),
        "r" => bb(&q).r(),
        "solve_least_squares" => bb(&q).solve_least_squares(bb(b))
    );
    cases!(
        c, "EigenDecomposition",
        "try_new" => EigenDecomposition::try_new(bb(a)),
        "with_max_sweeps" => EigenDecomposition::with_max_sweeps(bb(a), bb(20)),
        "with_max_sweeps/exhausted" => EigenDecomposition::with_max_sweeps(bb(a), bb(0)),
        "values" => bb(&e).values(),
        "vectors" => bb(&e).vectors(),
        "diagonal" => bb(&e).diagonal()
    );
    cases!(
        c, "SingularValueDecomposition",
        "try_new" => SingularValueDecomposition::try_new(bb(a)),
        "try_new/zero" => SingularValueDecomposition::try_new(bb(zero)),
        "with_max_sweeps" => SingularValueDecomposition::with_max_sweeps(bb(a), bb(20)),
        "with_max_sweeps/exhausted" => SingularValueDecomposition::with_max_sweeps(bb(a), bb(0)),
        "u" => bb(&s).u(),
        "v" => bb(&s).v(),
        "rank" => bb(&s).rank(),
        "sigma" => bb(&s).sigma()
    );
}
