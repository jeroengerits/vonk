include!("game.rs");

#[test]
fn cover_blocks_fire_but_a_limited_pulse_can_reach_over_it() {
    let mut g = Game::new(0, 0);
    let drone = Point::cell(6, 5);
    assert!(!g.visible(START, drone));
    g.shoot(drone);
    assert_eq!(g.beam, None);
    g.pulse(EXIT);
    assert_eq!(g.charges, 3);
    g.pulse(drone);
    assert_eq!(g.score, 100);
    for _ in 0..4 {
        g.pulse(drone);
    }
    assert_eq!((g.charges, g.score), (0, 100));
}

#[test]
fn loss_and_retry_restore_the_mission_checkpoint() {
    let mut g = Game::new(1, 1200);
    g.order(Point::cell(6, 6));
    g.order(Point::cell(8, 6));
    assert_eq!(g.path.back(), Some(&Point::cell(6, 6)));
    for _ in 0..1200 {
        g.tick();
    }
    assert_eq!(g.phase, Phase::Lost);
    let frozen = g.time;
    g.tick();
    assert_eq!(g.time, frozen);
    g.next();
    assert_eq!(
        (g.phase, g.lead(), g.score, g.health, g.time),
        (Phase::Play, START, 1200, 9, 0)
    );
    assert!(g.bolts.is_empty() && g.path.is_empty() && g.burst.is_none());
}

#[test]
fn all_routes_reach_the_boat_and_require_both_radios() {
    let mut game = Game::new(0, 0);
    for level in 0..3 {
        assert_eq!(game.level, level);
        assert!(!game.route(EXIT).is_empty());
        game.order(Point(EXIT.0 + 28, EXIT.1));
        assert_eq!(game.path.back(), Some(&EXIT));
        for _ in 0..800 {
            game.tick();
        }
        assert_ne!(game.phase, Phase::Clear);
        game.retry();
        for radio in game.targets.clone().into_iter().filter(|t| t.radio) {
            game.order(radio.pos);
            for _ in 0..650 {
                let at = game.lead();
                game.aim = Some(
                    game.targets
                        .iter()
                        .filter(|t| !t.radio && at.distance(t.pos) < 160 && game.visible(at, t.pos))
                        .min_by_key(|t| at.distance(t.pos))
                        .map_or(radio.pos, |t| t.pos),
                );
                game.tick();
                if !game.targets.iter().any(|t| t.radio && t.pos == radio.pos) {
                    break;
                }
            }
        }
        assert!(game.open());
        game.order(EXIT);
        for _ in 0..900 {
            game.tick();
        }
        assert_eq!(game.phase, Phase::Clear);
        game.next();
    }
    assert_eq!(game.phase, Phase::Won);
    game.order(EXIT);
    game.pulse(START);
    assert_eq!(game.charges, 3);
    game.next();
    assert_eq!((game.level, game.score, game.phase), (0, 0, Phase::Play));
}
