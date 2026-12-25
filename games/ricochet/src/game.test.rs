include!("game.rs");

#[cfg(feature = "ecs")]
#[test]
fn brick_sparks_expire_after_sixteen_ticks() {
    let mut game = playing();
    for _ in 0..180 {
        game.tick().unwrap();
        if game.score > 0 {
            break;
        }
    }
    let spark = game.sparks.query::<(Point2, u8)>().next().unwrap().0;
    for _ in 0..15 {
        game.tick().unwrap();
    }
    assert!(game.sparks.contains(spark));
    game.tick().unwrap();
    assert!(!game.sparks.contains(spark));
}

#[cfg(feature = "debug-tools")]
#[test]
fn debug_steps_ignore_steering_and_elapsed_time() {
    let mut g = playing();
    let mut reference = playing();
    let press = |key| Event::Button(Button::Key(key), true);
    for k in [Key::Left, Key::Up, Key::S, Key::L, Key::R, Key::Right] {
        g.event(press(k));
    }
    g.event(Event::Pointer(37, 200));
    g.update(u64::MAX).unwrap();
    assert_eq!(g.paddle, reference.paddle);
    assert_eq!(g.ticks, 0);
    for _ in 0..2 {
        g.event(press(Key::Down));
    }
    g.update(u64::MAX).unwrap();
    reference.update(STEP * 2).unwrap();
    assert_eq!(
        (g.ball, g.paddle, g.ticks),
        (reference.ball, reference.paddle, 2)
    );
    g.event(press(Key::R));
    g.update(u64::MAX).unwrap();
    assert_eq!(g.ticks, 2);
    g.event(press(Key::R));
    g.event(Event::Focus(false));
    g.event(press(Key::Down));
    g.update(STEP).unwrap();
    assert_eq!(g.phase, Phase::Paused);
    assert_eq!(g.ticks, 2);
    g.event(press(Key::Q));
    assert!(g.quitting());
}

#[test]
fn fast_ball_hits_thin_brick_before_crossing_it() {
    let ball = bounds(20., 100., 8., 8.);
    let brick = bounds(10., 40., 50., 10.);
    let (time, normal) = impact(&ball, [0., -100.], &brick).unwrap().unwrap();
    assert!((time - 0.5).abs() < 1e-6);
    assert_eq!(normal, [0., -1.]);
}

fn playing() -> Game {
    let mut game = Game::new().unwrap();
    game.event(Event::Button(Button::Key(Key::Space), true));
    game
}

#[test]
fn wall_reflects_and_preserves_unused_travel() {
    let mut g = playing();
    g.ball = Point2::new(25., 310.);
    g.velocity = Vector2::new(-5., 1.);
    g.tick().unwrap();
    assert!((g.ball.x - 28.).abs() < 0.01);
    assert!((g.ball.y - 311.).abs() < 0.01);
}

#[test]
fn moving_bumper_catches_a_slow_ball_from_the_side() {
    let mut g = playing();
    g.ball = Point2::new(172.5, 252.);
    g.velocity = Vector2::new(0.1, 1.);
    g.tick().unwrap();
    assert!(g.velocity.x > g.drift);
    assert!(g.ball.x > g.bumper + 42.);
}

#[test]
fn paddle_edges_steer_the_return() {
    for sign in [-1., 1.] {
        let mut g = playing();
        g.ball = Point2::new(320. + sign * 44., 427.);
        g.velocity = Vector2::new(0., 2.);
        g.tick().unwrap();
        assert!(g.velocity.y < 0. && g.velocity.x * sign > 1.);
    }
}

#[test]
fn wide_expires_and_shield_saves_one_miss() {
    let mut g = playing();
    for kind in [Bonus::Wide, Bonus::Shield] {
        g.drops.push((Point2::new(320., 430.), kind));
    }
    g.tick().unwrap();
    assert_eq!(g.half_width(), 76.);
    assert!(g.shield && g.drops.is_empty());
    g.wide = 1;
    g.ball = Point2::new(80., 459.);
    g.velocity = Vector2::new(1., 2.);
    g.tick().unwrap();
    assert!(g.velocity.y < 0. && !g.shield);
    assert_eq!(g.half_width(), 48.);
    assert_eq!(g.lives, 3);
}

#[test]
fn focus_loss_freezes_play_and_releases_keys() {
    let mut g = playing();
    g.event(Event::Button(Button::Key(Key::Left), true));
    g.event(Event::Focus(false));
    let start = g.ball;
    g.update(STEP * 5).unwrap();
    assert_eq!(g.ball, start);
    g.event(Event::Button(Button::Key(Key::P), true));
    g.update(STEP).unwrap();
    assert_ne!(g.ball, start);
    assert_eq!(g.paddle, 320.);
}

#[test]
fn three_misses_end_run_and_retry_resets_score() {
    let mut g = playing();
    g.score = 500;
    for remaining in (0..3).rev() {
        g.event(Event::Button(Button::Mouse(1), true));
        g.ball = Point2::new(50., 483.);
        g.velocity = Vector2::new(0., 2.);
        g.tick().unwrap();
        assert_eq!(g.lives, remaining);
    }
    assert_eq!(g.phase, Phase::Lost);
    g.event(Event::Button(Button::Key(Key::Enter), true));
    assert_eq!((g.phase, g.lives, g.score), (Phase::Ready, 3, 0));
}

#[test]
fn launch_produces_audio_and_mute_clears_it() {
    let mut g = playing();
    let mut output = [0.; 256];
    g.mix(&mut output);
    assert!(output.iter().any(|&v| v != 0.));
    g.event(Event::Button(Button::Key(Key::M), true));
    g.mix(&mut output);
    assert_eq!(output, [0.; 256]);
}

#[test]
fn pointer_player_can_clear_all_three_stages() {
    let mut g = Game::new().unwrap();
    let mut returns = 0;
    for _ in 0..180_000 {
        if g.phase == Phase::Ready {
            g.event(Event::Button(Button::Mouse(1), true));
        }
        if g.phase != Phase::Playing {
            break;
        }
        let falling = g.velocity.y > 0.;
        let offset = (returns * 23 % 67) - 33;
        g.event(Event::Pointer(g.ball.x.round() as i32 + offset, 420));
        g.update(STEP).unwrap();
        if falling && g.velocity.y < 0. && g.ball.y > 400. {
            returns += 1;
        }
    }
    assert_eq!(
        g.phase,
        Phase::Won,
        "stage {}, {} bricks left",
        g.stage,
        g.bricks.len()
    );
    assert_eq!(g.score, 12_500);
}
