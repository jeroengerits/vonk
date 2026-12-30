use vonk_render::{Paint, Rect, Scene, Sprite};

pub const FRAMES: [Rect; 2] = [Rect::new(0, 0, 16, 16), Rect::new(16, 0, 16, 16)];
pub const VIEW: Rect = Rect::new(0, 0, 320, 240);
pub const CENTER: [f64; 2] = [3., -4.];

pub fn texels() -> Vec<u8> {
    let mut row = [255, 0, 0, 128].repeat(16);
    row.extend([0, 0, 255, 128].repeat(16));
    row.repeat(16)
}

pub fn layers(sprites: [Sprite<'_>; 2]) -> Scene<'_> {
    let mut scene = Scene::default();
    for layer in (0..8).rev() {
        let sprite = sprites[usize::from(layer % 2 != 0)];
        scene.push(layer, Rect::new(layer * 8, 0, 16, 16), Paint::Image(sprite));
    }
    scene
}
