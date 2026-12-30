use vonk_debug::*;
use vonk_render::{Canvas, Color};
#[path = "../tests/support/history.rs"]
mod history;
use vonk_text::{FONT, Font};

#[test]
fn latest_frame_is_rightmost_and_label_uses_microseconds() {
    let mut canvas = Canvas::new(320, 180).unwrap();
    let font = Font::decode(FONT).unwrap();
    let history = history::history();
    overlay(&mut canvas, &font, &history, false);
    let background = [8, 12, 24];
    let ink = [225, 255, 255];
    let mut label = Canvas::new(320, 12).unwrap();
    label.clear(Color::rgb(8, 12, 24));
    font.draw(
        &mut label,
        "50 FPS  2 TICKS  RUN  U300 D480 US",
        2,
        2,
        1,
        Color::rgb(225, 255, 255),
    );
    assert!(label.pixels().contains(&225));
    assert_eq!(&canvas.pixels()[..320 * 12 * 3], label.pixels());
    for (i, &pixel) in canvas
        .pixels()
        .as_chunks::<3>()
        .0
        .iter()
        .enumerate()
        .skip(320 * 12)
    {
        let (x, y) = (i % 320, i / 320);
        let expected = if y >= 48 {
            [0; 3]
        } else if x >= 260 && x % 2 == 1 && y >= 18 {
            [255, 132, 90]
        } else if x >= 260 && x % 2 == 0 && y >= 38 {
            ink
        } else {
            background
        };
        assert_eq!(pixel, expected, "pixel ({x},{y})");
    }
}
#[test]
fn tiny_viewport() {
    let mut c = Canvas::new(1, 1).unwrap();
    overlay(&mut c, &Font::decode(FONT).unwrap(), &Metrics::new(0), true);
    assert_eq!(c.pixels(), [8, 12, 24]);
}
