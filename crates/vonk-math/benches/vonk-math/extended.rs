//! Shared benchmarks for value semantics, comparisons and geometry.
//!
//! Comparison cases use equal operands so a mismatch in an early component
//! cannot short-circuit the remaining component checks.
//!
//! This group registers the algebra, structured-value and coordinate cases.
//! Keep those registrations here to avoid timing the same case twice.

use criterion::Criterion;
use std::hint::black_box as bb;
use vonk_math::*;

macro_rules! cases {
    ($c:ident, $ty:expr, $($name:literal=>$op:expr),+ $(,)?) => {{
        let mut g = $c.benchmark_group($ty);
        $(bench!(g, $name, $op);)+
    }};
}
macro_rules! compare {
    ($c:ident, $ty:expr, $x:expr $(, $abs:literal)?) => {{
        let x = $x;
        let a = || bb(x);
        cases!(
            $c, $ty,
            "approx_eq" => a().approx_eq(a()),
            "relative_eq" => a().relative_eq(a(), bb(1e-6), bb(1e-6)),
            "ulps_eq" => a().ulps_eq(a(), bb(3)) $(, $abs => a().abs_diff_eq(a(), bb(1e-6)))?
        );
    }};
}
#[path = "algebra.rs"]
mod algebra;
#[path = "extensions.rs"]
mod extensions;
#[path = "structured.rs"]
mod structured;

/// Measures shared value operations separately from geometric transformations.
fn value_traits(c: &mut Criterion) {
    macro_rules! defaults {
        ($($ty:ident),+) => {
            $({
                let mut group = c.benchmark_group(stringify!($ty));
                let sample = $ty::default();
                let get = || bb(sample);
                value_cases!(group, $ty, get);
            })+
        };
    }
    defaults!(
        Complex,
        Translation2,
        Translation3,
        DualQuaternion,
        OrthonormalBasis2,
        OrthonormalBasis3,
        Shear2,
        Shear3,
        Similarity2,
        Similarity3,
        Turns,
        Scale2,
        Scale3,
        SymmetricMatrix3
    );
    macro_rules! equality {
        ($($ty:ident => $sample:expr),+ $(,)?) => {
            $({
                let sample = $sample;
                let mut group = c.benchmark_group(stringify!($ty));
                bench!(group, "eq", bb(sample) == bb(sample));
            })+
        };
    }
    let m = Matrix::from(Matrix3::IDENTITY);
    let v = VectorN::from(Vector3::ONE);
    let angle = Radians::new(0.5);
    equality!(
        AxisAngle => AxisAngle::try_new(Vector3::X, angle).unwrap(),
        Cylindrical => Cylindrical::from_cartesian(Vector3::ONE).unwrap(),
        Spherical => Spherical::from_cartesian(Vector3::ONE).unwrap(),
        Polar => Polar::from_cartesian(Vector2::ONE).unwrap(),
        Projection3 => Projection3::perspective(angle, 1., 1., 10.).unwrap(),
        Barycentric => Barycentric::try_new(0.25, 0.5).unwrap(),
        DiagonalMatrix => DiagonalMatrix::new([2., 3., 4.]),
        UnitInterval => UnitInterval::try_new(0.5).unwrap(),
        Homogeneous2 => Homogeneous2::from_point(Point2::ORIGIN),
        Homogeneous3 => Homogeneous3::from_point(Point3::ORIGIN),
        UnitVector2 => UnitVector2::try_new(Vector2::ONE).unwrap(),
        UnitVector3 => UnitVector3::try_new(Vector3::ONE).unwrap(),
        UnitVector4 => UnitVector4::try_new(Vector4::ONE).unwrap(),
        Normal2 => Normal2::try_new(Vector2::ONE).unwrap(),
        Normal3 => Normal3::try_new(Vector3::ONE).unwrap(),
        EulerAngles => EulerAngles::try_new(EulerOrder::XYZ, angle, angle, angle).unwrap(),
        EulerOrder => EulerOrder::XYZ,
        Interval => Interval::try_new(-1., 1.).unwrap(),
        Fraction => Fraction::try_new(1, 3).unwrap(),
        VectorN => v,
        Matrix => m,
    );
    let rows = m.to_array();
    let xyz = v.to_array();
    cases!(c, "Matrix",
        "from_array_trait" => Matrix::from(bb(rows)),
        "into_array_trait" => <[[f32;3];3]>::from(bb(m))
    );
    cases!(c, "VectorN",
        "from_array_trait" => VectorN::from(bb(xyz)),
        "into_array_trait" => <[f32;3]>::from(bb(v))
    );
}

