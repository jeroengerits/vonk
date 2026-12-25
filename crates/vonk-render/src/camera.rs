use crate::Rect;
/// Maps world coordinates into a clipped, top-left-origin screen viewport.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub(super) viewport: Rect,
    center: [f64; 2],
    origin: [f64; 2],
    zoom: f64,
    s: f64,
    c: f64,
}
impl Camera {
    /// Positive radians rotate the world clockwise about `center` in y-down coordinates.
    /// Rejects empty viewports, nonfinite parameters and nonpositive or noninvertible zoom.
    pub fn new(viewport: Rect, center: [f64; 2], zoom: f64, radians: f64) -> Option<Self> {
        let (x, y, w, h) = viewport.parts();
        if w == 0
            || h == 0
            || zoom <= 0.
            || !zoom.recip().is_finite()
            || ![center[0], center[1], zoom, radians]
                .into_iter()
                .all(f64::is_finite)
        {
            return None;
        }
        let origin = [
            f64::from(x) + f64::from(w) / 2.,
            f64::from(y) + f64::from(h) / 2.,
        ];
        let (s, c) = radians.sin_cos();
        Some(Self {
            viewport,
            origin,
            center,
            zoom,
            s,
            c,
        })
    }
    /// Screen clipping bounds, before intersection with the canvas.
    pub fn viewport(self) -> Rect {
        self.viewport
    }
    /// Projects a world point without clipping.
    pub fn screen(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (x, y) = (x - self.center[0], y - self.center[1]);
        [
            self.origin[0] + (x * self.c - y * self.s) * self.zoom,
            self.origin[1] + (x * self.s + y * self.c) * self.zoom,
        ]
    }
    /// Inverts the projection. Add half a pixel to integer input for pixel centers.
    pub fn world(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (x, y) = (
            (x - self.origin[0]) / self.zoom,
            (y - self.origin[1]) / self.zoom,
        );
        [
            self.center[0] + x * self.c + y * self.s,
            self.center[1] - x * self.s + y * self.c,
        ]
    }
}
