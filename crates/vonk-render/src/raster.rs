use crate::{Canvas, CanvasError, Color, Texture};
use vonk_math::{Matrix4, Point3};

/// A model-space position and normalized texture coordinates, with V increasing downward.
#[derive(Clone, Copy, Debug)]
pub struct Vertex3 {
    /// Position before applying the model, view and projection matrices.
    pub position: Point3,
    /// Coordinates outside the unit square sample the nearest edge.
    pub uv: [f32; 2],
}

/// An RGB frame with a matching depth buffer. Clear both before drawing a new scene.
pub struct Canvas3 {
    color: Canvas,
    depth: Vec<f64>,
}

#[derive(Clone, Copy)]
struct Vertex {
    p: [f64; 4],
    uv: [f64; 2],
}

impl Vertex {
    fn distance(self, plane: usize) -> f64 {
        let [x, y, z, w] = self.p;
        [w + x, w - x, w + y, w - y, z, w - z][plane]
    }

    fn lerp(self, other: Self, t: f64) -> Self {
        Self {
            p: std::array::from_fn(|i| self.p[i] * (1. - t) + other.p[i] * t),
            uv: std::array::from_fn(|i| self.uv[i] * (1. - t) + other.uv[i] * t),
        }
    }
}

impl Canvas3 {
    /// Allocates a black frame with an empty depth buffer.
    ///
    /// # Errors
    /// Returns [`CanvasError`] for invalid canvas dimensions or failed allocation.
    pub fn new(width: u32, height: u32) -> Result<Self, CanvasError> {
        let color = Canvas::new(width, height)?;
        let mut depth = Vec::new();
        depth
            .try_reserve_exact(color.pixels.len())
            .map_err(|_| CanvasError::Allocation)?;
        depth.resize(color.pixels.len(), f64::INFINITY);
        Ok(Self { color, depth })
    }

    /// Borrows the RGB frame for presentation.
    pub fn canvas(&self) -> &Canvas {
        &self.color
    }

    /// Borrows the frame for a final 2D overlay. Drawing here leaves depth unchanged.
    pub fn overlay(&mut self) -> &mut Canvas {
        &mut self.color
    }

    /// Resets color and depth while retaining both allocations.
    pub fn clear(&mut self, color: Color) {
        self.color.clear(color);
        self.depth.fill(f64::INFINITY);
    }

    /// Draws a two-sided triangle using `projection * view * model`.
    ///
    /// Clip depth spans zero to W. Nearer fragments win, with ties going to the
    /// first draw. Nonfinite inputs and degenerate triangles produce no fragments.
    /// A texture modulates the color with perspective-correct nearest sampling.
    /// Alpha below 128 discards both color and depth.
    pub fn triangle(
        &mut self,
        transform: Matrix4,
        vertices: [Vertex3; 3],
        color: Color,
        texture: Option<&Texture>,
    ) {
        let input = vertices.map(|v| Vertex {
            p: (transform * v.position.to_vector().extend(1.))
                .to_array()
                .map(f64::from),
            uv: v.uv.map(f64::from),
        });
        if input
            .iter()
            .any(|v| v.p.iter().chain(&v.uv).any(|x| !x.is_finite()))
        {
            return;
        }
        // Each clipping plane can add at most one vertex to a convex polygon.
        let mut polygon = [input[0]; 9];
        let mut scratch = polygon;
        polygon[..3].copy_from_slice(&input);
        let mut count = 3;
        for plane in 0..6 {
            let mut last = polygon[count - 1];
            let mut n = 0;
            for &next in &polygon[..count] {
                let a = last.distance(plane);
                let b = next.distance(plane);
                if (a < 0. && b > 0.) || (a > 0. && b < 0.) {
                    scratch[n] = last.lerp(next, a / (a - b));
                    n += 1;
                }
                if b >= 0. {
                    scratch[n] = next;
                    n += 1;
                }
                last = next;
            }
            if n < 3 {
                return;
            }
            std::mem::swap(&mut polygon, &mut scratch);
            count = n;
        }
        for vertex in &mut polygon[..count] {
            let [x, y, z, w] = vertex.p;
            if w <= 0. {
                return;
            }
            vertex.p = [
                (1. + x / w) * 0.5 * self.color.width as f64,
                (1. - y / w) * 0.5 * self.color.height as f64,
                z / w,
                1. / w,
            ];
            vertex.uv = vertex.uv.map(|coord| coord / w);
        }
        for i in 2..count {
            self.rasterize([polygon[0], polygon[i - 1], polygon[i]], color, texture);
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn rasterize(&mut self, vertices: [Vertex; 3], color: Color, texture: Option<&Texture>) {
        let [a, b, c] = vertices.map(|v| v.p);
        let edge = |p: [f64; 4], q: [f64; 4], x: f64, y: f64| {
            (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
        };
        let area = edge(a, b, c[0], c[1]);
        if area == 0. {
            return;
        }
        let bounds = |i: usize, limit: usize| {
            let min = a[i].min(b[i]).min(c[i]).max(0.);
            let max = a[i].max(b[i]).max(c[i]).ceil().clamp(0., limit as f64);
            min as usize..max as usize
        };
        for row in bounds(1, self.color.height) {
            for col in bounds(0, self.color.width) {
                let x = col as f64 + 0.5;
                let y = row as f64 + 0.5;
                let weights =
                    [edge(b, c, x, y), edge(c, a, x, y), edge(a, b, x, y)].map(|v| v / area);
                if weights.iter().any(|&v| v < 0.) {
                    continue;
                }
                let interpolate = |values: [f64; 3]| {
                    weights[0] * values[0] + weights[1] * values[1] + weights[2] * values[2]
                };
                let depth = interpolate([a[2], b[2], c[2]]);
                let index = row * self.color.width + col;
                if depth >= self.depth[index] {
                    continue;
                }
                let mut rgb = color.channels();
                if let Some(texture) = texture {
                    let (width, height, bytes) = texture.rgba();
                    let reciprocal = interpolate([a[3], b[3], c[3]]);
                    let coord = |i: usize, size: u32| {
                        let uv = interpolate(vertices.map(|v| v.uv[i])) / reciprocal;
                        (uv * f64::from(size)).clamp(0., f64::from(size - 1)) as usize
                    };
                    let offset = 4 * (coord(1, height) * width as usize + coord(0, width));
                    if bytes[offset + 3] < 128 {
                        continue;
                    }
                    for (i, c) in rgb.iter_mut().enumerate() {
                        *c = (u16::from(*c) * u16::from(bytes[offset + i]) / 255) as u8;
                    }
                }
                self.color.pixels[index] = rgb;
                self.depth[index] = depth;
            }
        }
    }
}
