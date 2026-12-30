use vonk_runtime::*;
#[cfg(feature = "gpu")]
#[test]
fn scene_falls_back_after_reset() -> Result<()> {
    use vonk_render::Color;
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
    let (mut scene, mut scratch) = frame::scene();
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
    struct Image([u8; 6]);
    impl View<Game> for Image {
        fn update(&mut self, _: &Game) -> bool {
            self.0[0] += 1;
            true
        }
        fn pixels(&self) -> &[u8] {
            &self.0
        }
    }
    let mut game = Game::default();
    let mut image = Image([0; 6]);
    assert!(image.update(&game));
    assert_eq!(image.pixels(), &[1, 0, 0, 0, 0, 0]);
    run(
        &mut window,
        &mut game,
        &mut image,
        std::time::Duration::ZERO,
        Some(1),
    )?;
    assert_eq!(image.pixels()[0], 2);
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
fn application_callbacks_distinguish_shutdown_from_quit_requests() {
    let mut game = Game::default();
    assert!(game.controls().is_none());
    assert_eq!(game.audio_context(), 0);
    game.event(Event::Focus(true));
    game.update(7).unwrap();
    game.shutdown();
    assert!(game.closed);
    assert!(!game.quitting());
    assert_eq!((game.events, game.elapsed), (1, 7));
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
    assert!(game.mixer().is_some());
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

#[path = "../tests/support/frame.rs"]
mod frame;

#[test]
fn focus_changes_sound_context_without_resetting_elapsed_time() -> Result<()> {
    let mut game = frame::Game::new();
    assert_eq!(game.audio_context(), 1);
    game.event(Event::Focus(false));
    assert!(!game.focused);
    assert_eq!(game.audio_context(), 0);
    game.update(16_666_667)?;
    assert_eq!(game.elapsed, 16_666_667);
    let result = advance(&mut game, [Event::Focus(true)], 7)?;
    assert!(result.refresh && result.clear_audio);
    assert_eq!(game.audio_context(), 1);
    assert_eq!(game.elapsed, 16_666_674);
    Ok(())
}

#[test]
fn live_controls_distinguish_muting_quit_requests_and_shutdown() -> Result<()> {
    let mut game = frame::Game::new();
    assert!(!game.muted());
    assert!(!game.quitting());
    game.controls.toggle_mute();
    assert!(game.controls().unwrap().lifecycle.muted());
    assert!(game.muted());
    assert!(!game.quitting());
    assert!(!game.closed);
    game.shutdown();
    assert!(game.closed);
    assert!(!game.quitting());

    let mut game = frame::Game::new();
    game.controls.lifecycle.request_quit();
    assert!(game.quitting());
    assert!(!game.closed);
    assert!(advance(&mut game, [], 16_666_667)?.quit);
    assert!(game.closed);
    assert_eq!(game.elapsed, 0);
    Ok(())
}

#[cfg(feature = "audio")]
#[test]
fn live_mixer_overwrites_the_whole_buffer_and_mute_discards_the_voice() {
    let mut game = frame::Game::new();
    assert!(game.mixer().unwrap().play(vonk_audio::Cue::Rise));
    let mut samples = [f32::NAN; 480];
    game.mix(&mut samples);
    assert!(samples.iter().all(|v| (-1.0..=1.0).contains(v)));
    assert!(samples.iter().any(|&v| v != 0.));
    let mut prepared = frame::Game::sounding();
    let mut split = [f32::NAN; 480];
    prepared.mix(&mut split[..137]);
    prepared.mix(&mut split[137..]);
    assert_eq!(samples, split);
    game.controls.toggle_mute();
    game.controls.toggle_mute();
    game.mix(&mut samples);
    assert_eq!(samples, [0.; 480]);
}

#[cfg(feature = "desktop")]
#[test]
fn packed_image_reports_changes_only_when_the_first_red_byte_changes() -> Result<()> {
    let mut game = frame::Game::new();
    game.update(7)?;
    let mut image = frame::Image::blank();
    assert!(image.update(&game));
    let mut expected = [0; 32 * 32 * 3];
    expected[0] = 7;
    assert_eq!(image.pixels(), expected);
    assert!(!image.update(&game));
    game.update(256)?;
    assert!(!image.update(&game));
    game.update(1)?;
    assert!(image.update(&game));
    expected[0] = 8;
    assert_eq!(image.pixels(), expected);
    Ok(())
}

#[test]
fn focus_loss_precedes_the_update_and_quit_stops_delivery() -> Result<()> {
    let mut game = frame::Game::new();
    let frame = advance(&mut game, [Event::Focus(false)], 16_666_667)?;
    assert!(frame.refresh && frame.clear_audio && !frame.quit);
    assert_eq!(game.focused_at_update, Some(false));
    assert_eq!((game.updates, game.elapsed), (1, 16_666_667));
    let frame = advance(&mut game, [Event::Quit, Event::Focus(true)], 7)?;
    assert!(frame.quit && game.closed && !game.focused);
    assert_eq!((game.updates, game.elapsed), (1, 16_666_667));
    Ok(())
}

#[cfg(feature = "audio")]
#[test]
fn twelve_voices_fit_and_muting_releases_every_slot_immediately() {
    use vonk_audio::Cue;
    let mut empty = Controls::new(12);
    assert!(!empty.lifecycle.muted() && !empty.lifecycle.quitting());
    let mut output = [f32::NAN; 64];
    empty.mixer.render(&mut output);
    assert_eq!(output, [0.; 64]);
    let mut controls = frame::full_controls();
    assert!(!controls.mixer.play(Cue::Rise));
    controls.toggle_mute();
    assert!(controls.lifecycle.muted());
    controls.mixer.render(&mut output);
    assert_eq!(output, [0.; 64]);
    for _ in 0..12 {
        assert!(controls.mixer.play(Cue::Rise));
    }
    controls.toggle_mute();
    assert!(!controls.lifecycle.muted());
    controls.mixer.render(&mut output);
    assert_eq!(output, [0.; 64]);
}

#[cfg(feature = "desktop")]
#[test]
fn bounded_loop_updates_before_drawing_and_skips_a_quitting_frame() -> Result<()> {
    if std::env::var_os("VONK_RUNTIME_LOOP_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "bounded_loop_updates_before_drawing_and_skips_a_quitting_frame",
            ])
            .env("VONK_RUNTIME_LOOP_CHILD", "1")
            .env("SDL_VIDEODRIVER", "dummy")
            .env("SDL_AUDIODRIVER", "dummy")
            .status()?;
        assert!(status.success());
        return Ok(());
    }
    let mut window = vonk_window::Window::new("Runtime", 32, 32)?;
    let mut game = frame::Game::new();
    let mut view = frame::Counter([0; 32 * 32 * 3]);
    let period = std::time::Duration::from_millis(1);
    run(&mut window, &mut game, &mut view, period, Some(0))?;
    assert_eq!((game.updates, &view.pixels()[..2]), (0, &[0, 0][..]));
    run(&mut window, &mut game, &mut view, period, Some(1))?;
    assert_eq!(game.updates, 1);
    assert_eq!(&view.pixels()[..2], &[1, 1]);
    assert!(!game.closed);
    game.controls.lifecycle.request_quit();
    run(&mut window, &mut game, &mut view, period, Some(1))?;
    assert!(game.closed);
    assert_eq!(game.updates, 1);
    assert_eq!(&view.pixels()[..2], &[1, 1]);
    Ok(())
}
