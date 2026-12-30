#[path = "game.rs"]
mod game;
use game::*;

#[test]
fn idle_runs_fail_and_retry_resets_motion() {
    let mut g = Game::default();
    for race in [Race::Bike, Race::Tub, Race::Glider] {
        g.race = race;
        g.start();
        for _ in 0..500 {
            g.tick(0);
        }
        assert!(matches!(g.phase, Phase::Lost(_)));
        assert!(g.time < FINISH);
        g.start();
        assert_eq!((g.time, g.y, g.speed), (0, 290., 0.));
        assert_eq!(g.race, race);
    }
}

fn pilot(g: &mut Game, until: i32) {
    while g.phase == Phase::Running && g.time < until {
        let target = match g.race {
            Race::Bike => beam(g.time + 6),
            Race::Tub => GATES
                .iter()
                .find(|(t, _)| *t > g.time)
                .map_or(290., |p| p.1),
            Race::Glider => 290.,
        };
        let error = target - g.y - g.speed * 6.;
        g.tick(if error < -2. {
            -1
        } else if error > 2. {
            1
        } else {
            0
        });
    }
    assert_eq!(g.phase, Phase::Running, "{g:?}");
}

#[test]
fn three_bells_score_once_and_new_cup_keeps_best() {
    let mut g = Game::default();
    for (i, race) in [Race::Bike, Race::Tub, Race::Glider]
        .into_iter()
        .enumerate()
    {
        g.start();
        assert_eq!(g.race, race);
        pilot(&mut g, FINISH);
        assert!(g.in_reach());
        g.ring();
        g.ring();
        assert_eq!(g.score, 1000 * (i as i32 + 1));
    }
    assert_eq!(g.phase, Phase::Champion);
    g.start();
    assert_eq!((g.best, g.score, g.race), (3000, 0, Race::Bike));
}

#[test]
fn retry_preserves_previous_bell_and_requires_vertical_alignment() {
    let mut g = Game::default();
    g.start();
    pilot(&mut g, FINISH - REACH);
    g.ring();
    assert_eq!(g.score, 550);
    g.start();
    for _ in 0..100 {
        g.tick(0);
    }
    assert_eq!(g.phase, Phase::Lost("MISSED GATE"));
    g.start();
    assert_eq!((g.race, g.score), (Race::Tub, 550));
    pilot(&mut g, FINISH);
    g.y = 337.;
    g.ring();
    assert_eq!(g.phase, Phase::Running);
    g.y = 336.;
    g.ring();
    assert_eq!((g.phase, g.score), (Phase::Cleared, 1550));
}

#[test]
fn early_press_cannot_bank_a_bell() {
    let mut g = Game::default();
    g.start();
    pilot(&mut g, FINISH - 19);
    g.ring();
    assert_eq!(g.phase, Phase::Running);
    pilot(&mut g, FINISH + 18);
    g.tick(0);
    assert_eq!(g.phase, Phase::Lost("MISSED BELL"));
}
