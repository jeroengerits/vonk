use vonk_render::{Canvas, Color};

pub const LABEL: &str = "A F\nF";
pub const INK: Color = Color::rgb(9, 8, 7);

pub fn background() -> Canvas {
    let mut canvas = Canvas::new(48, 40).unwrap();
    canvas.clear(Color::rgb(1, 2, 3));
    canvas
}
