/// Immutable, tightly packed RGBA8 rows with unassociated alpha.
#[derive(Debug)]
pub struct Texture {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) bytes: Vec<u8>,
}
impl Texture {
    /// Rejects empty dimensions, size overflow and incomplete or trailing pixels.
    pub fn new(width: u32, height: u32, bytes: Vec<u8>) -> Option<Self> {
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        (len != 0 && len == bytes.len()).then_some(Self {
            width,
            height,
            bytes,
        })
    }
    /// Complete upload with width and height in pixels.
    pub fn rgba(&self) -> (u32, u32, &[u8]) {
        (self.width, self.height, &self.bytes)
    }
}
