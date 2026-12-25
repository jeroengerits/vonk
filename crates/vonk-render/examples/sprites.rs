//! Verify a two-frame animation without opening a window.
use vonk_animation::{Mode, frame};
use vonk_render::{Atlas, Canvas, Rect, Texture};
fn main() {
    let t = Texture::new(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 128]).unwrap();
    let a = Atlas::new(&t, &[Rect::new(0, 0, 1, 1), Rect::new(1, 0, 1, 1)]).unwrap();
    for tick in [0, 1, 1, 2] {
        let mut canvas = Canvas::new(2, 1).unwrap();
        let index = frame(tick, 1, 2, Mode::Repeat);
        canvas.blit(a.frame(index as usize).unwrap(), Rect::new(0, 0, 2, 1));
        assert_eq!(
            canvas.pixels(),
            if tick == 1 {
                [0, 128, 0, 0, 128, 0]
            } else {
                [255, 0, 0, 255, 0, 0]
            }
        );
    }
}
