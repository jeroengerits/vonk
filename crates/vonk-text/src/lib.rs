//! Fixed-width bitmap text for a [`Canvas`], with an embedded printable ASCII font.
//!
//! Measure the final label at the same scale used for drawing. Recompute the
//! width when a score gains a digit so right alignment stays fixed.
//!
//! ```
//! use vonk_render::{Canvas, Color};
//! use vonk_text::{FONT, Font};
//!
//! let font = Font::decode(FONT)?;
//! let (width, height) = font.measure("SCORE 42", 2);
//! let mut canvas = Canvas::new(width, height)?;
//! font.draw(&mut canvas, "SCORE 42", 0, 0, 2, Color::rgb(255, 220, 100));
//! assert!(canvas.pixels().contains(&255));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![forbid(unsafe_code)]

#[cfg(feature = "scalable")]
mod scalable;
#[cfg(feature = "scalable")]
pub use scalable::{ABEL, Label, OutlineFont};

use std::fmt;
use vonk_render::{Canvas, Color, Rect};

const WIDTH: u8 = 5;
const HEIGHT: u8 = 7;
const COUNT: u8 = b'~' - b' ' + 1;
const ROWS: usize = HEIGHT as usize * COUNT as usize;

/// The built-in 5×7 face, encoded for [`Font::decode`].
#[rustfmt::skip]
pub const FONT: &[u8] = &[
    WIDTH, HEIGHT, COUNT,
     0,  0,  0,  0,  0,  0,  0, // space
     4,  4,  4,  4,  4,  0,  4, // !
    10, 10, 10,  0,  0,  0,  0, // "
    10, 10, 31, 10, 31, 10, 10, // #
     4, 15, 20, 14,  5, 30,  4, // $
    24, 25,  2,  4,  8, 19,  3, // %
    12, 18, 20,  8, 21, 18, 13, // &
     4,  4,  8,  0,  0,  0,  0, // '
     2,  4,  8,  8,  8,  4,  2, // (
     8,  4,  2,  2,  2,  4,  8, // )
     0,  4, 21, 14, 21,  4,  0, // *
     0,  4,  4, 31,  4,  4,  0, // +
     0,  0,  0,  0,  0,  4,  8, // ,
     0,  0,  0, 31,  0,  0,  0, // -
     0,  0,  0,  0,  0,  0,  4, // .
     1,  1,  2,  4,  8, 16, 16, // /
    14, 17, 19, 21, 25, 17, 14, // 0
     4, 12,  4,  4,  4,  4, 14, // 1
    14, 17,  1,  2,  4,  8, 31, // 2
    30,  1,  1, 14,  1,  1, 30, // 3
     2,  6, 10, 18, 31,  2,  2, // 4
    31, 16, 16, 30,  1, 17, 14, // 5
     6,  8, 16, 30, 17, 17, 14, // 6
    31,  1,  2,  4,  8,  8,  8, // 7
    14, 17, 17, 14, 17, 17, 14, // 8
    14, 17, 17, 15,  1,  2, 12, // 9
     0,  0,  4,  0,  0,  4,  0, // :
     0,  0,  4,  0,  0,  4,  8, // ;
     1,  2,  4,  8,  4,  2,  1, // <
     0,  0, 31,  0, 31,  0,  0, // =
    16,  8,  4,  2,  4,  8, 16, // >
    14, 17,  1,  2,  4,  0,  4, // ?
    14, 17, 23, 21, 23, 16, 15, // @
    14, 17, 17, 31, 17, 17, 17, // A
    30, 17, 17, 30, 17, 17, 30, // B
    15, 16, 16, 16, 16, 16, 15, // C
    28, 18, 17, 17, 17, 18, 28, // D
    31, 16, 16, 30, 16, 16, 31, // E
    31, 16, 16, 30, 16, 16, 16, // F
    15, 16, 16, 23, 17, 17, 15, // G
    17, 17, 17, 31, 17, 17, 17, // H
    14,  4,  4,  4,  4,  4, 14, // I
     7,  2,  2,  2,  2, 18, 12, // J
    17, 18, 20, 24, 20, 18, 17, // K
    16, 16, 16, 16, 16, 16, 31, // L
    17, 27, 21, 21, 17, 17, 17, // M
    17, 25, 25, 21, 19, 19, 17, // N
    14, 17, 17, 17, 17, 17, 14, // O
    30, 17, 17, 30, 16, 16, 16, // P
    14, 17, 17, 17, 21, 18, 13, // Q
    30, 17, 17, 30, 20, 18, 17, // R
    15, 16, 16, 14,  1,  1, 30, // S
    31,  4,  4,  4,  4,  4,  4, // T
    17, 17, 17, 17, 17, 17, 14, // U
    17, 17, 17, 17, 17, 10,  4, // V
    17, 17, 17, 21, 21, 27, 17, // W
    17, 17, 10,  4, 10, 17, 17, // X
    17, 17, 10,  4,  4,  4,  4, // Y
    31,  1,  2,  4,  8, 16, 31, // Z
    14,  8,  8,  8,  8,  8, 14, // [
    16, 16,  8,  4,  2,  1,  1, // \
    14,  2,  2,  2,  2,  2, 14, // ]
     4, 10, 17,  0,  0,  0,  0, // ^
     0,  0,  0,  0,  0,  0, 31, // _
     8,  4,  0,  0,  0,  0,  0, // `
     0,  0, 14,  1, 15, 17, 15, // a
    16, 16, 30, 17, 17, 17, 30, // b
     0,  0, 15, 16, 16, 16, 15, // c
     1,  1, 15, 17, 17, 17, 15, // d
     0,  0, 14, 17, 31, 16, 14, // e
     3,  4,  4, 15,  4,  4,  4, // f
     0,  0, 15, 17, 15,  1, 14, // g
    16, 16, 30, 17, 17, 17, 17, // h
     4,  0, 12,  4,  4,  4, 14, // i
     2,  0,  6,  2,  2, 18, 12, // j
    16, 16, 18, 20, 24, 20, 18, // k
    12,  4,  4,  4,  4,  4, 14, // l
     0,  0, 26, 21, 21, 21, 21, // m
     0,  0, 30, 17, 17, 17, 17, // n
     0,  0, 14, 17, 17, 17, 14, // o
     0,  0, 30, 17, 30, 16, 16, // p
     0,  0, 15, 17, 15,  1,  1, // q
     0,  0, 22, 25, 16, 16, 16, // r
     0,  0, 15, 16, 14,  1, 30, // s
     8,  8, 30,  8,  8,  8,  6, // t
     0,  0, 17, 17, 17, 17, 15, // u
     0,  0, 17, 17, 17, 10,  4, // v
     0,  0, 17, 17, 21, 21, 10, // w
     0,  0, 17, 10,  4, 10, 17, // x
     0,  0, 17, 17, 15,  1, 14, // y
     0,  0, 31,  2,  4,  8, 31, // z
     3,  4,  4,  8,  4,  4,  3, // {
     4,  4,  4,  4,  4,  4,  4, // |
    24,  4,  4,  2,  4,  4, 24, // }
     0,  0,  9, 21, 18,  0,  0, // ~
];

