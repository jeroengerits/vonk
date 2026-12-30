use ab_glyph::{Font, FontRef, ScaleFont, point};
use std::io;
use vonk_render::{Canvas, Color};

/// Abel Regular by Matthew Desmond, distributed under the SIL Open Font License.
pub const ABEL: &[u8] = include_bytes!("../Abel-Regular.ttf");

/// A borrowed outline font for proportional, left-to-right text.
///
/// ```
/// use vonk_text::{OutlineFont,ABEL};
/// let font=OutlineFont::decode(ABEL)?;
/// let label=font.layout("Score 42",24)?;
/// assert!(label.size().0>0);
/// # Ok::<(),std::io::Error>(())
/// ```
pub struct OutlineFont<'a>(FontRef<'a>);

/// A reusable antialiased mask independent of the source font and text color.
pub struct Label {
    width: u32,
    height: u32,
    alpha: Vec<u8>,
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "invalid or oversized text layout",
    )
}

impl<'a> OutlineFont<'a> {
    /// Loads the first face of a TrueType or OpenType font.
    ///
    /// # Errors
    /// Rejects unreadable font data and unusable vertical metrics.
    pub fn decode(bytes: &'a [u8]) -> io::Result<Self> {
        let face = FontRef::try_from_slice(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid font"))?;
        if face.height_unscaled() <= 0. {
            return Err(invalid());
        }
        Ok(Self(face))
    }

    /// Lays out kerned glyphs with a fixed baseline interval in pixels.
    ///
    /// LF and CRLF start new lines. Spaces contribute advance width. The
    /// mask expands to include overhanging ink. Missing glyphs use glyph zero.
    ///
    /// # Errors
    /// Rejects sizes outside 1–512 pixels, text over 64 KiB, mask dimensions
    /// above 65535 pixels or more than 16 MiB of coverage data.
    pub fn layout(&self, text: &str, px: u32) -> io::Result<Label> {
        if !(1..=512).contains(&px) || text.len() > 65536 {
            return Err(invalid());
        }
        let font = self.0.as_scaled(px as f32);
        let mut glyphs = Vec::new();
        let (mut left, mut top, mut right, mut bottom, mut ink_bottom) =
            (0i32, 0i32, 0i32, 0i32, 0i32);
        for line in text.split('\n').filter(|_| !text.is_empty()) {
            let baseline = bottom as f32 + font.ascent();
            bottom += px as i32;
            if bottom > 65535 {
                return Err(invalid());
            }
            let mut x = 0.;
            let mut prev = None;
            for ch in line.strip_suffix('\r').unwrap_or(line).chars() {
                let id = font.glyph_id(ch);
                if let Some(last) = prev {
                    x += font.kern(last, id);
                }
                let glyph = id.with_scale_and_position(px as f32, point(x, baseline));
                x += font.h_advance(id);
                if !(-65535.0..=65535.0).contains(&x) {
                    return Err(invalid());
                }
                if let Some(outline) = self.0.outline_glyph(glyph.clone()) {
                    let bounds = outline.px_bounds();
                    left = left.min(bounds.min.x as i32);
                    top = top.min(bounds.min.y as i32);
                    right = right.max(bounds.max.x as i32);
                    ink_bottom = ink_bottom.max(bounds.max.y as i32);
                    glyphs.push(glyph);
                }
                prev = Some(id);
            }
            right = right.max(x.ceil() as i32);
        }
        bottom = bottom.max(ink_bottom);
        let width = right.abs_diff(left);
        let height = bottom.abs_diff(top);
        if width > 65535 || height > 65535 || width * height > 16 * 1024 * 1024 {
            return Err(invalid());
        }
        let mut alpha = vec![0u8; (width * height) as usize];
        for placed in glyphs {
            let glyph = self.0.outline_glyph(placed).ok_or_else(invalid)?;
            let min = glyph.px_bounds().min;
            let dx = (min.x as i32).abs_diff(left);
            let dy = (min.y as i32).abs_diff(top);
            glyph.draw(|x, y, c| {
                let a = &mut alpha[((y + dy) * width + x + dx) as usize];
                let coverage = (f32::from(255 - *a) * c.clamp(0., 1.)).round();
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "coverage is clamped to the remaining opacity"
                )]
                let increment = coverage as u8;
                *a += increment;
            });
        }
        Ok(Label {
            width,
            height,
            alpha,
        })
    }
}

impl Label {
    /// Returns mask dimensions in pixels, including whitespace and overhangs.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Blends coverage into an RGB canvas, clipping at all four edges.
    pub fn draw(&self, canvas: &mut Canvas, x: i32, y: i32, color: Color) {
        let (w, h) = canvas.size();
        let x = i64::from(x);
        let y = i64::from(y);
        for row in (-y).max(0)..(i64::from(h) - y).min(i64::from(self.height)) {
            for col in (-x).max(0)..(i64::from(w) - x).min(i64::from(self.width)) {
                let a = u32::from(
                    self.alpha[(row * i64::from(self.width) + col).unsigned_abs() as usize],
                );
                if a == 0 {
                    continue;
                }
                let i = (((row + y) * i64::from(w) + col + x) * 3).unsigned_abs() as usize;
                let mut rgb = color.channels();
                for (channel, &bg) in rgb.iter_mut().zip(&canvas.pixels()[i..]) {
                    *channel =
                        ((u32::from(*channel) * a + u32::from(bg) * (255 - a) + 127) / 255) as u8;
                }
                canvas.rect(
                    (x + col) as i32,
                    (y + row) as i32,
                    1,
                    1,
                    Color::rgb(rgb[0], rgb[1], rgb[2]),
                );
            }
        }
    }
}