/// Registers the extended math cases under their public operation names.
pub(super) fn benchmarks(c: &mut Criterion) {
    value_traits(c);
    comparison_cases(c);
    extensions::run(c);
    algebra::run(c);
    structured::run(c);
    geometry(c);
    let x = || bb(0.35f32);
    cases!(
        c, "Scalar",
        "clamp" => clamp(x(), bb(0.), bb(1.)),
        "saturate" => saturate(x()),
        "wrap" => wrap(bb(-2.), bb(0.), bb(3.)),
        "sign" => sign(x()),
        "rsqrt" => rsqrt(x()),
        "is_near_zero" => is_near_zero(x(), bb(1e-6)),
        "remap" => remap(x(), bb(0.), bb(1.), bb(2.), bb(5.)),
        "lerp" => lerp(bb(2.), bb(5.), x()),
        "inverse_lerp" => inverse_lerp(bb(0.), bb(1.), x()),
        "smoothstep" => smoothstep(bb(0.), bb(1.), x()),
        "smootherstep" => smootherstep(bb(0.), bb(1.), x())
    );
    compare!(c, "Scalar", 0.5f32, "abs_diff_eq");
    compare!(c, "Radians", Radians::new(0.5), "abs_diff_eq");
    compare!(c, "Quaternion", Quaternion::IDENTITY);
    compare!(c, "UnitQuaternion", UnitQuaternion::IDENTITY, "abs_diff_eq");
    compare!(c, "Transform2", Transform2::IDENTITY, "abs_diff_eq");
    compare!(c, "Transform3", Transform3::IDENTITY, "abs_diff_eq");
    compare!(c, "Affine2", Affine2::IDENTITY, "abs_diff_eq");
    compare!(c, "Affine3", Affine3::IDENTITY, "abs_diff_eq");
    macro_rules! dims {
        ($v:ident, $m:ident, $u:ident) => {{
            compare!(c, stringify!($v), $v::ONE);
            compare!(c, stringify!($m), $m::IDENTITY);
            let unit = $u::try_new($v::ONE).unwrap();
            let v = || bb($v::ONE);
            let axis = || bb($v::X);
            cases!(
                c, stringify!($v),
                "fract" => v().fract(),
                "recip" => v().recip(),
                "rsqrt" => v().rsqrt(),
                "is_near_zero" => v().is_near_zero(bb(1e-6)),
                "reject" => v().reject(axis()),
                "refract" => (-v()).refract(axis(), bb(0.7)),
                "refract/internal" => bb($v::Y).refract(axis(), bb(2.)),
                "angle_between" => v().angle_between(axis()),
                "slerp" => v().slerp(axis(), x()),
                "slerp/antipodal" => v().slerp(-v(), x()),
                "nlerp" => v().nlerp(axis(), x()),
                "orthogonal" => v().orthogonal(),
                "orthonormalize" => v().orthonormalize(axis()),
                "gram_schmidt" => $v::gram_schmidt([v(), axis()])
            );
            let m = || bb($m::IDENTITY);
            cases!(
                c, stringify!($m),
                "adjugate" => m().adjugate(),
                "trace" => m().trace()
            );
            compare!(c, stringify!($u), unit, "abs_diff_eq");
            cases!(
                c, stringify!($u),
                "try_new" => $u::try_new(bb($v::ONE)),
                "try_new/zero" => $u::try_new(bb($v::ZERO)),
                "into_inner" => bb(unit).into_inner()
            );
        }};
    }
    dims!(Vector2, Matrix2, UnitVector2);
    dims!(Vector3, Matrix3, UnitVector3);
    dims!(Vector4, Matrix4, UnitVector4);
    macro_rules! points {
        ($p:ident, $v:ident, $t:ident, $a:ident, $m:ident, $new:expr) => {{
            let p = $p::from_vector($v::ONE);
            let array = p.to_array();
            let a = || bb(p);
            let b = || bb($p::ORIGIN);
            let v = || bb($v::X);
            compare!(c, stringify!($p), p, "abs_diff_eq");
            cases!(
                c, stringify!($p),
                "new" => $new,
                "from_vector" => $p::from_vector(v()),
                "to_vector" => a().to_vector(),
                "from_array" => $p::from_array(bb(array)),
                "to_array" => a().to_array(),
                "distance" => a().distance(b()),
                "lerp" => a().lerp(b(), x()),
                "sub_point" => a() - b(),
                "add_vector" => a() + v(),
                "sub_vector" => a() - v(),
                "default" => $p::default(),
                "eq" => a() == b()
            );
            cases!(
                c, stringify!($t),
                "transform_point" => bb($t::IDENTITY).transform_point(a())
            );
            cases!(
                c, stringify!($a),
                "transform_point" => bb($a::IDENTITY).transform_point(a())
            );
            cases!(
                c, stringify!($m),
                "transform_point" => bb($m::IDENTITY).transform_point(a())
            );
        }};
    }
    points!(
        Point2,
        Vector2,
        Transform2,
        Affine2,
        Matrix3,
        Point2::new(x(), x())
    );
    points!(
        Point3,
        Vector3,
        Transform3,
        Affine3,
        Matrix4,
        Point3::new(x(), x(), x())
    );
    let d = || bb(Degrees::new(30.));
    let r = || bb(Radians::new(0.5));
    compare!(c, "Degrees", d(), "abs_diff_eq");
    cases!(
        c, "Degrees",
        "new" => Degrees::new(x()),
        "to_degrees" => d().to_degrees(),
        "to_radians" => d().to_radians(),
        "from_radians" => Degrees::from(r()),
        "normalize_angle" => d().normalize_angle(),
        "shortest_angle_delta" => d().shortest_angle_delta(-d()),
        "lerp_angle" => d().lerp_angle(-d(), x()),
        "add" => d() + d(),
        "sub" => d() - d(),
        "neg" => -d(),
        "mul_scalar" => d() * x(),
        "div_scalar" => d() / x(),
        "default" => Degrees::default(),
        "eq" => d() == d()
    );
    cases!(
        c, "Radians",
        "from_degrees_trait" => Radians::from(d()),
        "normalize_angle" => r().normalize_angle(),
        "shortest_angle_delta" => r().shortest_angle_delta(-r()),
        "lerp_angle" => r().lerp_angle(-r(), x())
    );
}
/// Measures comparison contracts across the selected compound value types.
fn comparison_cases(c: &mut Criterion) {
    let a = Radians::new(0.7);
    let p = Polar::try_new(3., a).unwrap();
    let r = Rotation3::from_rotation_x(a);
    let t = Rotation2::try_new(a).unwrap();
    let i = Isometry3::new(Vector3::ONE, r);
    compare!(c, "Polar", p, "abs_diff_eq");
    compare!(
        c,
        "Cylindrical",
        Cylindrical::try_new(p, 2.).unwrap(),
        "abs_diff_eq"
    );
    compare!(
        c,
        "Spherical",
        Spherical::try_new(2., a, a).unwrap(),
        "abs_diff_eq"
    );
    compare!(
        c,
        "OrthonormalBasis2",
        OrthonormalBasis2::from_rotation(t),
        "abs_diff_eq"
    );
    compare!(
        c,
        "OrthonormalBasis3",
        OrthonormalBasis3::from_rotation(r),
        "abs_diff_eq"
    );
    compare!(c, "AxisAngle", AxisAngle::from_rotation(r), "abs_diff_eq");
    compare!(
        c,
        "EulerAngles",
        EulerAngles::from_rotation(EulerOrder::XYZ, r),
        "abs_diff_eq"
    );
    compare!(
        c,
        "Projection3",
        Projection3::perspective(a, 1., 1., 100.).unwrap(),
        "abs_diff_eq"
    );
    compare!(c, "Isometry2", Isometry2::new(Vector2::X, t), "abs_diff_eq");
    compare!(c, "Isometry3", i, "abs_diff_eq");
    compare!(
        c,
        "DualQuaternion",
        DualQuaternion::try_from_isometry(i).unwrap(),
        "abs_diff_eq"
    );
    compare!(c, "Scale2", Scale2::new(Vector2::ONE), "abs_diff_eq");
    compare!(c, "Scale3", Scale3::new(Vector3::ONE), "abs_diff_eq");
    compare!(
        c,
        "Similarity2",
        Similarity2::new(Vector2::X, t, 2.),
        "abs_diff_eq"
    );
    compare!(
        c,
        "Similarity3",
        Similarity3::new(Vector3::X, r, 2.),
        "abs_diff_eq"
    );
    compare!(
        c,
        "DiagonalMatrix",
        DiagonalMatrix::new([2., 3.]),
        "abs_diff_eq"
    );
    let x = || bb(-0.45f32);
    cases!(
        c, "Scalar",
        "abs" => x().abs(),
        "min" => x().min(bb(0.25)),
        "max" => x().max(bb(0.25)),
        "floor" => x().floor(),
        "ceil" => x().ceil(),
        "round" => x().round(),
        "fract" => x().fract(),
        "is_finite" => x().is_finite(),
        "is_nan" => x().is_nan(),
        "recip" => x().recip()
    );
}
/// Measures geometry-related math operations on prepared inputs.
fn geometry(c: &mut Criterion) {
    let r = || bb(Radians::new(0.7));
    let x = || bb(0.35f32);
    let turn = Rotation2::try_new(r()).unwrap();
    let a = || bb(turn);
    let q = Rotation3::from_rotation_y(r());
    let b = || bb(q);
    let u = || bb(Vector3::X);
    let v = || bb(Vector3::Y);
    let m = turn.to_matrix2();
    let mat = q.to_matrix3();
    compare!(c, "Rotation2", turn, "abs_diff_eq");
    cases!(
        c, "Rotation2",
        "try_new" => Rotation2::try_new(r()),
        "angle" => a().angle(),
        "inverse" => a().inverse(),
        "to_matrix2" => a().to_matrix2(),
        "try_from_matrix2" => Rotation2::try_from_matrix2(bb(m)),
        "try_from_matrix2/invalid" => Rotation2::try_from_matrix2(bb(Matrix2::ZERO)),
        "rotation_between" => Rotation2::rotation_between(bb(Vector2::X), bb(Vector2::Y)),
        "rotation_between/opposite" => Rotation2::rotation_between(bb(Vector2::X), bb(-Vector2::X)),
        "rotation_between/zero" => Rotation2::rotation_between(bb(Vector2::ZERO), bb(Vector2::Y)),
        "rotate_towards" => a().rotate_towards(bb(Rotation2::IDENTITY), r()),
        "rotate_towards/partial" => a().rotate_towards(bb(Rotation2::IDENTITY), bb(Radians::new(0.1))),
        "slerp" => a().slerp(bb(Rotation2::IDENTITY), x()),
        "mul_rotation" => a() * a(),
        "mul_point" => a() * bb(Point2::ORIGIN),
        "mul_vector" => a() * bb(Vector2::X),
        "default" => Rotation2::default(),
        "eq" => a() == a()
    );
    let id = || bb(Rotation3::IDENTITY);
    cases!(
        c, "UnitQuaternion",
        "mul_point" => b() * bb(Point3::ORIGIN),
        "try_from_matrix3" => Rotation3::try_from_matrix3(bb(mat)),
        "try_from_matrix3/invalid" => Rotation3::try_from_matrix3(bb(Matrix3::ZERO)),
        "rotation_eq" => b().rotation_eq(id(), bb(1e-6)),
        "rotation_between" => Rotation3::rotation_between(u(), v()),
        "rotation_between/opposite" => Rotation3::rotation_between(u(), bb(-Vector3::X)),
        "rotation_between/zero" => Rotation3::rotation_between(bb(Vector3::ZERO), v()),
        "rotate_towards" => b().rotate_towards(id(), r()),
        "rotate_towards/partial" => b().rotate_towards(id(), bb(Radians::new(0.1))),
        "nlerp" => b().nlerp(id(), x()),
        "slerp" => b().slerp(id(), x()),
        "look_at" => Rotation3::look_at(u(), v())
    );
    let order = || bb(EulerOrder::XYZ);
    let e = EulerAngles::from_rotation(order(), q);
    cases!(
        c, "EulerAngles",
        "try_new" => EulerAngles::try_new(order(), r(), r(), r()),
        "order" => bb(e).order(),
        "angles" => bb(e).angles(),
        "from_rotation" => EulerAngles::from_rotation(order(), b()),
        "to_rotation" => bb(e).to_rotation(),
        "to_matrix3" => bb(e).to_matrix3(),
        "try_from_matrix3" => EulerAngles::try_from_matrix3(order(), bb(mat))
    );
    let aa = AxisAngle::from_rotation(q);
    cases!(
        c, "AxisAngle",
        "try_new" => AxisAngle::try_new(u(), r()),
        "axis" => bb(aa).axis(),
        "angle" => bb(aa).angle(),
        "to_rotation" => bb(aa).to_rotation(),
        "from_rotation" => AxisAngle::from_rotation(b())
    );
    macro_rules! maps {
        ($n:ident, $v:ident, $p:ident, $a:ident, $i:ident, $rot:expr) => {{
            let n = $n::try_new($v::ONE).unwrap();
            let d = || bb($v::X);
            compare!(c, stringify!($n), n, "abs_diff_eq");
            cases!(
                c, stringify!($n),
                "try_new" => $n::try_new(d()),
                "to_vector" => bb(n).to_vector()
            );
            cases!(
                c, stringify!($a),
                "try_transform_normal" => bb($a::IDENTITY).try_transform_normal(bb(n))
            );
            let i = $i::new($v::X, $rot);
            cases!(
                c, stringify!($i),
                "new" => $i::new(d(), bb($rot)),
                "inverse" => bb(i).inverse(),
                "to_affine" => bb(i).to_affine(),
                "mul_point" => bb(i) * bb($p::ORIGIN),
                "mul_vector" => bb(i) * d(),
                "mul_isometry" => bb(i) * bb(i),
                "eq" => bb(i) == bb(i),
                "default" => $i::default()
            );
        }};
    }
    maps!(Normal2, Vector2, Point2, Affine2, Isometry2, turn);
    maps!(Normal3, Vector3, Point3, Affine3, Isometry3, q);
    let f = OrthonormalBasis3::from_rotation(q);
    cases!(
        c, "OrthonormalBasis3",
        "try_new" => OrthonormalBasis3::try_new(u(), v(), bb(Vector3::Z)),
        "look_at" => OrthonormalBasis3::look_at(u(), v()),
        "look_at/parallel" => OrthonormalBasis3::look_at(u(), u()),
        "from_rotation" => OrthonormalBasis3::from_rotation(b()),
        "to_rotation" => bb(f).to_rotation(),
        "axes" => bb(f).axes(),
        "to_world" => bb(f).to_world(u()),
        "to_local" => bb(f).to_local(u())
    );
    let p = Projection3::perspective(r(), 1.5, 1., 100.).unwrap();
    let short = Projection3::perspective(r(), 1., 1., 2.).unwrap();
    let infinite = Point3::new(0., 0., 2.);
    assert!(short.unproject(infinite).is_none());
    cases!(
        c, "Projection3",
        "perspective" => Projection3::perspective(r(), bb(1.5), bb(1.), bb(100.)),
        "perspective/zero_aspect" => Projection3::perspective(r(), bb(0.), bb(1.), bb(100.)),
        "orthographic" => Projection3::orthographic(bb(-1.), bb(1.), bb(-1.), bb(1.), bb(1.), bb(10.)),
        "to_matrix4" => bb(p).to_matrix4(),
        "project" => bb(p).project(bb(Point3::new(1., 2., -3.))),
        "project/zero_w" => bb(p).project(bb(Point3::ORIGIN)),
        "unproject" => bb(p).unproject(bb(Point3::ORIGIN)),
        "unproject/zero_w" => bb(short).unproject(bb(infinite))
    );
}