/// Invalid bitmap font data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FontError {
    /// Dimensions, character count or total length do not match the format.
    InvalidLayout,
    /// A row sets bits outside the five printable columns.
    InvalidRow,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLayout => "expected 95 glyphs of 5 by 7 pixels",
            Self::InvalidRow => "bitmap row exceeds five columns",
        })
    }
}

impl std::error::Error for FontError {}

/// An owned, validated set of printable ASCII glyphs.
#[derive(Clone, Debug)]
pub struct Font {
    rows: [u8; ROWS],
}

impl Font {
    /// Decodes a face with a three-byte header `[5, 7, 95]` (width, height, count).
    ///
    /// Each glyph from space through `~` has seven row bytes, top first.
    /// Bit 4 is the leftmost column and bit 0 is the rightmost.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidLayout`] for a wrong header or length,
    /// or [`FontError::InvalidRow`] if any high bits are set.
    pub fn decode(bytes: &[u8]) -> Result<Self, FontError> {
        let rows: &[u8; ROWS] = bytes
            .strip_prefix(&[WIDTH, HEIGHT, COUNT])
            .and_then(|data| data.try_into().ok())
            .ok_or(FontError::InvalidLayout)?;
        if rows.iter().any(|&row| row >= 1 << WIDTH) {
            return Err(FontError::InvalidRow);
        }
        Ok(Self { rows: *rows })
    }

