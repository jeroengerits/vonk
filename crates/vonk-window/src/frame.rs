use super::Error;

pub(super) struct Frame {
    width: u32,
    height: u32,
    bytes: usize,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Frame {
    #[cfg(feature = "gpu")]
    pub(super) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    pub fn new(width: u32, height: u32) -> Result<Self, Error> {
        // The native upload API takes a signed byte pitch and signed dimensions.
        if width == 0 || height == 0 || width > i32::MAX as u32 / 3 || height > i32::MAX as u32 {
            return Err(Error::Dimensions);
        }
        let bytes = (width as usize * 3)
            .checked_mul(height as usize)
            .filter(|&n| isize::try_from(n).is_ok())
            .ok_or(Error::Dimensions)?;
        Ok(Self {
            width,
            height,
            bytes,
        })
    }

    pub fn pitch(&self) -> usize {
        self.width as usize * 3
    }

    pub fn check(&self, rgb: &[u8]) -> Result<(), Error> {
        if rgb.len() != self.bytes {
            return Err(Error::FrameLength {
                expected: self.bytes,
                actual: rgb.len(),
            });
        }
        Ok(())
    }

    pub fn viewport(&self, (w, h): (u32, u32)) -> Option<Viewport> {
        if w == 0 || h == 0 {
            return None;
        }
        let width = scale(h, self.width, self.height).clamp(1, u64::from(w)) as u32;
        let height = scale(w, self.height, self.width).clamp(1, u64::from(h)) as u32;
        Some(Viewport {
            x: ((w - width) / 2) as i32,
            y: ((h - height) / 2) as i32,
            width,
            height,
        })
    }

    pub fn pointer(
        &self,
        window: (u32, u32),
        drawable: (u32, u32),
        x: i32,
        y: i32,
    ) -> Option<(i32, i32)> {
        let view = self.viewport(drawable)?;
        let x = u32::try_from(x).ok()?;
        let y = u32::try_from(y).ok()?;
        if x >= window.0 || y >= window.1 {
            return None;
        }
        let dx = scale(x, drawable.0, window.0).checked_sub(u64::try_from(view.x).ok()?)?;
        let dy = scale(y, drawable.1, window.1).checked_sub(u64::try_from(view.y).ok()?)?;
        if dx >= u64::from(view.width) || dy >= u64::from(view.height) {
            return None;
        }
        Some((
            scale(dx as u32, self.width, view.width) as i32,
            scale(dy as u32, self.height, view.height) as i32,
        ))
    }
}

fn scale(value: u32, numerator: u32, denominator: u32) -> u64 {
    u64::from(value) * u64::from(numerator) / u64::from(denominator)
}
