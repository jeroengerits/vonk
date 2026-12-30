//! Basis orientation, equivalent quaternion signs and scale factors exercise
//! the effect of a mapping independently of its stored representation.
//!
//! Extreme coordinates separate a representable scaled result from intermediate
//! values that would overflow if rounded before rotation and scaling finish.

use vonk_math::*;

#[test]
fn nonuniform_offsets_separate_local_and_world_axes() {
    macro_rules! check {
        ($v:ident,$n:ident,$basis:ident,$iso:ident,$scale:ident,$sim:ident,$translation:ident,$point:ident,$a:expr,$r:expr,$matrix:expr,$norm:expr) => {{
            let a = $a;
            let r = $r;
            let m = $matrix;
            let n = $n::try_new(a).unwrap();
            assert!(n.to_vector().approx_eq(a / $norm));
            assert!($n::try_new($v::ZERO).is_none());
            let basis = $basis::from_rotation(r);
            assert_eq!(basis.to_rotation(), r);
            for (got, want) in basis.axes().into_iter().zip(m.transpose().rows) {
                assert!(got.approx_eq(want));
            }
            assert!(basis.to_world(a).approx_eq(m * a));
            assert!(basis.to_local(a).approx_eq(m.transpose() * a));
            let pose = $iso::new(a, r);
            let image = a + m * $v::X;
            assert!(pose.to_affine().$point($v::X).approx_eq(image));
            assert!(pose.inverse().to_affine().$point(image).approx_eq($v::X));
            let scale = $scale::new(a);
            assert_eq!(scale.to_affine().$point($v::ONE), a);
            assert!((scale.try_inverse().unwrap() * a).approx_eq($v::ONE));
            assert!($scale::new($v::X).try_inverse().is_none());
            let similarity = $sim::new(a, r, 0.5);
            let image = a + 0.5 * (m * $v::X);
            assert!(similarity.to_affine().$point($v::X).approx_eq(image));
            assert!(
                similarity
                    .try_inverse()
                    .unwrap()
                    .to_affine()
                    .$point(image)
                    .approx_eq($v::X)
            );
            let shift = $translation::new(a);
            assert_eq!(shift.to_affine().$point($v::X), a + $v::X);
            assert_eq!(shift.inverse().to_affine().$point(a), $v::ZERO);
        }};
    }
    check!(
        Vector2,
        Normal2,
        OrthonormalBasis2,
        Isometry2,
        Scale2,
        Similarity2,
        Translation2,
        transform_point2,
        Vector2::new(1.25, 2.5),
        Rotation2::try_new(Radians::new(0.3)).unwrap(),
        Matrix2::from_rotation(0.3),
        7.8125_f32.sqrt()
    );
    check!(
        Vector3,
        Normal3,
        OrthonormalBasis3,
        Isometry3,
        Scale3,
        Similarity3,
        Translation3,
        transform_point3,
        Vector3::new(1.25, 2.5, 3.75),
        UnitQuaternion::from_rotation_y(Radians::new(0.2)),
        Matrix3::from_rotation_y(0.2),
        21.875_f32.sqrt()
    );
    let (x, y) = (Vector2::X, Vector2::Y);
    assert_eq!(OrthonormalBasis2::try_new(x, y).unwrap().axes(), [x, y]);
    assert!(OrthonormalBasis2::try_new(x, -y).is_none());
    assert_eq!(
        Shear2::new(0.5).to_affine().transform_vector2(y),
        y + 0.5 * x
    );
    let shear = Shear2::new(0.25);
    assert_eq!(shear.to_affine().transform_vector2(y), y + 0.25 * x);
    assert_eq!(
        shear.inverse().to_affine().transform_vector2(y),
        y - 0.25 * x
    );
    let (x, y, z) = (Vector3::X, Vector3::Y, Vector3::Z);
    assert_eq!(
        OrthonormalBasis3::try_new(x, y, z).unwrap().axes(),
        [x, y, z]
    );
    assert!(OrthonormalBasis3::try_new(x, y, -z).is_none());
    let view = OrthonormalBasis3::look_at(z, y).unwrap();
    assert_eq!(view.axes(), [-x, y, -z]);
    let shear = Shear3::new(0.1, 0.2, 0.3);
    assert_eq!(shear.to_affine().transform_vector3(y), y + 0.1 * x);
    assert_eq!(
        shear.to_affine().transform_vector3(z),
        Vector3::new(0.2, 0.3, 1.)
    );
    assert!(
        shear
            .inverse()
            .to_affine()
            .transform_vector3(z)
            .approx_eq(Vector3::new(-0.17, -0.3, 1.))
    );
}

