use vonk_render::{Canvas, Color, Rect};

const INK: Color = Color::rgb(1, 2, 3);
const BG: [u8; 3] = [0; 3];
const FG: [u8; 3] = [1, 2, 3];

#[test]
fn clipped_shapes_match_the_full_rgb_footprint() {
    let ink = Color::rgb(10, 20, 30);
    assert_eq!(ink.channels(), [10, 20, 30]);
    let rect = Rect::new(-4, 8, 64, 32);
    assert_eq!(rect.parts(), (-4, 8, 64, 32));
    let mut canvas = Canvas::new(320, 240).unwrap();
    assert_eq!(canvas.size(), (320, 240));
    assert_eq!(canvas.pixels().len(), 320 * 240 * 3);
    assert!(canvas.pixels().iter().all(|&b| b == 0));
    canvas.clear(ink);
    assert!(
        canvas
            .pixels()
            .as_chunks::<3>()
            .0
            .iter()
            .all(|&p| p == [10, 20, 30])
    );
    let mut check = |draw: fn(&mut Canvas, Rect, Color), inside: fn(i32, i32) -> bool| {
        canvas.clear(Color::rgb(7, 9, 11));
        draw(&mut canvas, rect, ink);
        for (i, &pixel) in canvas.pixels().as_chunks::<3>().0.iter().enumerate() {
            let (x, y) = ((i % 320) as i32, (i / 320) as i32);
            let expected = if inside(x, y) {
                [10, 20, 30]
            } else {
                [7, 9, 11]
            };
            assert_eq!(pixel, expected, "pixel ({x}, {y})");
        }
    };
    let clipped = |x, y| x < 60 && (8..40).contains(&y);
    check(|c, r, i| c.fill(r, i), clipped);
    check(|c, _, i| c.rect(-4, 8, 64, 32, i), clipped);
    check(
        |c, r, i| c.fill_translated(r, 10, 5, i),
        |x, y| (6..70).contains(&x) && (13..45).contains(&y),
    );
    check(
        |c, r, i| c.cut_rect(r, 4, i),
        |x, y| (x < 56 && (8..40).contains(&y)) || (x < 60 && (12..36).contains(&y)),
    );
    check(
        |c, _, i| c.diamond(8, 32, 24, i),
        |x, y| (x - 8).abs() + (y - 32).abs() <= 24,
    );
    check(
        |c, _, i| c.disk(8, 32, 24, i),
        |x, y| (x - 8).pow(2) + (y - 32).pow(2) <= 576,
    );
    check(
        |c, _, i| c.oval(8, 32, 48, 24, i),
        |x, y| (x - 8).pow(2) + 4 * (y - 32).pow(2) <= 2304,
    );
}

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
    assert_eq!(canvas.size(), (3, 2));
    assert_eq!(INK.channels(), FG);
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
