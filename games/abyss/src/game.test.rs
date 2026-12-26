include!("game.rs");

#[test]
fn safe_first_trip_and_dock_priority() {
    let mut g = Dive::new(8);
    g.act(START);
    for _ in 0..150 {
        g.act(DOWN);
    }
    assert_eq!(g.cargo, 1);
    for _ in 0..220 {
        g.act(UP);
    }
    assert_eq!((g.phase, g.bank), (Phase::Dock, 1));
    g.act(BUY);
    assert_eq!((g.level[0], g.bank), (1, 0));
    g.act(BUY);
    assert_eq!((g.level[0], g.bank), (1, 0));
    g.act(START);
    g.y = 1;
    g.vy = -20;
    g.air = 1;
    g.act(UP);
    assert_eq!(g.phase, Phase::Dock);
}

#[test]
fn pressure_damage_has_grace_period_and_failure_loses_cargo() {
    let mut g = Dive::new(1);
    g.act(START);
    g.y = 4 * ZONE * UNIT;
    g.x = g.rooms[40].left * UNIT + 16 * UNIT;
    g.cargo = 2;
    g.act(0);
    let hp = g.hp;
    assert!(hp < g.hull());
    g.act(0);
    assert_eq!(g.hp, hp);
    g.air = 1;
    g.act(0);
    assert_eq!((g.phase, g.cargo, g.bank), (Phase::Lost, 0, 0));
}

#[test]
fn generated_routes_have_clearance_and_reachable_loot() {
    for seed in 0..128 {
        let g = Dive::new(seed);
        for r in &g.rooms {
            assert!(r.left <= CENTER - 96 && r.right >= CENTER + 96);
            assert!(r.loot >= r.left + 24 && r.loot <= r.right - 24);
        }
    }
}

#[test]
fn upgrades_apply_once_per_payment_and_stop_at_four() {
    let mut g = Dive::new(1);
    g.phase = Phase::Dock;
    g.bank = 100;
    g.deepest = BOTTOM;
    for i in 0..5 {
        assert_eq!(g.selected, i);
        for _ in 0..4 {
            assert_eq!(g.act(BUY), Cue::Upgrade);
        }
        let before = g.bank;
        assert_eq!(g.act(BUY), Cue::Denied);
        assert_eq!(g.bank, before);
        g.act(RIGHT);
    }
    assert_eq!(g.bank, 20);
    assert_eq!(
        (g.tank(), g.speed(), g.hull(), g.capacity(), g.sonar()),
        (13620, 48, 12, 11, 900)
    );
}

#[test]
fn complete_expedition_from_commands_only() {
    for seed in [42, 17, 8, 1] {
        let mut g = Dive::new(seed);
        let mut elapsed = 0;
        for _ in 0..4 {
            for _ in 0..3 {
                while g.bank < g.cost() || g.deepest < g.required_depth() {
                    assert!(g.dives < 80);
                    let target = if g.deepest < g.required_depth() {
                        g.required_depth().div_euclid(ROOM) * ROOM + ROOM + 100
                    } else {
                        180
                    };
                    g.act(START);
                    navigate(&mut g, target);
                    assert_eq!(
                        g.phase,
                        Phase::Dock,
                        "{seed} {target} air {} hp {} depth {}",
                        g.air,
                        g.hp,
                        g.depth()
                    );
                    elapsed += g.ticks;
                }
                assert_eq!(g.act(BUY), Cue::Upgrade);
                g.act(RIGHT);
            }
            g.act(RIGHT);
            g.act(RIGHT);
        }
        g.act(START);
        navigate(&mut g, BOTTOM);
        println!(
            "seed {seed}: {} seconds, HP {}, O2 {}, depth {}",
            (elapsed + g.ticks) / 60,
            g.hp,
            g.air,
            g.depth()
        );
        assert_eq!(g.phase, Phase::Won);
    }
}

fn navigate(g: &mut Dive, target: i32) {
    while g.phase == Phase::Diving {
        let ascending = g.peak >= target || g.relic;
        let i = (g.depth() / ROOM).unsigned_abs() as usize;
        let distance = if ascending {
            g.depth() % ROOM - 244
        } else {
            244 - g.depth() % ROOM
        };
        let mut action = if ascending { UP } else { DOWN };
        if (30..=105).contains(&distance)
            && let Some((_, kind, t)) = g.threat(i)
        {
            let arrival =
                (t + (distance * UNIT + (g.speed() - g.vy.abs()).pow(2) / 4) / g.speed()) % 240;
            if (kind == 0 && (34..86).contains(&(arrival % 120)))
                || (kind == 1 && (135..225).contains(&arrival))
            {
                if g.vy.abs() > 2 {
                    action = if ascending { DOWN } else { UP };
                } else {
                    action = 0;
                }
            }
        }
        g.act(action);
    }
}

#[test]
fn walls_stop_thrust_and_full_hold_preserves_pickup() {
    let mut g = Dive::new(1);
    g.act(START);
    for _ in 0..200 {
        g.act(LEFT);
    }
    assert_eq!(g.vx, -g.speed());
    assert_eq!(g.x, (g.rooms[0].left + 16) * UNIT);
    g.x = CENTER * UNIT;
    g.y = 160 * UNIT;
    g.vx = 0;
    g.cargo = g.capacity();
    g.act(0);
    assert!(!g.rooms[0].taken);
    g.cargo = 0;
    assert_eq!(g.act(0), Cue::Collect);
    assert_eq!(g.act(0), Cue::Quiet);
    assert_eq!(g.cargo, 1);
    g.peak = ZONE;
    assert_eq!(g.payout(), 2);
}

#[test]
fn threats_are_distinct_and_damage_only_once() {
    for (i, kind) in [(3, 0), (11, 1), (20, 2)] {
        let mut g = Dive::new(17);
        g.act(START);
        g.ticks = 120 - g.rooms[i].offset + 240;
        let (x, k, _) = g.threat(i).unwrap();
        assert_eq!(k, kind);
        g.x = x * UNIT;
        g.y = (i as i32 * ROOM + 244) * UNIT;
        g.hp = 1;
        assert_eq!(g.act(0), Cue::Loss);
        assert_eq!(g.act(0), Cue::Quiet);
        assert_eq!(g.act(START), Cue::Launch);
        assert_eq!(g.hp, g.hull());
    }
}

#[test]
fn session_replays_idle_steps_and_input() {
    let mut run = vonk_core::session::Session::<Rules>::new(42).unwrap();
    run.tick(&[START]).unwrap();
    for _ in 0..80 {
        run.tick(&[DOWN]).unwrap();
    }
    run.tick(&[]).unwrap();
    let mut playback = run.replay().unwrap();
    while playback.step() {}
    assert_eq!(playback.game(), run.game());
    assert_eq!(playback.game().ticks, 81);
}