    /// Returns scaled layout width and height in pixels, saturating at `u32::MAX`.
    ///
    /// One scaled pixel separates cells and lines. Only `\n` starts a new line,
    /// including a final empty line. Empty text and zero scale measure `(0, 0)`.
    #[must_use]
    pub fn measure(&self, text: &str, scale: u32) -> (u32, u32) {
        if text.is_empty() || scale == 0 {
            return (0, 0);
        }
        let mut columns = 0;
        let mut lines = 0_u32;
        for line in text.split('\n') {
            columns = columns.max(u32::try_from(line.chars().count()).unwrap_or(u32::MAX));
            lines = lines.saturating_add(1);
        }
        let extent = |count: u32, size: u8| {
            let span = u64::from(count) * u64::from(size + 1);
            u32::try_from(span.saturating_sub(1))
                .unwrap_or(u32::MAX)
                .saturating_mul(scale)
        };
        (extent(columns, WIDTH), extent(lines, HEIGHT))
    }

    /// Centers the entire measured block horizontally at `x`, with its top at `y`.
    pub fn draw_centered(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: i32,
        y: i32,
        scale: u32,
        color: Color,
    ) {
        let half = (self.measure(text, scale).0 / 2) as i32;
        self.draw(canvas, text, x.saturating_sub(half), y, scale, color);
    }

    /// Draws at the top left of the first cell, clipping to the canvas.
    ///
    /// Each set bit fills a `scale` by `scale` square. Unset bits leave the
    /// background intact. Unsupported characters use `?`; see [`Self::measure`]
    /// for line breaks and spacing. A zero scale draws nothing.
    pub fn draw(&self, canvas: &mut Canvas, text: &str, x: i32, y: i32, scale: u32, color: Color) {
        if scale == 0 {
            return;
        }
        let step = i64::from(scale);
        let mut top = i64::from(y);
        for line in text.split('\n') {
            let mut left = i64::from(x);
            for c in line.chars() {
                draw_glyph(canvas, self.glyph(c), left, top, scale, color);
                left += i64::from(WIDTH + 1) * step;
                if left > i64::from(i32::MAX) {
                    break;
                }
            }
            top += i64::from(HEIGHT + 1) * step;
            if top > i64::from(i32::MAX) {
                break;
            }
        }
    }

    fn glyph(&self, c: char) -> &[u8] {
        let code = if (' '..='~').contains(&c) {
            c as u8
        } else {
            b'?'
        };
        let start = usize::from(code - b' ') * usize::from(HEIGHT);
        &self.rows[start..start + usize::from(HEIGHT)]
    }
}

fn draw_glyph(canvas: &mut Canvas, rows: &[u8], left: i64, top: i64, scale: u32, color: Color) {
    let step = i64::from(scale);
    for (row, &bits) in (0..HEIGHT).zip(rows) {
        let Ok(y) = i32::try_from(top + i64::from(row) * step) else {
            break;
        };
        for column in 0..WIDTH {
            if bits & (1 << (WIDTH - 1 - column)) == 0 {
                continue;
            }
            let Ok(x) = i32::try_from(left + i64::from(column) * step) else {
                break;
            };
            canvas.fill(Rect::new(x, y, scale, scale), color);
        }
    }
}
