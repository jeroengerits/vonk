use crate::Metrics;
use vonk_render::{Canvas, Color, Rect};
use vonk_text::Font;
/// Draws the latest timings and a one-pixel-per-millisecond graph in screen space.
pub fn overlay(c: &mut Canvas, font: &Font, history: &Metrics, paused: bool) {
    let ink = Color::rgb(225, 255, 255);
    c.fill(Rect::new(0, 0, 320, 48), Color::rgb(8, 12, 24));
    let last = history.samples().next_back().copied().unwrap_or_default();
    let label = format!(
        "{:.0} FPS  {} TICKS  {}  U{} D{} US",
        history.fps(),
        last.ticks,
        if paused { "PAUSED" } else { "RUN" },
        last.update / 1000,
        last.draw / 1000
    );
    font.draw(c, &label, 2, 2, 1, ink);
    for (x, s) in history.samples().rev().take(320).enumerate() {
        let h = (s.interval / 1_000_000).min(36) as u32;
        c.fill(
            Rect::new(319 - x as i32, 48 - h as i32, 1, h),
            if h > 17 {
                Color::rgb(255, 132, 90)
            } else {
                ink
            },
        );
    }
}
