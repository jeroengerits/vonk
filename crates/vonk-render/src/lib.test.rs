use vonk_render::{Canvas, Color, Rect};

const INK: Color = Color::rgb(1, 2, 3);
const BG: [u8; 3] = [0; 3];
const FG: [u8; 3] = [1, 2, 3];

#[test]
fn disk_and_oval_include_their_boundaries_and_clip() {
    let mut disk = Canvas::new(3, 3).unwrap();
    disk.disk(0, 0, 2, INK);
    assert_eq!(
        disk.pixels(),
        [FG, FG, FG, FG, FG, BG, FG, BG, BG].as_flattened()
    );
    let mut oval = Canvas::new(3, 3).unwrap();
    oval.oval(1, 1, 2, 1, INK);
    assert_eq!(
        oval.pixels(),
        [BG, FG, BG, FG, FG, FG, BG, FG, BG].as_flattened()
    );
}

#[test]
fn degenerate_and_extreme_radii_are_bounded_by_visible_rows() {
    let mut c = Canvas::new(3, 2).unwrap();
    c.oval(1, 0, 1, 0, INK);
    c.disk(1, 1, 0, INK);
    c.disk(0, 0, -1, INK);
    c.oval(i32::MIN, 0, i32::MAX, i32::MAX, INK);
    assert_eq!(c.pixels(), [FG, FG, FG, BG, FG, BG].as_flattened());
    c.disk(i32::MAX, 1, i32::MAX, INK);
    assert_eq!(c.pixels(), [FG; 6].as_flattened());
}

#[test]
fn rect_clips_negative_origin() {
    let mut c = Canvas::new(3, 2).unwrap();
    c.rect(-1, 1, 3, 4, INK);
    assert_eq!(c.pixels(), [BG, BG, BG, FG, FG, BG].as_flattened());
}

#[test]
fn clipped_diamond_and_cut_corners() {
    let mut c = Canvas::new(3, 3).unwrap();
    c.diamond(1, 1, 1, INK);
    assert_eq!(
        c.pixels(),
        [BG, FG, BG, FG, FG, FG, BG, FG, BG].as_flattened()
    );
    let mut other = Canvas::new(3, 3).unwrap();
    other.cut_rect(Rect::new(0, 0, 3, 3), 1, INK);
    assert_eq!(c.pixels(), other.pixels());
    c.diamond(i32::MIN, i32::MAX, 0, INK);
    assert_eq!(c.pixels(), other.pixels());
}

#[test]
fn rejects_empty_and_oversized_frames() {
    for (width, height) in [(0, 3), (2, 0), (4097, 4096), (u32::MAX, u32::MAX)] {
        assert!(Canvas::new(width, height).is_err());
    }
}

#[test]
fn clear_reuses_tightly_packed_rgb_storage() {
    let mut canvas = Canvas::new(3, 2).unwrap();
    let storage = canvas.pixels().as_ptr();
    assert_eq!(canvas.pixels(), &[0; 18]);
    canvas.clear(INK);
    assert_eq!(canvas.pixels(), [FG; 6].as_flattened());
    assert_eq!(canvas.pixels().as_ptr(), storage);
}

#[test]
fn fills_clip_at_all_edges_and_overwrite_in_order() {
    let mut canvas = Canvas::new(3, 3).unwrap();
    canvas.fill(Rect::new(-1, -2, 3, 4), INK);
    canvas.fill(Rect::new(1, 1, 3, 3), Color::rgb(4, 5, 6));
    canvas.fill(Rect::new(2, 2, 1, 1), INK);
    let other = [4, 5, 6];
    let expected = [FG, FG, BG, FG, other, other, BG, other, FG];
    assert_eq!(canvas.pixels(), expected.as_flattened());
}

#[test]
fn empty_and_offscreen_fills_leave_storage_untouched() {
    let mut canvas = Canvas::new(2, 2).unwrap();
    for rect in [
        Rect::new(0, 0, 0, 1),
        Rect::new(0, 0, 1, 0),
        Rect::new(2, 0, u32::MAX, 1),
        Rect::new(-2, -2, 2, 2),
        Rect::new(i32::MAX, i32::MIN, u32::MAX, u32::MAX),
    ] {
        canvas.fill(rect, INK);
    }
    assert_eq!(canvas.pixels(), &[0; 12]);
}

#[test]
fn translation_clips_in_wide_coordinates_and_leaves_hud_fixed() {
    let mut canvas = Canvas::new(3, 2).unwrap();
    canvas.fill_translated(Rect::new(3, -1, 2, 1), -2, 2, INK);
    canvas.fill_translated(Rect::new(i32::MIN, 0, u32::MAX, 2), i32::MIN, 0, INK);
    canvas.fill(Rect::new(0, 0, 1, 1), INK);
    assert_eq!(canvas.pixels(), [FG, BG, BG, BG, FG, FG].as_flattened());
    canvas.fill(Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX), INK);
    assert_eq!(canvas.pixels(), [FG; 6].as_flattened());
}
