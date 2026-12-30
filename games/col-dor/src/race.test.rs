include!("race.rs");

#[test]
fn all_stages_finish_and_totals_survive_the_transfer() {
    let mut r = Race::new(72);
    let mut totals = [0; COUNT];
    for (stage, name) in STAGES.iter().enumerate() {
        assert_eq!(r.stage, stage);
        for _ in 0..40000 {
            let me = r.riders[0];
            r.tick(Input {
                effort: 75,
                order: if LENGTH[stage] - me.d < 215. {
                    Order::Sprint
                } else {
                    Order::Pace
                },
            });
            if r.riders[0].finish > 0 {
                break;
            }
        }
        for (i, rider) in r.riders.iter().enumerate() {
            assert!(rider.finish > 0);
            totals[i] += rider.finish;
            assert_eq!(totals[i], rider.total);
        }
        println!(
            "{name}: place {}, {} ticks; GC {}",
            r.position(),
            r.riders[0].finish,
            NAMES[r.standings()[0]]
        );
        let end = r.clone();
        r.tick(Input::default());
        assert_eq!(r, end);
        r.next();
    }
    assert_eq!(r.standings()[0], 0);
}

#[test]
fn shelter_is_directional_and_grass_slows_a_rider() {
    let mut a = Race::new(7);
    assert!(shelter(&a.riders[0], &a.riders) > 0.2);
    let mut b = a.clone();
    b.riders[0].x = 3.45;
    assert_eq!(shelter(&b.riders[0], &b.riders), 0.);
    for _ in 0..35 {
        a.tick(Input::default());
        b.tick(Input::default());
    }
    assert!(a.riders[0].speed > b.riders[0].speed);
    assert!(b.riders[0].x < 3.12);
}

#[test]
fn drafting_and_gradient_change_speed_at_equal_power() {
    let flat = velocity(12., 280., 0., 0., false);
    assert!(velocity(12., 280., 0., 0.35, false) > flat);
    assert!(velocity(12., 280., 0.09, 0., false) < flat);
    assert!(velocity(12., 280., -0.09, 0., false) > flat);
    assert!(velocity(12., 280., 0., 0., true) < flat);
}

#[test]
fn effort_caps_the_chase_and_drafting_saves_energy() {
    let mut chase = Race::new(72);
    let mut solo = chase.clone();
    let mut easy = chase.clone();
    for _ in 0..500 {
        chase.tick(Input {
            effort: 100,
            order: Order::Follow(2),
        });
        solo.tick(Input {
            effort: 100,
            order: Order::Pace,
        });
        easy.tick(Input {
            effort: 25,
            order: Order::Follow(2),
        });
    }
    assert!(chase.riders[0].draft > 0.2);
    assert!(chase.riders[0].energy > solo.riders[0].energy);
    assert!(easy.riders[0].watts <= 100.);
    assert!(easy.riders[0].d < chase.riders[0].d);
}

#[test]
fn following_moves_into_shelter_and_sprinting_passes() {
    let mut r = Race::new(72);
    for rider in &mut r.riders[2..] {
        rider.d += 100.;
    }
    for _ in 0..500 {
        r.tick(Input {
            effort: 90,
            order: Order::Follow(1),
        });
    }
    let me = r.riders[0];
    assert!((1.85..3.5).contains(&(r.riders[1].d - me.d)));
    assert!(me.draft > 0.25 && me.watts < 310.);
    for _ in 0..300 {
        r.tick(Input {
            order: Order::Sprint,
            ..Input::default()
        });
    }
    assert!(r.riders[0].d > r.riders[1].d);
}

#[test]
fn sprint_spends_reserve_and_easing_recovers() {
    let mut r = Race::new(72);
    for _ in 0..250 {
        r.tick(Input {
            order: Order::Sprint,
            ..Input::default()
        });
    }
    let spent = r.riders[0].energy;
    assert!(spent < 0.9);
    for _ in 0..100 {
        r.tick(Input::default());
    }
    assert!(r.riders[0].energy > spent);
}

#[test]
fn exhaustion_locks_sprint_until_recovery_and_rain_extends_braking() {
    let mut r = Race::new(72);
    for _ in 0..1200 {
        r.tick(Input {
            order: Order::Sprint,
            effort: 100,
        });
    }
    assert!(r.riders[0].exhausted);
    assert_eq!(r.riders[0].watts, 300.);
    for _ in 0..450 {
        r.tick(Input::default());
    }
    assert!(!r.riders[0].exhausted);
    let wet = rain(1, 1100.);
    assert_eq!(wet, 1.);
    assert_eq!(rain(0, 1100.), 0.);
    let mut a = Race::new(72);
    a.stage = 1;
    a.riders[0].d = 1100.;
    let dry = velocity(9., 0., grade(1, 1100.), 0., true);
    a.riders[1].d = 1102.;
    a.riders[1].speed = 7.;
    a.tick(Input {
        order: Order::Follow(1),
        ..Input::default()
    });
    assert_eq!(a.riders[0].watts, 0.);
    assert!(a.riders[0].speed > dry);
}
