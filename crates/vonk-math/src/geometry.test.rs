//! Geometric invariants under changes of frame, affine maps and projection.
//!
//! Perpendicularity gives a check on normals independent of how the
//! inverse transpose is computed.
//!
//! Near and far plane samples fix the depth convention. Points whose inverse
//! projection has zero homogeneous weight cannot represent a finite position.

use vonk_math::*;
const TOLERANCE: f32 = 1e-6;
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
