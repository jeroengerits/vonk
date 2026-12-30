use vonk_math::{Point3 as P, Radians, Rotation3, Vector3 as V};
use vonk_physics::{Body3, Character3, CharacterConfig, CharacterInput, Collider3};

fn block(x: f32, y: f32, hx: f32, hy: f32) -> Body3 {
    Body3::new(P::new(x, y, 0.), Collider3::Box(V::new(hx, hy, 8.)), 0.)
}
fn floor() -> Body3 {
    block(0., -0.5, 30., 0.5)
}
fn run(c: &mut Character3, world: &[Body3], velocity: V, jump: bool) {
    c.step(
        world,
        CharacterConfig::default(),
        CharacterInput { velocity, jump },
        1. / 60.,
    )
    .unwrap();
}

#[test]
fn thin_wall_stops_fast_motion_and_keeps_tangent() {
    let mut c = Character3::default();
    run(
        &mut c,
        &[floor(), block(2., 2., 0.01, 2.)],
        V::new(600., 0., 60.),
        false,
    );
    assert!((c.feet.x - 1.69).abs() < 0.002);
    assert!((c.feet.z - 1.).abs() < 0.002);
    assert!(c.grounded);
}

#[test]
fn low_step_requires_clearance_and_high_step_blocks() {
    for (height, roof, passes) in [
        (0.25, false, true),
        (0.5, false, false),
        (0.25, true, false),
    ] {
        let mut world = vec![floor(), block(2., height / 2., 1., height / 2.)];
        if roof {
            world.push(block(1., 2.05, 2., 0.1));
        }
        let mut c = Character3::default();
        for _ in 0..45 {
            run(&mut c, &world, V::X * 2., false);
        }
        assert!(c.grounded);
        assert_eq!(c.feet.x > 1., passes);
        assert!((c.feet.y - if passes { height } else { 0. }).abs() < 0.002);
    }
}

#[test]
fn ramps_respect_slope_limit_and_descend_without_losing_support() {
    for degrees in [25., 60.] {
        let mut ramp = block(0., 0., 4., 0.2);
        ramp.orientation = Rotation3::from_rotation_z(Radians::from_degrees(degrees));
        ramp.position = P::new(1., 0., 0.) + ramp.orientation * V::new(4., -0.2, 0.);
        let world = [floor(), ramp];
        let mut c = Character3::default();
        for _ in 0..60 {
            run(&mut c, &world, V::X * 2., false);
        }
        if degrees > 45. {
            assert!(c.feet.x < 0.71 && c.feet.y < 0.01);
            continue;
        }
        assert!((c.feet.x - 2.).abs() < 0.005);
        assert!((c.feet.y - 1.3 * degrees.to_radians().tan()).abs() < 0.005);
        for _ in 0..60 {
            run(&mut c, &world, -V::X * 2., false);
            assert!(c.grounded);
        }
        assert!(c.feet.y.abs() < 0.002);
    }
}

#[test]
fn jump_clips_ceiling_and_replay_matches_every_tick() {
    let world = [floor(), block(0., 2.7, 4., 0.2)];
    let tape: Vec<_> = (0..180).map(|i| (V::Z, i == 0 || i == 14)).collect();
    let play = || {
        let mut c = Character3::default();
        tape.iter()
            .map(|&(v, j)| {
                run(&mut c, &world, v, j);
                c
            })
            .collect::<Vec<_>>()
    };
    let frames = play();
    assert_eq!(frames, play());
    assert!(!frames[0].grounded);
    let peak = frames.iter().map(|c| c.feet.y).fold(0., f32::max);
    assert!((peak - 0.7).abs() < 0.002);
    assert!(frames[14].vertical_speed <= 0.);
    assert!(frames[179].grounded && frames[179].feet.y.abs() < 0.002);
}

#[test]
fn leaving_a_ledge_clears_support_and_ignores_air_jumps() {
    let world = [block(0., -0.5, 1., 0.5), block(0., -2.5, 10., 0.5)];
    let mut c = Character3::default();
    run(&mut c, &world, V::ZERO, false);
    assert!(c.grounded);
    run(&mut c, &world, V::X * 90., false);
    assert!(!c.grounded && c.vertical_speed < 0.);
    let mut no_jump = c;
    run(&mut c, &world, V::ZERO, true);
    run(&mut no_jump, &world, V::ZERO, false);
    assert_eq!(c, no_jump);
    for _ in 0..60 {
        run(&mut c, &world, V::ZERO, false);
    }
    assert!(c.grounded && (c.feet.y + 2.).abs() < 0.001);
}

#[test]
fn yawed_wall_redirects_motion_into_z_and_replay_resumes_from_checkpoint() {
    let mut wall = block(2., 1., 0.1, 1.);
    wall.orientation = Rotation3::from_rotation_y(Radians::from_degrees(45.));
    let world = [floor(), wall];
    let mut c = Character3::default();
    for _ in 0..30 {
        run(&mut c, &world, V::X * 4., false);
    }
    let checkpoint = c;
    assert!(checkpoint.feet.z > 0.3);
    for _ in 0..30 {
        run(&mut c, &world, V::X * 4., false);
    }
    let mut restored = checkpoint;
    for _ in 0..30 {
        run(&mut restored, &world, V::X * 4., false);
    }
    assert_eq!(c, restored);
    assert!((c.feet.z - checkpoint.feet.z - 1.).abs() < 0.002);
    assert!(c.grounded);
}

#[test]
fn invalid_input_and_embedded_start_do_not_publish_motion() {
    let mut c = Character3::default();
    let original = c;
    for (world, dt) in [(floor(), f32::NAN), (block(0., 1., 1., 1.), 0.01)] {
        assert!(
            c.step(
                &[world],
                CharacterConfig::default(),
                CharacterInput::default(),
                dt
            )
            .is_err()
        );
        assert_eq!(c, original);
    }
}
