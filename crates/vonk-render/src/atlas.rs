use crate::{Rect, Sprite, Texture};
/// Indexed frames sharing a single texture.
#[derive(Debug)]
pub struct Atlas<'a>(Vec<Sprite<'a>>);
impl<'a> Atlas<'a> {
    /// Validates every frame up front. Empty atlases are rejected.
    pub fn new(texture: &'a Texture, frames: &[Rect]) -> Option<Self> {
        if frames.is_empty() {
            return None;
        }
        frames
            .iter()
            .map(|&r| Sprite::new(texture, r))
            .collect::<Option<_>>()
            .map(Self)
    }
    /// Zero-based frame, or `None` beyond the last frame.
    pub fn frame(&self, index: usize) -> Option<Sprite<'a>> {
        self.0.get(index).copied()
    }
}