/// Checks the planar basis using its action on local coordinate directions.
#[test]
fn planar_basis_preserves_orientation_and_maps_local_axes_to_world_axes() {
    let f = OrthonormalBasis2::try_new(Vector2::Y, -Vector2::X).unwrap();
    let [x, y] = f.axes();
    assert!(x.approx_eq(Vector2::Y));
    assert!(y.approx_eq(-Vector2::X));
    assert!(f.to_world(Vector2::ONE).approx_eq(Vector2::new(-1., 1.)));
    let rotated = OrthonormalBasis2::from_rotation(f.to_rotation());
    assert!(rotated.to_world(Vector2::X).approx_eq(Vector2::Y));
    assert!(f.to_local(Vector2::Y).approx_eq(Vector2::X));
    assert!(OrthonormalBasis2::try_new(Vector2::X, -Vector2::Y).is_none());
}

/// Exercises validity of rigid transforms and equivalent representatives of a rotation.
#[test]
fn rigid_validation_and_equivalent_signs() {
    let r = Rotation3::from_rotation_z(Radians::new(PI / 2.));
    let i = Isometry3::new(Vector3::Y, r);
    let d = DualQuaternion::try_from_isometry(i).unwrap();
    let e = DualQuaternion::try_new(-d.real(), -d.dual()).unwrap();
    let p = Point3::from_vector(Vector3::X);
    assert!((e * Vector3::X).approx_eq(Vector3::Y));
    assert!(d.to_isometry().translation.approx_eq(Vector3::Y));
    assert!((e * p).approx_eq(Point3::new(0., 2., 0.)));
    assert!((d.inverse().unwrap() * (d * p)).approx_eq(p));
    assert!((d.try_compose(e).unwrap() * p).approx_eq(i * (i * p)));
    assert!(DualQuaternion::try_new(d.real(), d.real()).is_none());
}

macro_rules! scaling {
    ($sim:ident,$scale:ident,$v:ident,$p:ident,$r:expr) => {
        /// Distinguishes uniform similarity scaling from scaling in independent axes.
        #[test]
        fn similarity_and_axis_scale() {
            let s = $sim::new($v::Y, $r, -2.);
            let p = $p::from_vector($v::X);
            assert!((s.try_inverse().unwrap() * (s * p)).approx_eq(p));
            assert!(((s * s) * p).approx_eq(s * (s * p)));
            assert!((s * p).approx_eq(s.to_affine().transform_point(p)));
            assert!($scale::new($v::X).try_inverse().is_none());
            assert!($sim::new($v::Y, $r, 0.).try_inverse().is_none());
            let a = $scale::new(-2. * $v::ONE);
            assert_eq!((a * a) * $v::Y, 4. * $v::Y);
            assert_eq!(
                a.to_affine().transform_point(p),
                $p::from_vector(-2. * $v::X)
            );
            assert_eq!(a.try_inverse().unwrap() * (a * p), p);
        }
    };
}
mod plane {
    //! An oblique planar rotation mixes both scaled axes before translation.

    use super::*;
    scaling!(
        Similarity2,
        Scale2,
        Vector2,
        Point2,
        Rotation2::try_new(Radians::new(0.5)).unwrap()
    );
}

mod space {
    //! Rotation about Y mixes the X and Z components while preserving the Y axis.

    use super::*;
    scaling!(
        Similarity3,
        Scale3,
        Vector3,
        Point3,
        Rotation3::from_rotation_y(Radians::new(0.5))
    );
}

/// Uses intermediate magnitudes too large for single precision but a representable final mapped point.
#[test]
fn uniform_scaling_only_rounds_the_final_rotated_coordinates() {
    let theta = Radians::new(PI / 4.);
    let large = 0.6 * f32::MAX;
    let a = Similarity2::new(Vector2::ZERO, Rotation2::try_new(theta).unwrap(), 2.);
    let b = Similarity3::new(Vector3::ZERO, Rotation3::from_rotation_z(theta), 2.);
    let expected = 0.6 * std::f32::consts::SQRT_2;
    let xy = a * Vector2::new(large, 0.);
    let xyz = b * Vector3::new(large, 0., 0.);
    assert!((xy / f32::MAX).approx_eq(Vector2::splat(expected)));
    assert!((xyz / f32::MAX).approx_eq(Vector3::new(expected, expected, 0.)));

    let inverse = Similarity2::new(Vector2::splat(f32::MAX), a.rotation, 2.)
        .try_inverse()
        .unwrap();
    assert!((inverse.translation.x / f32::MAX).approx_eq(-std::f32::consts::FRAC_1_SQRT_2));
}
