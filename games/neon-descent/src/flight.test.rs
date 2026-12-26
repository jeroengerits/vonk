include!("flight.rs");

#[test]
fn first_crystal_is_reachable_without_steering() {
    let mut flight = Flight::default();
    for _ in 0..120 {
        flight.tick(0);
    }
    assert_eq!((flight.gates, flight.charge), (1, 1));
}

#[test]
fn boost_protects_the_last_tick_and_consumes_charge_once() {
    let mut f = Flight {
        angle: 180,
        remaining: 1,
        ..Flight::default()
    };
    assert_eq!(f.ignite(), None);
    f.charge = FULL;
    assert_eq!(f.ignite(), Some(Effect::Boost));
    assert_eq!(f.charge, 0);
    f.boost = 1;
    assert_eq!(f.tick(0), Some(Effect::Clear));
    assert_eq!((f.score, f.hull), (200, 3));
    f.remaining = 1;
    assert_eq!(f.tick(0), Some(Effect::Hit));
}

#[test]
fn steering_can_reach_crystals_at_top_speed() {
    let mut f = Flight::default();
    for _ in 0..4000 {
        let delta = (f.course[0].angle - f.angle + 180).rem_euclid(360) - 180;
        f.tick(delta.signum() as i8);
    }
    assert!(f.gates > 60);
    assert_eq!(f.score, f.gates * 150);
    assert_eq!(f.hull, 3);
}
