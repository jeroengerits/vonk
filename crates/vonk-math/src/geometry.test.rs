//! Geometric invariants under changes of frame, affine maps and projection.
//!
//! Perpendicularity gives a check on normals independent of how the
//! inverse transpose is computed.
//!
//! Near and far plane samples fix the depth convention. Points whose inverse
//! projection has zero homogeneous weight cannot represent a finite position.

use vonk_math::*;
const TOLERANCE: f32 = 1e-6;

#[path = "../tests/support/maps.rs"]
mod maps;

macro_rules! check_order {
    ($map:expr, $v:ident, $p:ident, $r:expr, $next:expr, $raw:ident, $dir:ident, $normal:ident) => {{
        let m = $map;
        let (x, y) = ($v::X, $v::Y);
        let point = $p::from_vector(x);
        assert_eq!(m.$raw(x), 3. * x);
        assert_eq!(m.$dir(x), 2. * x);
        assert_eq!(m.transform_point(point).to_vector(), 3. * x);
        assert_eq!(m.transform_vector(x), 2. * x);
        let n = $normal::try_new(x + y).unwrap();
        let transformed = m.transform_normal(n).unwrap().to_vector();
        assert!(transformed.abs_diff_eq((3. * x + 2. * y) / 13_f32.sqrt(), TOLERANCE));
        assert_eq!(m.then($next).$raw(x), 6. * x + y);
        assert_eq!(m.pre_translate(x).$raw(x), 5. * x);
        assert_eq!(m.then_translate(x).$raw(x), 4. * x);
        assert_eq!(m.pre_scale(2. * $v::ONE).$raw(x), 5. * x);
        assert_eq!(m.then_scale(2. * $v::ONE).$raw(x), 6. * x);
        assert!(m.pre_rotate($r).$raw(x).abs_diff_eq(x + 3. * y, TOLERANCE));
        assert!(m.then_rotate($r).$raw(x).abs_diff_eq(3. * y, TOLERANCE));
    }};
}

#[test]
fn planar_order_preserves_translation_and_inverse_transpose() {
    let t = maps::planar();
    let a = Affine2::new(Matrix2::from_diagonal(Vector2::new(2., 3.)), Vector2::X);
    assert_eq!(
        t,
        Transform2::new(Vector2::X, Radians::ZERO, Vector2::new(2., 3.))
    );
    assert_eq!(t.to_affine(), a);
    let r = Radians::new(PI / 2.);
    let angle = Radians::new(0.5);
    let scale = Vector2::new(1.25, 2.5);
    let constructed = Transform2::new(Vector2::X, angle, scale);
    assert_eq!(
        (
            constructed.translation,
            constructed.rotation,
            constructed.scale
        ),
        (Vector2::X, angle, scale)
    );
    let next = Affine2::new(Matrix2::IDENTITY * 2., Vector2::Y);
    check_order!(
        t,
        Vector2,
        Point2,
        r,
        next,
        transform_point2,
        transform_vector2,
        Normal2
    );
    check_order!(
        a,
        Vector2,
        Point2,
        r,
        next,
        transform_point2,
        transform_vector2,
        Normal2
    );
    let n = Normal2::try_new(Vector2::ONE).unwrap();
    assert_eq!(a.try_transform_normal(n), a.transform_normal(n));
    let m = a.to_matrix3();
    assert_eq!(m.to_array(), [[2., 0., 1.], [0., 3., 0.], [0., 0., 1.]]);
    assert_eq!(m.transform_point2(Vector2::ONE), Vector2::new(3., 3.));
    assert_eq!(m.transform_vector2(Vector2::ONE), Vector2::new(2., 3.));
    assert_eq!(
        m.transform_point(Point2::from_vector(Vector2::X)),
        Point2::new(3., 0.)
    );
    assert_eq!(m.transform_vector(Vector2::ONE), Vector2::new(2., 3.));
    assert_eq!(m.transform_normal(n), a.transform_normal(n));
    let scaled = Transform2::new(Vector2::X, Radians::new(0.5), Vector2::new(2., -3.));
    let p = Vector2::new(2., -3.);
    let (s, c) = 0.5_f32.sin_cos();
    let image = Vector2::new(1. + 4. * c - 9. * s, 4. * s + 9. * c);
    assert!(scaled.transform_point2(p).abs_diff_eq(image, TOLERANCE));
    assert!(
        scaled
            .to_affine()
            .try_inverse()
            .unwrap()
            .transform_point2(image)
            .abs_diff_eq(p, TOLERANCE)
    );
}

