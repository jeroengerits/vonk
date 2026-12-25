use vonk_render::{Camera, Canvas, Color, Rect};
/// World-space inspection primitives.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// Segment between endpoints, suitable for normals.
    Line([f64; 2], [f64; 2]),
    /// Opposite corners of a box.
    Bounds([f64; 2], [f64; 2]),
    /// Center and radius.
    Circle([f64; 2], f64),
    /// Contact point with a fixed screen-space cross.
    Marker([f64; 2]),
}
/// Bounded geometry for one inspected state. Reuse while paused.
pub struct DrawList {
    limit: usize,
    items: Vec<(Shape, Color)>,
    dropped: usize,
}
impl DrawList {
    /// Limits storage to `limit` primitives.
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            items: vec![],
            dropped: 0,
        }
    }
    /// Discards geometry and overflow count together.
    pub fn clear(&mut self) {
        self.items.clear();
        self.dropped = 0;
    }
    /// Counts excess primitives since the last clear.
    pub fn dropped(&self) -> usize {
        self.dropped
    }
    /// Discards new primitives when full.
    pub fn push(&mut self, s: Shape, c: Color) {
        if self.items.len() < self.limit {
            self.items.push((s, c));
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
    /// Projects geometry through the scene camera and clips to the viewport.
    pub fn draw(&self, canvas: &mut Canvas, camera: Camera) {
        let (x, y, w, h) = camera.viewport().parts();
        let (x, y) = (f64::from(x), f64::from(y));
        for &(shape, color) in &self.items {
            let mut line = |a: [f64; 2], b: [f64; 2]| {
                let mut lo: f64 = 0.;
                let mut hi: f64 = 1.;
                let delta = [b[0] - a[0], b[1] - a[1]];
                for (i, min, size) in [(0, x, w), (1, y, h)] {
                    let d = delta[i];
                    let max = (min + f64::from(size)).next_down();
                    if !a[i].is_finite() || !d.is_finite() {
                        return;
                    }
                    if d == 0. {
                        if a[i] < min || a[i] > max {
                            return;
                        }
                        continue;
                    }
                    let p = (min - a[i]) / d;
                    let q = (max - a[i]) / d;
                    lo = lo.max(p.min(q));
                    hi = hi.min(p.max(q));
                }
                if hi < lo {
                    return;
                }
                #[expect(clippy::cast_sign_loss, reason = "clamped to at least one sample")]
                let steps = ((hi - lo) * delta[0].abs().max(delta[1].abs()))
                    .ceil()
                    .clamp(1., 65536.) as u32;
                for k in 0..=steps {
                    let t = lo + (hi - lo) * f64::from(k) / f64::from(steps);
                    let px = (a[0] + delta[0] * t).floor();
                    let py = (a[1] + delta[1] * t).floor();
                    if (x..x + f64::from(w)).contains(&px) && (y..y + f64::from(h)).contains(&py) {
                        canvas.fill(Rect::new(px as i32, py as i32, 1, 1), color);
                    }
                }
            };
            match shape {
                Shape::Line(a, b) => line(camera.screen(a), camera.screen(b)),
                Shape::Marker(p) => {
                    let [x, y] = camera.screen(p);
                    line([x - 2., y], [x + 2., y]);
                    line([x, y - 2.], [x, y + 2.]);
                }
                Shape::Bounds([a, b], [c, d]) => {
                    let points = [[a, b], [c, b], [c, d], [a, d]].map(|p| camera.screen(p));
                    for i in 0..4 {
                        line(points[i], points[(i + 1) % 4]);
                    }
                }
                Shape::Circle([a, b], r) => {
                    let point = |i: i32| {
                        let (s, c) = (f64::from(i) * std::f64::consts::TAU / 48.).sin_cos();
                        camera.screen([a + r * c, b + r * s])
                    };
                    for i in 0..48 {
                        line(point(i), point(i + 1));
                    }
                }
            }
        }
    }
}
