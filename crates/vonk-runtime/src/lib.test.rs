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
#[test]
#[cfg(feature = "audio")]
fn shared_controls_clear_voices_and_skip_update_on_quit() {
    struct Game(vonk_runtime::Controls);
    impl vonk_runtime::Application for Game {
        fn controls(&self) -> Option<&vonk_runtime::Controls> {
            Some(&self.0)
        }
        fn mixer(&mut self) -> Option<&mut vonk_audio::Mixer> {
            Some(&mut self.0.mixer)
        }
        fn update(&mut self, _: u64) -> vonk_runtime::Result<()> {
            panic!("quit must skip update")
        }
    }
    use vonk_runtime::Application;
    let mut game = Game(vonk_runtime::Controls::new(1));
    game.0.mixer.play(vonk_audio::Cue::Rise);
    game.0.toggle_mute();
    assert!(game.muted());
    game.0.toggle_mute();
    let mut output = [1.; 64];
    game.mix(&mut output);
    assert_eq!(output, [0.; 64]);
    game.0.lifecycle.request_quit();
    assert!(vonk_runtime::advance(&mut game, [], 1).unwrap().quit);
}
#[cfg(not(feature = "audio"))]
#[test]
fn silent_controls_keep_lifecycle_and_default_silence() {
    let mut controls = Controls::new(0);
    controls.toggle_mute();
    assert!(controls.lifecycle.muted());
    controls.lifecycle.request_quit();
    assert!(controls.lifecycle.quitting());
    let mut output = [1.; 4];
    Game::default().mix(&mut output);
    assert_eq!(output, [0.; 4]);
}
