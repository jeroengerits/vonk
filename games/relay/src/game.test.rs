include!("game.rs");

#[test]
fn pause_saves_and_continue_restores_a_partial_match() -> Result<()> {
    let path = std::env::temp_dir().join(format!("night-relay-{}.nr", std::process::id()));
    assert!(!path.exists());
    let mut game = Game::new(Some(path.clone()))?;
    tap(&mut game, Key::Enter);
    for _ in 0..160 {
        game.update(STEP)?;
    }
    tap(&mut game, Key::P);
    let mut next = Game::new(Some(path.clone()))?;
    std::fs::remove_file(path)?;
    next.resume();
    assert_eq!(next.phase, Phase::Playing);
    assert_eq!(next.court, game.court);
    Ok(())
}
fn tap(g: &mut Game, key: Key) {
    g.event(Event::Button(Button::Key(key), true));
    g.event(Event::Button(Button::Key(key), false));
}

#[test]
fn match_replays_to_the_same_final_score_and_position() -> Result<()> {
    let mut g = Game::new(None)?;
    tap(&mut g, Key::Enter);
    for _ in 0..5000 {
        g.update(STEP)?;
        if g.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(g.phase, Phase::Over);
    let end = g.tape.restore();
    assert_eq!(g.court, end);
    tap(&mut g, Key::L);
    for _ in 0..g.tape.frames.len() {
        g.update(STEP)?;
    }
    assert_eq!(g.court, end);
    assert_eq!(g.phase, Phase::Over);
    Ok(())
}

#[test]
fn local_players_pause_and_restart() -> Result<()> {
    let mut g = Game::new(None)?;
    g.mode = 3;
    tap(&mut g, Key::Enter);
    g.event(Event::Button(Button::Key(Key::W), true));
    g.event(Event::Button(Button::Key(Key::Down), true));
    g.update(8 * STEP)?;
    assert!(g.court.pads[0] < MID * U && g.court.pads[1] > MID * U);
    tap(&mut g, Key::P);
    g.update(8 * STEP)?;
    assert_eq!(g.tape.frames.len(), 8);
    tap(&mut g, Key::R);
    assert_eq!(g.court, Court::default());
    Ok(())
}

#[test]
fn controllers_use_instance_ids_and_focus_loss_clears_inputs() -> Result<()> {
    let mut g = Game::new(None)?;
    g.mode = 3;
    g.event(Event::Button(Button::Controller(22, 0), true));
    g.event(Event::Button(Button::Controller(22, 12), true));
    g.event(Event::Button(Button::Controller(53, 11), true));
    g.update(STEP)?;
    assert_eq!(Tape::movement(g.tape.frames.bytes()[0]), [1, -1]);
    g.event(Event::Focus(false));
    assert!(g.held.is_empty());
    assert_eq!(g.phase, Phase::Paused);
    Ok(())
}
