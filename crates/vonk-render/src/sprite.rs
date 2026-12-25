use crate::{Camera, Canvas, Paint, Rect, Texture};
/// A checked, nonempty region of a borrowed texture.
#[derive(Clone, Copy, Debug)]
pub struct Sprite<'a> {
    texture: &'a Texture,
    source: Rect,
}
impl<'a> Sprite<'a> {
    /// Returns `None` if any source pixel is outside the texture.
    pub fn new(texture: &'a Texture, source: Rect) -> Option<Self> {
        let (x, y, w, h) = source.parts();
        (w > 0
            && h > 0
            && u32::try_from(x).ok()?.checked_add(w)? <= texture.width
            && u32::try_from(y).ok()?.checked_add(h)? <= texture.height)
            .then_some(Self { texture, source })
    }
    /// Texture and texel bounds for native presentation.
    pub fn source(self) -> (&'a Texture, Rect) {
        (self.texture, self.source)
    }
    #[expect(
        clippy::cast_sign_loss,
        reason = "source origins and normalized samples are nonnegative by construction"
    )]
    pub(super) fn blend(self, pixel: &mut [u8; 3], u: f64, v: f64) {
        let (x, y, w, h) = self.source.parts();
        let nearest = |t: f64, n: u32| ((t * f64::from(n)) as u32).min(n - 1) as usize;
        let i = ((y as usize + nearest(v, h)) * self.texture.width as usize
            + x as usize
            + nearest(u, w))
            * 4;
        let rgba = &self.texture.bytes[i..i + 4];
        let a = u16::from(rgba[3]);
        for (dst, &src) in pixel.iter_mut().zip(rgba) {
            *dst = ((u16::from(src) * a + u16::from(*dst) * (255 - a) + 127) / 255) as u8;
        }
    }
}
impl Canvas {
    /// Scales to a screen rectangle with nearest sampling and rounded source-over blending.
    pub fn blit(&mut self, sprite: Sprite<'_>, dest: Rect) {
        let (w, h) = (self.width as u32, self.height as u32);
        if let Some(camera) = Camera::new(
            Rect::new(0, 0, w, h),
            [f64::from(w) / 2., f64::from(h) / 2.],
            1.,
            0.,
        ) {
            self.paint(camera, dest, Paint::Image(sprite));
        }
    }
}
