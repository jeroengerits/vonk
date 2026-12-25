include!("flight.rs");

#[cfg(feature = "debug-tools")]
#[test]
fn debugger_steps_without_held_thrust_or_elapsed_time() {
    let mut g = launch();
    let click = |n| Event::Button(Button::Mouse(n), true);
    key(&mut g, Key::Up, true);
    g.event(click(3));
    g.update(STEP * 10).unwrap();
    assert_eq!(g.ticks, 0);
    g.event(click(1));
    g.update(0).unwrap();
    assert_eq!((g.ticks, g.fuel), (1, CAPACITY));
    g.event(click(3));
    g.update(STEP * 10).unwrap();
    assert_eq!(g.ticks, 1);
    g.update(STEP).unwrap();
    assert_eq!(g.ticks, 2);
}

#[cfg(feature = "ecs")]
#[test]
fn exhaust_expires_after_coasting_and_clears_on_retry() {
    let mut g = launch();
    let count = |g: &Flight| g.exhaust.query::<(Point2, u8)>().count();
    key(&mut g, Key::Up, true);
    g.update(STEP).unwrap();
    assert!(count(&g) > 0);
    key(&mut g, Key::Up, false);
    for _ in 0..24 {
        g.update(STEP).unwrap();
    }
    assert_eq!(count(&g), 0);
    key(&mut g, Key::Up, true);
    g.update(STEP).unwrap();
    key(&mut g, Key::R, true);
    assert_eq!(count(&g), 0);
}

#[test]
fn crossing_paths_hit_even_if_the_endpoints_are_clear() {
    assert!(
        intersects(
            Point2::ORIGIN,
            Vector2::new(120., 0.),
            Point2::new(60., 60.),
            Vector2::new(0., -120.),
            16.
        )
        .unwrap()
    );
}

fn key(g: &mut Flight, k: Key, down: bool) {
    g.event(Event::Button(Button::Key(k), down));
}

fn launch() -> Flight {
    let mut g = Flight::new(42).unwrap();
    key(&mut g, Key::Space, true);
    g
}

#[test]
fn retry_rebuilds_the_same_field_and_new_route_changes_it() {
    let mut g = launch();
    let original = g.rocks.clone();
    g.update(STEP * 8).unwrap();
    assert_ne!(original, g.rocks);
    key(&mut g, Key::R, true);
    assert_eq!(original, g.rocks);
    key(&mut g, Key::S, true);
    assert_eq!(g.seed, 43);
    assert_ne!(original, g.rocks);
}

#[test]
fn turning_preserves_momentum_burn_and_brake_use_fuel() {
    let mut g = launch();
    let initial = g.velocity;
    key(&mut g, Key::Right, true);
    g.update(10 * STEP).unwrap();
    assert_eq!(g.velocity, initial);
    assert_eq!(g.fuel, CAPACITY);
    key(&mut g, Key::Right, false);
    key(&mut g, Key::Up, true);
    g.update(5 * STEP).unwrap();
    assert!(g.velocity.y > 0. && g.velocity.x > initial.x);
    let speed = g.velocity.length();
    key(&mut g, Key::Down, true);
    g.update(5 * STEP).unwrap();
    assert!(g.velocity.length() < speed);
    assert_eq!(g.fuel, CAPACITY - 10);
}

#[test]
fn focus_loss_freezes_asteroids_and_releases_thrust() {
    let mut g = launch();
    let rocks = g.rocks.clone();
    key(&mut g, Key::Up, true);
    g.event(Event::Focus(false));
    g.update(9 * STEP).unwrap();
    assert_eq!(g.rocks, rocks);
    assert_eq!(g.pos, START);
    key(&mut g, Key::P, true);
    g.update(STEP).unwrap();
    assert_eq!(g.fuel, CAPACITY);
    assert_ne!(g.pos, START);
}

#[test]
fn empty_tank_can_coast_to_one_cell_then_runs_out_of_time() {
    let mut g = launch();
    g.fuel = 0;
    g.cells = vec![START + Vector2::new(22., 0.)];
    g.update(2 * STEP).unwrap();
    assert_eq!(g.fuel, 220);
    assert!(g.cells.is_empty());
    g.rocks.clear();
    g.velocity = Vector2::new(0.1, 0.);
    g.fuel = 0;
    for _ in 0..719 {
        g.tick().unwrap();
    }
    assert_eq!(g.phase, Phase::Flight);
    g.tick().unwrap();
    assert_eq!(g.phase, Phase::Stranded);
}

#[test]
fn three_impacts_end_a_flight_and_retry_restores_hull() {
    let mut g = launch();
    for remaining in (0..3).rev() {
        key(&mut g, Key::Space, true);
        g.pos = g.rocks[0].pos;
        g.tick().unwrap();
        assert_eq!(g.hull, remaining);
        if remaining > 0 {
            assert_eq!(g.pos, START);
        }
    }
    assert_eq!(g.phase, Phase::Wrecked);
    key(&mut g, Key::Space, true);
    assert_eq!((g.phase, g.sector, g.hull), (Phase::Ready, 1, 3));
}

#[test]
fn launch_audio_is_mutable() {
    let mut g = launch();
    let mut samples = [0.; 128];
    g.mix(&mut samples);
    assert!(samples.iter().any(|&v| v != 0.));
    key(&mut g, Key::M, true);
    g.mix(&mut samples);
    assert_eq!(samples, [0.; 128]);
}

fn aim(g: &mut Flight, target: Point2) {
    for _ in 0..110 {
        let desired = (target - g.pos).normalize();
        let cross = g.direction().perp_dot(desired);
        if cross.abs() < 0.017 && desired.dot(g.direction()) > 0. {
            return;
        }
        let turn = if cross < 0. { Key::Left } else { Key::Right };
        key(g, turn, true);
        g.update(STEP).unwrap();
        key(g, turn, false);
    }
    panic!("failed to aim at {target:?}");
}

#[test]
fn fly_all_three_sectors_using_only_keyboard_input() {
    let mut g = Flight::new(42).unwrap();
    for sector in 1..=3 {
        assert_eq!(g.sector, sector);
        let cell = g.cells[0];
        aim(&mut g, cell);
        key(&mut g, Key::Space, true);
        for _ in 0..500 {
            if (cell - g.pos).length() < 11. {
                break;
            }
            g.update(STEP).unwrap();
        }
        key(&mut g, Key::Down, true);
        g.update(STEP * 10).unwrap();
        g.update(STEP * 10).unwrap();
        key(&mut g, Key::Down, false);
        assert_eq!(g.cells.len(), 1);
        let gate = g.gate;
        aim(&mut g, gate);
        key(&mut g, Key::Up, true);
        for _ in 0..40 {
            g.update(STEP).unwrap();
        }
        key(&mut g, Key::Up, false);
        for _ in 0..550 {
            if g.phase != Phase::Flight {
                break;
            }
            g.update(STEP).unwrap();
        }
        assert_eq!(g.hull, 3);
    }
    assert_eq!(g.phase, Phase::Arrived);
}
