//! Basis orientation and scale factors exercise
//! the effect of a mapping independently of its stored representation.
//!
//! Extreme coordinates separate a representable scaled result from intermediate
//! values that would overflow if rounded before rotation and scaling finish.

use vonk_math::*;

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

/// Uses intermediate magnitudes too large for single precision but a representable final mapped point.
#[test]
fn uniform_scaling_only_rounds_the_final_rotated_coordinates() {
    let theta = Radians::new(PI / 4.);
    let large = 0.6 * f32::MAX;
    let a = Similarity2::new(Vector2::ZERO, Rotation2::try_new(theta).unwrap(), 2.);
    let expected = 0.6 * std::f32::consts::SQRT_2;
    let xy = a * Vector2::new(large, 0.);
    assert!((xy / f32::MAX).approx_eq(Vector2::splat(expected)));

    let inverse = Similarity2::new(Vector2::splat(f32::MAX), a.rotation, 2.)
        .try_inverse()
        .unwrap();
    assert!((inverse.translation.x / f32::MAX).approx_eq(-std::f32::consts::FRAC_1_SQRT_2));
}
