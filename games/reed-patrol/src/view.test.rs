include!("main.rs");

#[test]
fn incoming_fire_blast_and_extraction_change_the_field() -> Result<()> {
    let mut app = Patrol::new();
    let mut screen = view::Screen::new()?;
    let g = &mut app.game;
    g.next();
    g.order(Point::cell(6, 6));
    for _ in 0..180 {
        g.tick();
        if !g.bolts.is_empty() {
            break;
        }
    }
    assert!(!g.bolts.is_empty());
    g.aim = Some(game::START);
    let incoming = screen.draw(&app).to_vec();
    app.game.pulse(app.game.lead());
    assert!(app.game.burst.is_some());
    let blast = screen.draw(&app).to_vec();
    assert_ne!(blast, incoming);
    app.game.targets.clear();
    app.game.message = ("", 0);
    let boat = screen.draw(&app);
    assert_ne!(&boat[456 * 768 * 3..], &blast[456 * 768 * 3..]);
    Ok(())
}

#[test]
fn each_phase_draws_and_frozen_frames_repeat() -> Result<()> {
    let mut app = Patrol::new();
    let mut screen = view::Screen::new()?;
    let title = screen.draw(&app).to_vec();
    assert_eq!(title.len(), 768 * 488 * 3);
    for level in 0..3 {
        app.game = Game::new(level, 0);
        for phase in [
            Phase::Play,
            Phase::Paused,
            Phase::Lost,
            Phase::Clear,
            Phase::Won,
        ] {
            app.game.phase = phase;
            let pixels = screen.draw(&app).to_vec();
            assert_ne!(pixels, title);
            assert_eq!(pixels, screen.draw(&app));
        }
    }
    Ok(())
}