#[test]
fn spatial_order_preserves_depth_and_inverse_transpose() {
    let t = maps::spatial();
    let a = Affine3::new(Matrix3::from_diagonal(Vector3::new(2., 3., 4.)), Vector3::X);
    assert_eq!(
        t,
        Transform3::new(
            Vector3::X,
            UnitQuaternion::IDENTITY,
            Vector3::new(2., 3., 4.)
        )
    );
    assert_eq!(t.to_affine(), a);
    let r = UnitQuaternion::from_rotation_z(Radians::new(PI / 2.));
    let angle = UnitQuaternion::from_rotation_z(Radians::new(0.5));
    let scale = Vector3::new(1.25, 2.5, 3.75);
    let constructed = Transform3::new(Vector3::X, angle, scale);
    assert_eq!(
        (
            constructed.translation,
            constructed.rotation,
            constructed.scale
        ),
        (Vector3::X, angle, scale)
    );
    let next = Affine3::new(Matrix3::IDENTITY * 2., Vector3::Y);
    check_order!(
        t,
        Vector3,
        Point3,
        r,
        next,
        transform_point3,
        transform_vector3,
        Normal3
    );
    check_order!(
        a,
        Vector3,
        Point3,
        r,
        next,
        transform_point3,
        transform_vector3,
        Normal3
    );
    let n = Normal3::try_new(Vector3::X + Vector3::Y).unwrap();
    assert_eq!(a.try_transform_normal(n), a.transform_normal(n));
    let m = a.to_matrix4();
    assert_eq!(
        m.to_array(),
        [
            [2., 0., 0., 1.],
            [0., 3., 0., 0.],
            [0., 0., 4., 0.],
            [0., 0., 0., 1.]
        ]
    );
    let image = Vector3::new(3., 3., 4.);
    assert_eq!(m.transform_point3(Vector3::ONE), image);
    assert_eq!(m.transform_vector3(Vector3::ONE), Vector3::new(2., 3., 4.));
    assert_eq!(
        m.transform_point(Point3::from_vector(Vector3::X)),
        Point3::new(3., 0., 0.)
    );
    assert_eq!(m.transform_vector(Vector3::ONE), Vector3::new(2., 3., 4.));
    assert_eq!(m.transform_normal(n), a.transform_normal(n));
    assert_eq!(
        a.try_inverse().unwrap().transform_point3(image),
        Vector3::ONE
    );
}

#[test]
fn off_axis_projection_round_trips_with_nonzero_weight() {
    let narrow = Projection3::perspective(Radians::new(0.5), 0.5, 0.1, 100.).unwrap();
    let edge = narrow
        .project(Point3::new(0.5, 1., -1.))
        .unwrap()
        .to_vector();
    assert!((edge.x - 1. / 0.25_f32.tan()).abs() <= TOLERANCE);
    assert_eq!(edge.x, edge.y);
    let ortho = Projection3::orthographic(-1., 1., -1., 1., 0.1, 100.).unwrap();
    assert!(
        ortho
            .project(Point3::new(-1., 1., -0.1))
            .unwrap()
            .approx_eq(Point3::new(-1., 1., 0.))
    );
    assert!(
        ortho
            .project(Point3::new(1., -1., -100.))
            .unwrap()
            .approx_eq(Point3::new(1., -1., 1.))
    );
    let projection = Projection3::perspective(Radians::new(1.), 1.5, 0.1, 50.).unwrap();
    let point = Point3::new(0.125, -0.25, -0.5);
    let clip = projection.to_matrix4() * point.to_vector().extend(1.);
    assert_eq!(clip.w, 0.5);
    let projected = projection.project(point).unwrap();
    let f = 1. / 0.5_f32.tan();
    assert!(projected.approx_eq(Point3::new(f / 6., -f / 2., 40. / 49.9)));
    assert!(projection.unproject(projected).unwrap().approx_eq(point));
    assert_eq!(projection.project(Point3::new(1., 0., 0.)), None);
}
macro_rules! geometry {
    ($iso:ident,$v:ident,$n:ident,$p:ident,$a:ident,$m:ident,$dir:ident,$rot:expr,$linear:expr) => {
        /// Checks transformed normals against transformed tangents instead of assuming equal maps.
        #[test]
        fn normal_and_tangent_remain_perpendicular() {
            let a = $a::new($linear, $v::ONE);
            let n = $n::try_new($v::X).unwrap();
            let out = a.try_transform_normal(n).unwrap().to_vector();
            assert!(out.dot(a.$dir($v::Y)).abs() < TOLERANCE);
            assert!(out.length().approx_eq(1.));
            assert!(
                $a::new($m::ZERO, $v::ZERO)
                    .try_transform_normal(n)
                    .is_none()
            );
        }
        /// Compares a rigid composition and its inverse with sequential application.
        #[test]
        fn rigid_composition_and_inverse() {
            let f = $iso::new($v::X, $rot);
            let g = $iso::new($v::Y, Default::default());
            let p = $p::from_vector($v::ONE);
            assert!(((f * g) * p).approx_eq(f * (g * p)));
            assert!(!((f * g) * p).approx_eq((g * f) * p));
            assert!((f.inverse() * (f * p)).approx_eq(p));
            assert!(
                (f * p)
                    .distance(f * $p::ORIGIN)
                    .approx_eq(p.distance($p::ORIGIN))
            );
            assert!((f * p).approx_eq(f.to_affine().transform_point(p)));
        }
    };
}
mod plane {
    //! Unequal scales and shear separate the tangent and normal transformation rules.

