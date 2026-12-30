//! Software rendering into a reusable RGB24 frame.
//!
//! Coordinates start at the top left. X increases to the right and Y increases
//! downward. Apply a camera offset to world rectangles and draw the HUD directly.
//!
//! Apply the camera offset only to world objects. Draw the HUD afterward in
//! canvas coordinates so moving the camera leaves the overlay fixed.
//!
//! ```
//! use vonk_render::{Canvas, Color, Rect};
//!
//! let mut canvas = Canvas::new(2, 1)?;
//! canvas.fill_translated(Rect::new(10, 0, 1, 1), -9, 0, Color::rgb(20, 40, 60));
//! canvas.fill(Rect::new(0, 0, 1, 1), Color::rgb(255, 255, 255));
//! assert_eq!(canvas.pixels(), &[255, 255, 255, 20, 40, 60]);
//! # Ok::<(), vonk_render::CanvasError>(())
//! ```

#![forbid(unsafe_code)]

use std::{fmt, ops::Range};
mod atlas;
mod camera;
#[cfg(feature = "gpu3d")]
mod gpu;
#[cfg(feature = "gpu3d")]
pub use gpu::{
    DirectionalShadow, FilmRenderer, Fog, Gpu3, GpuBatch, GpuError, GpuMaterial, GpuMesh,
    GpuVertex, Hdr, Hlod, HlodStats, IndexedMesh, Lens, LightProbe, Lighting, LitVertex, Material,
    PbrMaterial, PbrView, Surface,
};
#[cfg(feature = "gpu3d")]
pub use vonk_particle::{Emitter, WorldEmitter};
#[cfg(feature = "gpu3d")]
pub use vonk_shader as shader;
#[cfg(feature = "gltf")]
mod model;
#[cfg(feature = "gltf")]
pub use model::{import_gltf, import_pbr};
#[cfg(feature = "gpu3d")]
mod skin;
#[cfg(feature = "gpu3d")]
pub use gpu::GpuSkin;
#[cfg(feature = "gltf")]
pub use skin::import_skin;
#[cfg(feature = "gpu3d")]
pub use skin::{Skin, TwoBoneIk};
#[cfg(feature = "render3d")]
mod raster;
#[cfg(feature = "render3d")]
pub use raster::{Canvas3, Vertex3};
mod scene;
mod sprite;
mod texture;
pub use atlas::Atlas;
pub use camera::Camera;
pub use scene::{Paint, Scene};
pub use sprite::Sprite;
pub use texture::Texture;

/// An opaque color with eight bits per channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color([u8; 3]);

impl Color {
    /// Channels in RGB24 upload order.
    pub const fn channels(self) -> [u8; 3] {
        self.0
    }
    /// Sets the red, green and blue intensities in upload order.
    #[must_use]
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self([red, green, blue])
    }
}

/// A rectangle including its top and left edges and excluding its bottom and right edges.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

impl Rect {
    /// Top-left coordinates followed by unsigned extents.
    pub const fn parts(self) -> (i32, i32, u32, u32) {
        (self.x, self.y, self.width, self.height)
    }
    /// Places the top left at `(x, y)`. Either extent may be zero.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// A frame could not be created.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanvasError {
    /// A dimension was zero or the pixel count exceeded the frame budget.
    InvalidSize,
    /// The allocator could not reserve the frame.
    Allocation,
}

impl fmt::Display for CanvasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidSize => "canvas must contain 1 to 16,777,216 pixels",
            Self::Allocation => "could not allocate the canvas",
        })
    }
}

impl std::error::Error for CanvasError {}

/// A fixed-size drawing surface with tightly packed RGB pixels.
#[derive(Debug)]
pub struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 3]>,
}

