include!("main.rs");

#[test]
fn profile_tour_advances_three_courses_at_the_original_pace() {
    let mut game = Game::new(None).unwrap();
    game.profile_tour = true;
    game.start();
    let mut expected = Race::new(SEED);
    for stage in 0..3 {
        game.event(Event::Focus(false));
        game.event(Event::Button(Button::Key(Key::R), true));
        assert!(game.mode == Mode::Countdown);
        for _ in 0..3 * HZ {
            game.update(STEP).unwrap();
        }
        assert!(game.mode == Mode::Riding);
        while expected.riders[0].finish == 0 {
            expected.tick(START_INPUT);
            game.update(STEP).unwrap();
            assert!(expected.ticks < 600 * HZ);
        }
        assert_eq!(game.race, expected);
        assert!(game.mode == Mode::Results);
        game.update(0).unwrap();
        assert_eq!(game.quitting(), stage == 2);
        expected.next();
    }
}

#[test]
fn desktop_pose_interpolates_without_changing_race_ticks() {
    let mut game = Game::new(None).unwrap();
    game.mode = Mode::Riding;
    game.race.riders[0].speed = 9.;
    game.race.riders[0].phase = std::f32::consts::TAU - 0.001;
    let mut expected = game.race.clone();
    let start = expected.riders[0];
    expected.tick(game.input);
    game.update(STEP + STEP / 2).unwrap();
    let pose = game.visual_race().riders[0];
    assert!(start.d < pose.d && pose.d < expected.riders[0].d);
    assert!(pose.phase > start.phase);
    assert_eq!(game.race, expected);
    game.start();
    assert_eq!(game.visual_race(), game.race);
}

#[test]
fn ride_audio_is_continuous_and_stops_on_mute_or_focus_loss() {
    let mut game = Game::new(None).unwrap();
    game.mode = Mode::Riding;
    game.update(STEP).unwrap();
    let mut samples = [0.; 960];
    game.mix(&mut samples);
    assert!(samples.iter().any(|s| s.abs() > 0.01));
    game.event(Event::Button(Button::Key(Key::M), true));
    game.mix(&mut samples);
    assert_eq!(samples, [0.; 960]);
    game.event(Event::Button(Button::Key(Key::M), false));
    game.event(Event::Button(Button::Key(Key::M), true));
    game.mix(&mut samples);
    assert!(samples.iter().any(|s| s.abs() > 0.01));
    game.event(Event::Focus(false));
    game.mix(&mut samples);
    assert_eq!(samples, [0.; 960]);
}

#[test]
fn countdown_clicks_focus_loss_and_restart() {
    let mut g = Game::new(None).unwrap();
    let press = |g: &mut Game, k| g.event(Event::Button(Button::Key(k), true));
    press(&mut g, Key::Enter);
    for _ in 0..15 {
        g.update(STEP * 10).unwrap();
    }
    assert!(g.mode == Mode::Riding);
    g.event(Event::Pointer(635, 505));
    g.event(Event::Button(Button::Mouse(1), true));
    g.update(0).unwrap();
    g.event(Event::Button(Button::Mouse(1), false));
    g.update(STEP).unwrap();
    assert_eq!(g.race.riders[0].watts, 810.);
    g.update(STEP).unwrap();
    assert_eq!(g.race.riders[0].watts, 810.);
    g.event(Event::Pointer(420, 525));
    g.event(Event::Button(Button::Mouse(1), true));
    g.event(Event::Pointer(360, 500));
    assert_eq!(g.input.effort, 25);
    press(&mut g, Key::Up);
    g.event(Event::Focus(false));
    g.event(Event::Pointer(540, 525));
    let frozen = g.race.clone();
    g.update(STEP * 8).unwrap();
    assert_eq!(g.race, frozen);
    press(&mut g, Key::P);
    g.update(STEP).unwrap();
    assert_eq!(g.race.riders[0].watts, 100.);
    press(&mut g, Key::R);
    assert_eq!(g.race, Race::new(SEED));
    assert_eq!(g.input.effort, 75);
}

#[test]
fn select_a_wheel_in_both_cameras_then_attack_until_exhausted() {
    let mut g = Game::new(None).unwrap();
    g.mode = Mode::Riding;
    let click = |g: &mut Game, x, y| {
        g.event(Event::Pointer(x, y));
        g.event(Event::Button(Button::Mouse(1), true));
        g.event(Event::Button(Button::Mouse(1), false));
    };
    for wide in [false, true] {
        g.wide = wide;
        let (x, y) = if wide { (398, 274) } else { (353, 254) };
        click(&mut g, x, y);
        assert_eq!(g.input.order, Order::Follow(1));
        click(&mut g, x, y);
        assert_eq!(g.input.order, Order::Pace);
    }
    click(&mut g, 398, 274);
    click(&mut g, 630, 510);
    assert_eq!(g.input.order, Order::Sprint);
    for _ in 0..1200 {
        g.step();
    }
    assert!(g.race.riders[0].exhausted);
    click(&mut g, 630, 510);
    assert_eq!(g.input.order, Order::Pace);
    click(&mut g, 300, 526);
    for _ in 0..450 {
        g.step();
    }
    assert!(!g.race.riders[0].exhausted);
    assert_eq!(g.race.riders[0].watts, 0.);
}

#[test]
fn only_complete_tours_set_a_record() {
    let path = std::env::temp_dir().join(format!("col-record-{}", std::process::id()));
    let mut g = Game::new(Some(path.clone())).unwrap();
    for (stage, length) in race::LENGTH.into_iter().enumerate() {
        g.mode = Mode::Riding;
        g.countdown = 0;
        for r in &mut g.race.riders {
            r.d = length - 0.01;
        }
        g.step();
        assert!(g.mode == Mode::Results);
        assert_eq!(path.exists(), stage == 2);
        g.event(Event::Button(Button::Key(Key::Enter), true));
    }
    assert_eq!(Game::new(Some(path.clone())).unwrap().best, Some(3));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn rolling_start_without_save() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_col-dor"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("13 riders"));
}
