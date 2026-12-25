use vonk_runtime::*;
#[cfg(feature = "gpu")]
#[test]
fn scene_falls_back_after_reset() -> Result<()> {
    use vonk_render::{Canvas, Color, Paint, Rect, Scene};
    if std::env::var_os("VONK_RUNTIME_SMOKE").is_none() {
        let status = std::process::Command::new(std::env::current_exe()?)
            .args(["--exact", "scene_falls_back_after_reset"])
            .env("VONK_RUNTIME_SMOKE", "1")
            .env("SDL_VIDEODRIVER", "dummy")
            .env("SDL_AUDIODRIVER", "dummy")
            .status()?;
        assert!(status.success());
        return Ok(());
    }
    let mut window = vonk_window::Window::new("Fallback", 2, 1)?;
    let mut scratch = Canvas::new(2, 1)?;
    let mut scene = Scene::default();
    scene.push(0, Rect::new(1, 0, 1, 1), Paint::Solid(Color::rgb(4, 5, 6)));
    let clear = Color::rgb(1, 2, 3);
    assert!(present_scene(&mut window, &mut scene, &mut scratch, clear)?);
    assert_eq!(scratch.pixels(), [0; 6]);
    window.invalidate_renderer();
    assert!(!present_scene(
        &mut window,
        &mut scene,
        &mut scratch,
        clear
    )?);
    assert_eq!(scratch.pixels(), [1, 2, 3, 4, 5, 6]);
    Ok(())
}
#[derive(Default)]
struct Game {
    elapsed: u64,
    closed: bool,
    events: usize,
}
impl Application for Game {
    fn update(&mut self, delta: u64) -> Result<()> {
        self.elapsed += delta;
        Ok(())
    }
    fn event(&mut self, _: Event) {
        self.events += 1;
    }
    fn shutdown(&mut self) {
        self.closed = true;
    }
}
#[test]
fn focus_invalidates_audio_and_quit_skips_update() {
    let mut game = Game::default();
    let f = advance(&mut game, [Event::Focus(false)], 9).unwrap();
    assert!(f.refresh && f.clear_audio);
    assert!(
        advance(&mut game, [Event::Quit, Event::Focus(true)], 90)
            .unwrap()
            .quit
    );
    assert!(game.closed);
    assert_eq!((game.events, game.elapsed), (1, 9));
}
