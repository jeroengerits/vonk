//! Unequal dimensions expose swapped axes during array and vector conversion.
//! Negative extents are preserved, and depth alone can make a volume empty.

use vonk_math::{Size2, Size3, Vector2, Vector3};

mod size2 {
    use super::*;

    /// Uses unequal extents to detect a swapped width and height.
    #[test]
    fn pixel_dimensions_keep_width_before_height() {
        const FRAME: Size2<u32> = Size2::new(1920, 1080);
        assert_eq!((FRAME.width, FRAME.height), (1920, 1080));
        assert_eq!(FRAME.to_array(), [1920, 1080]);
        assert!(!FRAME.is_empty());
        assert!(Size2::<u32>::default().is_empty());
    }

    /// Distinguishes storing a signed extent from treating it as a nonempty size.
    #[test]
    fn negative_dimensions_are_preserved_and_empty() {
        let size = Size2::from_array([-2, 4]);
        assert_eq!(size.width, -2);
        assert!(size.is_empty());
        assert!(Size2::new(3.0, f64::NAN).is_empty());
    }

    /// Checks the correspondence of vector components to planar dimensions.
    #[test]
    fn vector_components_map_to_dimensions() {
        let v = Vector2::new(2.5, 0.25);
        let size: Size2 = Size2::from_vector(v);
        assert_eq!(size, Size2::new(2.5, 0.25));
        assert_eq!(size.to_vector(), v);
    }
}

mod size3 {
    use super::*;

    /// Uses a collapsed third dimension to exercise spatial emptiness.
    #[test]
    fn depth_participates_in_emptiness() {
        let size = Size3::from_array([2_u16, 3, 4]);
        assert_eq!((size.width, size.height, size.depth), (2, 3, 4));
        assert!(!size.is_empty());
        assert!(Size3::new(1, 2, 0).is_empty());
        assert!(Size3::new(1., -2., 3.).is_empty());
        assert!(Size3::new(f32::NAN, 2., 3.).is_empty());
    }

    /// Reconstructs extents from a vector with distinguishable axes.
    #[test]
    fn vector_conversion_preserves_axis_order() {
        let v = Vector3::new(2.5, 0.25, 4.);
        let size: Size3 = Size3::from_vector(v);
        assert_eq!(size.to_array(), [2.5, 0.25, 4.]);
        assert_eq!(size.to_vector(), v);
    }
}

#[test]
fn float_extents_preserve_order_and_require_two_positive_axes() {
    let area = Size2::from_array([1.25_f32, 2.5]);
    assert_eq!((area.width, area.height), (1.25, 2.5));
    assert_eq!(Size2::new(1.25_f32, 2.5).to_array(), [1.25, 2.5]);
    assert!(!area.is_empty());
    for invalid in [0., -1., f32::NAN] {
        assert!(Size2::new(invalid, 2.5).is_empty());
        assert!(Size2::new(1.25, invalid).is_empty());
    }
    assert!(!Size2::new(f32::INFINITY, 2.5).is_empty());
    let volume = Size3::from_array([1.25_f32, 2.5, 3.75]);
    assert_eq!(
        (volume.width, volume.height, volume.depth),
        (1.25, 2.5, 3.75)
    );
}
