use vonk_debug::*;
use vonk_render::Canvas;
use vonk_text::{FONT, Font};
#[test]
fn tiny_viewport() {
    let mut c = Canvas::new(1, 1).unwrap();
    overlay(&mut c, &Font::decode(FONT).unwrap(), &Metrics::new(0), true);
    assert_eq!(c.pixels(), [8, 12, 24]);
}
