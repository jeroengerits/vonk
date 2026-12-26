include!("game.rs");

fn tap(key: Key) -> [Event; 2] {
    [true, false].map(|pressed| Event::Button(Button::Key(key), pressed))
}

#[test]
fn tap_survives_zero_updates_and_focus_loss_freezes_play() -> Result<()> {
    let mut game = Game::new(None)?;
    runtime::advance(
        &mut game,
        tap(Key::Enter).into_iter().chain(tap(Key::Right)),
        0,
    )?;
    game.update(STEP * 2)?;
    assert_eq!(game.flight.angle, 5);
    game.event(Event::Button(Button::Key(Key::Left), true));
    game.event(Event::Focus(false));
    game.update(STEP * 2)?;
    assert_eq!(game.flight.distance, 32);
    runtime::advance(&mut game, tap(Key::P), STEP)?;
    assert_eq!(game.flight.angle, 5);
    assert_eq!(game.flight.distance, 48);
    Ok(())
}

#[test]
fn crash_records_best_and_retry_resets_run() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("neon-descent-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let path = Some(dir.join("best.nd"));
    let mut game = Game::new(path.clone())?;
    runtime::advance(&mut game, tap(Key::Enter), STEP)?;
    let mut audio = [0.; 800];
    game.mix(&mut audio);
    assert!(audio.iter().any(|&v| v != 0.));
    for _ in 0..1200 {
        game.update(STEP)?;
    }
    assert_eq!(game.phase, Phase::Wreck);
    assert!(game.best >= 150);
    assert_eq!(Game::new(path.clone())?.best, game.best);
    runtime::advance(&mut game, tap(Key::R), 0)?;
    assert_eq!(game.flight, Flight::default());
    game.flight.score = 600;
    runtime::advance(&mut game, tap(Key::Escape), 0)?;
    let mut restored = Game::new(path)?;
    runtime::advance(&mut restored, tap(Key::Right), 0)?;
    assert_eq!(restored.ship, 1);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
