//! Unequal dimensions expose swapped axes during array and vector conversion.

use vonk_math::{Size2, Vector2};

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
