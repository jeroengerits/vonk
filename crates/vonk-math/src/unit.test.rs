//! A finite nonzero direction remains normalizable even if squaring its
//! components in single precision would underflow or overflow.
//!
//! Equal components isolate the effect of magnitude. Mixed signs catch
//! changes of direction that a unit-length check would miss.

use vonk_math::*;

/// Checks that normalization preserves direction and coordinate order for validated unit types.
#[test]
fn validated_directions_preserve_sign_and_axis_order() {
    let xy = UnitVector2::try_new(Vector2::new(-3., 4.)).unwrap();
    assert!(xy.into_inner().approx_eq(Vector2::new(-0.6, 0.8)));
    let xyzw = UnitVector4::try_new(Vector4::new(2., -2., 2., -2.)).unwrap();
    assert_eq!(xyzw.into_inner(), Vector4::new(0.5, -0.5, 0.5, -0.5));
    assert!(UnitVector3::try_new(Vector3::new(1., f32::INFINITY, 0.)).is_none());
}

/// Separates undefined directions from finite inputs whose raw squared norms overflow or underflow.
#[test]
fn units_reject_invalid_and_normalize_extremes() {
    assert!(UnitVector2::try_new(Vector2::ZERO).is_none());
    assert!(UnitVector4::try_new(Vector4::splat(f32::NAN)).is_none());
    for x in [f32::from_bits(1), 1., f32::MAX] {
        assert!(
            UnitVector3::try_new(Vector3::splat(x))
                .unwrap()
                .into_inner()
                .length()
                .approx_eq(1.)
        );
    }
}
