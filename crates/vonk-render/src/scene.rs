use crate::{Camera, Canvas, Color, Rect, Sprite};
/// Material covering a world rectangle.
#[derive(Clone, Copy, Debug)]
pub enum Paint<'a> {
    /// Opaque flat color.
    Solid(Color),
    /// A stretched texture region.
    Image(Sprite<'a>),
}
/// Reusable list of draws in ascending layer and submission order.
#[derive(Default, Debug)]
pub struct Scene<'a>(Vec<(i32, Rect, Paint<'a>)>);
impl<'a> Scene<'a> {
    /// Adds a draw. Zero-area destinations have no effect.
    pub fn push(&mut self, layer: i32, dest: Rect, paint: Paint<'a>) {
        self.0.push((layer, dest, paint));
    }
    /// Retains allocation for another frame.
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// Yields sorted draws for either presentation backend.
    pub fn ordered(&mut self) -> impl Iterator<Item = (Rect, Paint<'a>)> + '_ {
        self.0.sort_by_key(|cmd| cmd.0);
        self.0.iter().map(|&(_, r, p)| (r, p))
    }
    /// Samples at pixel centers inside the viewport. Leaves commands available for reuse.
    pub fn draw(&mut self, canvas: &mut Canvas, camera: Camera) {
        for (r, p) in self.ordered() {
            canvas.paint(camera, r, p);
        }
    }
}
impl Canvas {
    pub(super) fn paint(&mut self, camera: Camera, r: Rect, paint: Paint<'_>) {
        let (x, y, w, h) = r.parts();
        if w == 0 || h == 0 {
            return;
        }
        let (x, y, w, h) = (f64::from(x), f64::from(y), f64::from(w), f64::from(h));
        let corners = [[x, y], [x + w, y], [x, y + h], [x + w, y + h]].map(|p| camera.screen(p));
        #[expect(
            clippy::cast_sign_loss,
            reason = "pixel bounds saturate to zero off the top and left edges"
        )]
        let range = |axis: usize, start: i32, size: u32, limit: usize| {
            let lo = corners
                .iter()
                .map(|p| p[axis])
                .fold(f64::INFINITY, f64::min);
            let hi = corners
                .iter()
                .map(|p| p[axis])
                .fold(f64::NEG_INFINITY, f64::max);
            lo.floor().max(f64::from(start)) as usize
                ..(hi.ceil().min(f64::from(start) + f64::from(size)) as usize).min(limit)
        };
        let (vx, vy, vw, vh) = camera.viewport.parts();
        let xs = range(0, vx, vw, self.width);
        for j in range(1, vy, vh, self.height) {
            for i in xs.clone() {
                let [a, b] = camera.world([i as f64 + 0.5, j as f64 + 0.5]);
                if (x..x + w).contains(&a) && (y..y + h).contains(&b) {
                    let pixel = &mut self.pixels[j * self.width + i];
                    match paint {
                        Paint::Solid(color) => *pixel = color.0,
                        Paint::Image(s) => s.blend(pixel, (a - x) / w, (b - y) / h),
                    }
                }
            }
        }
    }
}