    use super::*;
    geometry!(
        Isometry2,
        Vector2,
        Normal2,
        Point2,
        Affine2,
        Matrix2,
        transform_vector2,
        Rotation2::try_new(Radians::new(1.)).unwrap(),
        Matrix2::from_array([[2., 1.], [0., 3.]])
    );
}

mod space {
    //! A Z reflection changes handedness while the XY shear changes tangent directions.

    use super::*;
    geometry!(
        Isometry3,
        Vector3,
        Normal3,
        Point3,
        Affine3,
        Matrix3,
        transform_vector3,
        Rotation3::from_rotation_z(Radians::new(1.)),
        Matrix3::from_array([[2., 1., 0.], [0., 3., 0.], [0., 0., -1.]])
    );
}

/// Checks frame orientation against the intended viewing direction.
#[test]
fn frame_and_look_direction() {
    let f = OrthonormalBasis3::look_at(Vector3::X, Vector3::Y).unwrap();
    let [x, y, z] = f.axes();
    assert!(x.approx_eq(Vector3::Z));
    assert!(y.approx_eq(Vector3::Y));
    assert!(z.approx_eq(-Vector3::X));
    let rotated = OrthonormalBasis3::from_rotation(f.to_rotation());
    assert!(rotated.to_world(Vector3::X).approx_eq(Vector3::Z));
    assert!(f.to_world(-Vector3::Z).approx_eq(Vector3::X));
    assert!(f.to_local(Vector3::Y).approx_eq(Vector3::Y));
    assert!(Rotation3::look_at(Vector3::X, Vector3::X).is_none());
    assert!(OrthonormalBasis3::try_new(Vector3::X, Vector3::Y, -Vector3::Z).is_none());
}

/// Projects depth boundary points and checks homogeneous division.
#[test]
fn depth_boundaries_and_division() {
    let p = Projection3::perspective(Radians::new(PI / 2.), 2., 1., 4.).unwrap();
    let o = Projection3::orthographic(-2., 2., -1., 1., 1., 4.).unwrap();
    let clip = Vector4::new(0., 0., -4., 1.);
    assert!((p.to_matrix4() * clip).approx_eq(Vector4::new(0., 0., 4., 4.)));
    assert!((o.to_matrix4() * clip).approx_eq(Vector4::new(0., 0., 1., 1.)));
    for m in [p, o] {
        let a = Point3::new(2., 1., -1.);
        let b = m.project(a).unwrap();
        assert!(b.approx_eq(Point3::new(1., 1., 0.)));
        assert!(m.unproject(b).unwrap().approx_eq(a));
        assert!(m.project(Point3::new(0., 0., -4.)).unwrap().z.approx_eq(1.));
        assert!(m.project(Point3::new(0., 0., f32::NAN)).is_none());
    }
    assert!(p.project(Point3::ORIGIN).is_none());
    assert!(Projection3::perspective(Radians::ZERO, 1., 1., 2.).is_none());
    assert!(Projection3::orthographic(0., 1., 0., 1., 2., 1.).is_none());
}

/// Distinguishes invalid projection volumes from points with no finite unprojection.
#[test]
fn invalid_frusta_and_infinite_unprojection_are_rejected() {
    let fov = Radians::new(PI / 2.);
    for aspect in [0., -1., f32::INFINITY, f32::NAN] {
        assert!(Projection3::perspective(fov, aspect, 1., 2.).is_none());
    }
    for angle in [PI, -1., f32::NAN] {
        assert!(Projection3::perspective(Radians::new(angle), 1., 1., 2.).is_none());
    }
    assert!(Projection3::perspective(fov, 1., 0., 2.).is_none());
    assert!(Projection3::orthographic(0., 0., -1., 1., 0., 2.).is_none());
    let p = Projection3::perspective(fov, 1., 1., 2.).unwrap();
    // At depth two the inverse produces w = 1 - depth/2 = 0.
    assert!(p.unproject(Point3::new(0., 0., 2.)).is_none());
    assert!(p.unproject(Point3::new(0., 0., f32::INFINITY)).is_none());
}