impl Canvas {
    /// Fills a clipped rectangle from its top-left pixel and unsigned extent.
    pub fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        self.fill(Rect::new(x, y, w, h), color);
    }

    /// Logical width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }
    /// Fills a clipped diamond including all pixels within Manhattan distance `radius`.
    pub fn diamond(&mut self, x: i32, y: i32, radius: u32, color: Color) {
        self.fill_rows(x, y, i64::from(radius), color, |dy| i64::from(radius) - dy);
    }

    /// Fills a disk including its boundary. Negative radii draw nothing.
    pub fn disk(&mut self, x: i32, y: i32, radius: i32, color: Color) {
        let r = i64::from(radius);
        self.fill_rows(x, y, r, color, |dy| (r * r - dy * dy).isqrt());
    }

    /// Fills an axis-aligned oval centered at `(x, y)` with the given radii.
    /// Zero radii collapse to a line or point. Negative radii draw nothing.
    pub fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: Color) {
        if rx < 0 {
            return;
        }
        self.fill_rows(x, y, i64::from(ry), color, |dy| {
            if dy == 0 {
                return i64::from(rx);
            }
            let fraction = dy as f32 / ry as f32;
            i64::from((rx as f32 * (1. - fraction.powi(2)).sqrt()) as i32)
        });
    }

    fn fill_rows(&mut self, x: i32, y: i32, r: i64, color: Color, span: impl Fn(i64) -> i64) {
        let (x, y) = (i64::from(x), i64::from(y));
        for row in (y - r).max(0)..=(y + r).min(self.height as i64 - 1) {
            let half = span((row - y).abs());
            let left = (x - half).max(0);
            let right = (x + half + 1).min(self.width as i64);
            if left < right {
                let base = row.cast_unsigned() as usize * self.width;
                self.pixels
                    [base + left.cast_unsigned() as usize..base + right.cast_unsigned() as usize]
                    .fill(color.0);
            }
        }
    }

    /// Fills a rectangle with square cutouts of `cut` pixels at each corner.
    pub fn cut_rect(&mut self, rect: Rect, cut: u32, color: Color) {
        let cut = cut.min(rect.width / 2).min(rect.height / 2);
        self.fill_translated(
            Rect::new(rect.x, rect.y, rect.width - 2 * cut, rect.height),
            cut as i32,
            0,
            color,
        );
        self.fill_translated(
            Rect::new(rect.x, rect.y, rect.width, rect.height - 2 * cut),
            0,
            cut as i32,
            color,
        );
    }

    /// Allocates a black frame, capped at 48 MiB of pixel storage.
    ///
    /// # Errors
    ///
    /// Returns [`CanvasError::InvalidSize`] for zero dimensions or more than
    /// 16,777,216 pixels, and [`CanvasError::Allocation`] if reservation fails.
    pub fn new(width: u32, height: u32) -> Result<Self, CanvasError> {
        let count = width
            .checked_mul(height)
            .filter(|&n| (1..=4096 * 4096).contains(&n))
            .ok_or(CanvasError::InvalidSize)? as usize;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(count)
            .map_err(|_| CanvasError::Allocation)?;
        pixels.resize(count, [0; 3]);
        Ok(Self {
            width: width as usize,
            height: height as usize,
            pixels,
        })
    }

    /// Replaces every pixel without reallocating the frame.
    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color.0);
    }

    /// Overwrites the visible part of a screen-space rectangle.
    pub fn fill(&mut self, rect: Rect, color: Color) {
        self.fill_translated(rect, 0, 0, color);
    }

    /// Adds `(dx, dy)` to this rectangle before clipping, leaving subsequent draws unchanged.
    pub fn fill_translated(&mut self, rect: Rect, dx: i32, dy: i32, color: Color) {
        let columns = clip(rect.x, dx, rect.width, self.width);
        if columns.is_empty() {
            return;
        }
        for y in clip(rect.y, dy, rect.height, self.height) {
            let start = y * self.width;
            self.pixels[start + columns.start..start + columns.end].fill(color.0);
        }
    }

    /// Borrows the frame as row-major red, green and blue bytes without padding.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        self.pixels.as_flattened()
    }
}

fn clip(origin: i32, offset: i32, extent: u32, bound: usize) -> Range<usize> {
    let start = i64::from(origin) + i64::from(offset);
    let clamp = |edge: i64| {
        usize::try_from(edge.max(0))
            .unwrap_or(usize::MAX)
            .min(bound)
    };
    clamp(start)..clamp(start + i64::from(extent))
}
