include!("main.rs");

#[test]
fn preview_is_a_complete_frame_and_preserves_existing_files() -> Result<()> {
    let path = std::env::temp_dir().join(format!("reed-{}.ppm", std::process::id()));
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_reed-patrol"));
    cmd.arg("--preview").arg(&path);
    assert!(cmd.output()?.status.success());
    let pixels = std::fs::read(&path)?;
    let repeated = cmd.output()?;
    let after = std::fs::read(&path)?;
    std::fs::remove_file(path)?;
    assert!(!repeated.status.success());
    assert_eq!(pixels, after);
    let header = b"P6\n768 488\n255\n";
    assert!(pixels.starts_with(header));
    assert_eq!(pixels.len(), header.len() + 768 * 488 * 3);
    Ok(())
}

#[test]
fn short_taps_and_focus_loss_keep_input_order() {
    let mut app = Patrol::new();
    let key = |k| Event::Button(Button::Key(k), true);
    app.event(key(Key::Enter));
    app.event(Event::Pointer(112, 248));
    for down in [true, false] {
        app.event(Event::Button(Button::Mouse(3), down));
    }
    app.step();
    assert!(app.game.beam.is_some());
    assert!(app.game.aim.is_none());
    app.event(Event::Focus(false));
    app.event(key(Key::Enter));
    app.step();
    assert_eq!(app.game.phase, Phase::Paused);
    assert_eq!(app.game.time, 1);
    app.event(Event::Focus(true));
    app.event(key(Key::P));
    app.event(key(Key::R));
    assert_eq!(app.game.time, 0);
    assert!(!app.event(Event::Quit));
}

#[test]
fn move_and_pulse_use_event_time_pointer_and_ignore_letterboxing() {
    let mut app = Patrol::new();
    let click = Event::Button(Button::Mouse(1), true);
    app.event(click);
    app.event(Event::Pointer(240, 248));
    app.event(click);
    app.event(Event::Pointer(-1, -1));
    app.event(Event::Button(Button::Key(Key::Space), true));
    assert_eq!(app.game.charges, 3);
    assert_eq!(app.game.path.back(), Some(&Point(240, 208)));
    app.event(Event::Pointer(208, 216));
    app.event(Event::Button(Button::Key(Key::Space), true));
    assert_eq!(app.game.charges, 2);
    assert_eq!(app.game.score, 100);
}

#[test]
fn cues_are_audible_and_fit_the_queue() {
    for cue in [Cue::Order, Cue::Fire, Cue::Blast, Cue::Hit, Cue::Clear] {
        let block = sound(cue);
        assert!(block.len() <= 4800 && block.iter().all(|s| s.abs() <= 0.26));
        assert!(block.iter().any(|s| s.abs() > 0.05));
    }
}
