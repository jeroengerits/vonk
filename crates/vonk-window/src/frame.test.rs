mod frame;

use frame::{Frame, Viewport};
use vonk_window::Error;

#[test]
fn rejects_empty_or_unrepresentable_dimensions() {
    for (width, height) in [(0, 1), (1, 0), (u32::MAX, 1), (1, u32::MAX), (1 << 30, 2)] {
        assert!(matches!(Frame::new(width, height), Err(Error::Dimensions)));
    }
}

#[test]
fn requires_exactly_three_bytes_per_pixel() {
    #[cfg(feature = "gpu")]
    assert_eq!(Frame::new(8, 6).unwrap().size(), (8, 6));
    let frame = Frame::new(3, 2).unwrap();
    assert_eq!(frame.pitch(), 9);
    assert!(frame.check(&[0; 18]).is_ok());
    for actual in [0, 17, 19] {
        assert_eq!(
            frame.check(&vec![0; actual]),
            Err(Error::FrameLength {
                expected: 18,
                actual
            })
        );
    }
}

#[test]
fn centers_the_largest_fitting_viewport_with_odd_padding() {
    let frame = Frame::new(4, 3).unwrap();
    assert_eq!(
        frame.viewport((13, 6)),
        Some(Viewport {
            x: 2,
            y: 0,
            width: 8,
            height: 6
        })
    );
    assert_eq!(
        frame.viewport((8, 11)),
        Some(Viewport {
            x: 0,
            y: 2,
            width: 8,
            height: 6
        })
    );
    assert_eq!(
        frame.viewport((1, 1)),
        Some(Viewport {
            x: 0,
            y: 0,
            width: 1,
            height: 1
        })
    );
}

#[test]
fn empty_drawable_suspends_rendering_and_pointer_mapping() {
    let frame = Frame::new(4, 3).unwrap();
    for size in [(0, 0), (0, 6), (8, 0)] {
        assert_eq!(frame.viewport(size), None);
        assert_eq!(frame.pointer(size, (8, 6), 0, 0), None);
        assert_eq!(frame.pointer((8, 6), size, 0, 0), None);
    }
}

#[test]
fn maps_window_units_via_drawable_pixels_and_excludes_letterbox_edges() {
    let frame = Frame::new(4, 3).unwrap();
    let map = |x, y| frame.pointer((6, 3), (12, 6), x, y);
    assert_eq!(map(1, 0), Some((0, 0)));
    assert_eq!(map(4, 2), Some((3, 2)));
    for (x, y) in [(0, 1), (5, 1), (-1, 0), (1, -1), (1, 3), (i32::MAX, 2)] {
        assert_eq!(map(x, y), None);
    }
    assert_eq!(frame.pointer((8, 8), (12, 12), 4, 0), None);
    assert_eq!(frame.pointer((8, 8), (12, 12), 4, 7), None);
}
