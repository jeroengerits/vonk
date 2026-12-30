#[path = "../examples/navigation/simulation.rs"]
mod simulation;
use simulation::{GOALS, Patrol};

#[test]
fn scheduled_agents_split_around_wall_then_reacquire_beacons() {
    let mut patrol = Patrol::new();
    let mut passed = [false; 2];
    for tick in 1..=240 {
        patrol.tick();
        if tick == 1 {
            assert_eq!(patrol.seen, [false; 2]);
        }
        let positions = patrol.positions();
        assert!((positions[0] - positions[1]).length() >= 0.24);
        for (i, p) in positions.into_iter().enumerate() {
            if (2.4..=3.6).contains(&p.x) {
                assert!(if i == 0 { p.z < 0.88 } else { p.z > 3.12 });
                passed[i] = true;
            }
        }
    }
    assert_eq!(passed, [true; 2]);
    assert_eq!(patrol.positions(), GOALS);
    assert_eq!(patrol.seen, [true; 2]);
}
