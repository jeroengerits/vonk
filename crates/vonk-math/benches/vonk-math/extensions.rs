//! Complex arithmetic, intervals, coordinate conversions and geometric maps.
//!
//! Separate cases for invalid inputs isolate the cost of rejecting them
//! from the cost of constructing a valid result.
//!
//! A barycentric signed-area case starts with supplied areas, while triangle
//! construction also has to derive them from positions.

use super::*;
/// Registers operations on the additional math types outside the basic vector and matrix families.
pub(super) fn run(c: &mut Criterion) {
    let z = Complex::new(1., -2.);
    cases!(
        c, "Complex",
        "new" => Complex::new(bb(1.), bb(2.)),
        "add" => bb(z) + bb(z),
        "sub" => bb(z) - bb(z),
        "neg" => -bb(z),
        "mul" => bb(z) * bb(z),
        "try_div" => bb(z).try_div(bb(z)),
        "try_div/zero" => bb(z).try_div(bb(Complex::default())),
        "argument" => bb(z).argument(),
        "magnitude" => bb(z).magnitude(),
        "conjugate" => bb(z).conjugate()
    );
    compare!(c, "Complex", z, "abs_diff_eq");
    let i = Interval::try_new(-1., 3.).unwrap();
    let t = UnitInterval::try_new(0.5).unwrap();
    cases!(
        c, "Interval",
        "try_new" => Interval::try_new(bb(-1.), bb(2.)),
        "try_new/reversed" => Interval::try_new(bb(2.), bb(-1.)),
        "bounds" => bb(i).bounds(),
        "contains" => bb(i).contains(bb(1.)),
        "clamp" => bb(i).clamp(bb(5.)),
        "intersection" => bb(i).intersection(bb(i))
    );
    cases!(
        c, "UnitInterval",
        "try_new" => UnitInterval::try_new(bb(0.5)),
        "try_new/outside" => UnitInterval::try_new(bb(-1.)),
        "saturate" => UnitInterval::saturate(bb(2.)),
        "get" => bb(t).get()
    );
    compare!(c, "Interval", i, "abs_diff_eq");
    compare!(c, "UnitInterval", t, "abs_diff_eq");
    let v = Vector2::new(3., 4.);
    let a = Radians::new(0.4);
    let r = Rotation2::try_new(a).unwrap();
    let f = OrthonormalBasis2::from_rotation(r);
    cases!(
        c, "OrthonormalBasis2",
        "try_new" => OrthonormalBasis2::try_new(bb(Vector2::X), bb(Vector2::Y)),
        "try_new/parallel" => OrthonormalBasis2::try_new(bb(v), bb(v)),
        "from_rotation" => OrthonormalBasis2::from_rotation(bb(r)),
        "to_rotation" => bb(f).to_rotation(),
        "axes" => bb(f).axes(),
        "to_world" => bb(f).to_world(bb(v)),
        "to_local" => bb(f).to_local(bb(v))
    );
    let u = Vector3::ONE;
    let q = Rotation3::from_rotation_z(a);
    let iso = Isometry3::new(u, q);
    let d = DualQuaternion::try_from_isometry(iso).unwrap();
    let (re, du) = (d.real(), d.dual());
    cases!(
        c, "DualQuaternion",
        "try_new" => DualQuaternion::try_new(bb(re), bb(du)),
        "try_new/invalid" => DualQuaternion::try_new(bb(re), bb(re)),
        "try_from_isometry" => DualQuaternion::try_from_isometry(bb(iso)),
        "real" => bb(d).real(),
        "dual" => bb(d).dual(),
        "to_isometry" => bb(d).to_isometry(),
        "inverse" => bb(d).inverse(),
        "try_compose" => bb(d).try_compose(bb(d)),
        "mul_point" => bb(d) * bb(Point3::ORIGIN),
        "mul_vector" => bb(d) * bb(u)
    );
    macro_rules! family {
        ($sim:ident, $scale:ident, $h:ident, $v:ident, $p:ident, $m:ident, $rot:expr) => {
            let v = $v::ONE*2.;
            let p = $p::from_vector(v);
            let h = $h::from_point(p);
            let j = $h::from_direction(v);
            let s = $scale::new(v);
            let b = $sim::new(v, $rot, -2.);
            let z = $scale::new($v::ZERO);
            let w = $sim::new(v, $rot, 0.);
            cases!(
                c, stringify!($scale),
                "new" => $scale::new(bb(v)),
                "mul" => bb(s) * bb(s),
                "mul_point" => bb(s) * bb(p),
                "mul_vector" => bb(s) * bb(v),
                "try_inverse" => bb(s).try_inverse(),
                "try_inverse/singular" => bb(z).try_inverse(),
                "to_affine" => bb(s).to_affine()
            );
            cases!(
                c, stringify!($sim),
                "new" => $sim::new(bb(v), bb($rot), bb(2.)),
                "mul" => bb(b) * bb(b),
                "mul_point" => bb(b) * bb(p),
                "mul_vector" => bb(b) * bb(v),
                "try_inverse" => bb(b).try_inverse(),
                "try_inverse/singular" => bb(w).try_inverse(),
                "to_affine" => bb(b).to_affine()
            );
            cases!(
                c, stringify!($h),
                "new" => $h::new(bb(v), bb(2.)),
                "from_point" => $h::from_point(bb(p)),
                "from_direction" => $h::from_direction(bb(v)),
                "try_point" => bb(h).try_point(),
                "try_point/zero_w" => bb(j).try_point(),
                "try_direction" => bb(j).try_direction(),
                "to_vector" => bb(h).to_vector(),
                "transform" => bb($m::IDENTITY) * bb(h)
            );
            compare!(c, stringify!($h), h, "abs_diff_eq");
        };
    }
    family!(
        Similarity2,
        Scale2,
        Homogeneous2,
        Vector2,
        Point2,
        Matrix3,
        r
    );
    family!(
        Similarity3,
        Scale3,
        Homogeneous3,
        Vector3,
        Point3,
        Matrix4,
        q
    );
    let p = Polar::from_cartesian(v).unwrap();
    let s = Spherical::from_cartesian(u).unwrap();
    let y = Cylindrical::from_cartesian(u).unwrap();
    cases!(
        c, "Polar",
        "try_new" => Polar::try_new(bb(1.), bb(a)),
        "try_new/negative" => Polar::try_new(bb(-1.), bb(a)),
        "from_cartesian" => Polar::from_cartesian(bb(v)),
        "to_cartesian" => bb(p).to_cartesian(),
        "radius" => bb(p).radius(),
        "angle" => bb(p).angle()
    );
    cases!(
        c, "Spherical",
        "try_new" => Spherical::try_new(bb(2.), bb(a), bb(a)),
        "from_cartesian" => Spherical::from_cartesian(bb(u)),
        "to_cartesian" => bb(s).to_cartesian(),
        "radius" => bb(s).radius(),
        "azimuth" => bb(s).azimuth(),
        "elevation" => bb(s).elevation()
    );
    cases!(
        c, "Cylindrical",
        "try_new" => Cylindrical::try_new(bb(p), bb(2.)),
        "from_cartesian" => Cylindrical::from_cartesian(bb(u)),
        "to_cartesian" => bb(y).to_cartesian(),
        "height" => bb(y).height(),
        "planar" => bb(y).planar()
    );
    let x = Point2::new(1., 0.);
    let y = Point2::new(0., 2.);
    let o = Point2::ORIGIN;
    let b = Barycentric::try_new(0.2, 0.3).unwrap();
    cases!(
        c, "Barycentric",
        "try_new" => Barycentric::try_new(bb(0.3), bb(0.5)),
        "try_from_signed_areas" => Barycentric::try_from_signed_areas(bb([1., 1., 2.]), bb(4.)),
        "try_from_triangle" => Barycentric::try_from_triangle(bb(x), bb(o), bb(x), bb(y)),
        "try_from_triangle/degenerate" => Barycentric::try_from_triangle(bb(y), bb(o), bb(x), bb(x)),
        "weights" => bb(b).weights(),
        "interpolate" => bb(b).interpolate(bb(2.), bb(4.), bb(5.))
    );
    compare!(c, "Barycentric", b, "abs_diff_eq");
}
