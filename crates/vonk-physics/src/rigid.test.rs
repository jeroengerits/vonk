use vonk_math::{Point3 as P, Radians, Rotation3, Vector3 as V};
use vonk_physics::{Body3, Collider3, Joint3, JointKind, step3, step3_with_joints};
const DT: f32 = 1. / 120.;
const G: V = V::new(0., -10., 0.);
const TOLERANCE: f32 = 0.0001;
fn cube(y: f32) -> Body3 {
    Body3::new(P::new(0., y, 0.), Collider3::Box(V::ONE * 0.5), 1.)
}
fn floor() -> Body3 {
    Body3::new(
        P::new(0., -0.5, 0.),
        Collider3::Box(V::new(8., 0.5, 8.)),
        0.,
    )
}
fn ball(y: f32) -> Body3 {
    Body3::new(P::new(0., y, 0.), Collider3::Sphere(0.5), 1.)
}

fn joint(kind: JointKind) -> Joint3 {
    Joint3 {
        bodies: [0, 1],
        anchors: [V::ZERO; 2],
        kind,
    }
}

#[test]
fn linked_pair_shares_floor_impulse_and_skips_internal_overlap() {
    let mut group = [ball(0.5), ball(1.25), floor()];
    group[0].velocity = -V::Y;
    group[1].velocity = -V::Y;
    let link = joint(JointKind::Distance { length: 0.75 });
    for _ in 0..240 {
        assert_eq!(step3_with_joints(&mut group, G, DT, &[link]).unwrap(), 1);
        assert!(group[0].velocity.length() < TOLERANCE);
        assert!(group[1].velocity.length() < TOLERANCE);
        assert!((group[1].position.y - group[0].position.y - 0.75).abs() < TOLERANCE);
    }
    assert!((group[0].position.y - 0.5).abs() < 0.002);
}

#[test]
fn fixed_preserves_relative_pose_and_reversed_body_order() {
    let turn = Rotation3::from_rotation_x(Radians::from_degrees(40.));
    let mut pair = [cube(2.), cube(0.)];
    pair[1].mass = 0.;
    pair[0].orientation = turn;
    let weld = Joint3 {
        bodies: [1, 0],
        anchors: [V::Y * 2., V::ZERO],
        kind: JointKind::Fixed { relative: turn },
    };
    for _ in 0..600 {
        pair[0].torque = V::Z * 5.;
        step3_with_joints(&mut pair, G, DT, &[weld]).unwrap();
    }
    assert!((pair[0].position - P::new(0., 2., 0.)).length() < TOLERANCE);
    assert!((pair[0].orientation * V::Y - turn * V::Y).length() < TOLERANCE);
    assert!(pair[0].angular_velocity.length() < TOLERANCE);
}

#[test]
fn rod_preserves_tangential_motion_and_linear_momentum() {
    let mut pair = [ball(0.), ball(2.)];
    pair[1].velocity = V::X * 2. + V::Y;
    let rod = joint(JointKind::Distance { length: 2. });
    for _ in 0..480 {
        step3_with_joints(&mut pair, V::ZERO, DT, &[rod]).unwrap();
        assert!(((pair[1].position - pair[0].position).length() - 2.).abs() < TOLERANCE);
    }
    assert!((pair[0].velocity + pair[1].velocity - V::X * 2. - V::Y).length() < 0.001);
    assert!((pair[1].velocity - pair[0].velocity).length() > 1.8);
}

#[test]
fn hinge_swings_to_both_limits_without_anchor_drift() {
    let mut pair = [ball(2.), cube(0.)];
    pair[0].mass = 0.;
    let mut pivot = joint(JointKind::Hinge {
        axis: V::Z,
        relative: Rotation3::IDENTITY,
        limits: Some([-0.5, 0.7]),
    });
    pivot.anchors[1] = V::Y * 2.;
    for (direction, stop) in [(1., 0.7), (-1., -0.5)] {
        for _ in 0..480 {
            pair[1].torque = V::Z * (direction * 24.) + V::X;
            step3_with_joints(&mut pair, G, DT, &[pivot]).unwrap();
            let arm = pair[1].orientation * pivot.anchors[1];
            assert!((pair[1].position + arm - pair[0].position).length() < 0.002);
            assert!((pair[1].orientation * V::Z - V::Z).length() < 0.002);
            assert!((-0.502..=0.702).contains(&(-arm.x).atan2(arm.y)));
        }
        let arm = pair[1].orientation * V::Y;
        assert!(((-arm.x).atan2(arm.y) - stop).abs() < 0.002);
    }
}

#[test]
fn spring_oscillates_then_reaches_loaded_equilibrium() {
    let mut pair = [ball(4.), ball(0.)];
    pair[0].mass = 0.;
    let spring = joint(JointKind::Spring {
        length: 2.,
        stiffness: 40.,
        damping: 5.,
    });
    let mut peak = 0.0_f32;
    for _ in 0..1200 {
        step3_with_joints(&mut pair, G, DT, &[spring]).unwrap();
        peak = peak.max(pair[1].position.y);
    }
    assert!(peak > 1.85);
    assert!((pair[1].position.y - 1.75).abs() < 0.02);
    assert!(pair[1].velocity.length() < 0.1);
}

#[test]
fn invalid_joint_preserves_pending_loads_and_unconstrained_steps_match() {
    let mut pair = [ball(2.), ball(0.)];
    pair[0].force = V::X;
    let original = pair;
    let rod = joint(JointKind::Distance { length: 2. });
    for bad in [
        Joint3 {
            bodies: [1, 1],
            ..rod
        },
        Joint3 {
            bodies: [0, 2],
            ..rod
        },
        joint(JointKind::Spring {
            length: 2.,
            stiffness: 1.,
            damping: -1.,
        }),
        joint(JointKind::Hinge {
            axis: V::ZERO,
            relative: Rotation3::IDENTITY,
            limits: None,
        }),
        joint(JointKind::Hinge {
            axis: V::Y,
            relative: Rotation3::IDENTITY,
            limits: Some([1., -1.]),
        }),
        joint(JointKind::Distance { length: f32::NAN }),
    ] {
        assert!(step3_with_joints(&mut pair, G, DT, &[rod, bad]).is_err());
        assert_eq!(pair, original);
    }
    let mut control = pair;
    step3(&mut control, G, DT).unwrap();
    step3_with_joints(&mut pair, G, DT, &[]).unwrap();
    assert_eq!(pair, control);
}

#[test]
fn gravity_force_torque_and_world_inertia() {
    let mut b = Body3::new(P::ORIGIN, Collider3::Box(V::new(1., 2., 1.)), 2.);
    b.orientation = Rotation3::from_rotation_z(Radians::from_degrees(90.));
    b.impulse_at(V::Z * 4., P::new(0., 1., 0.)).unwrap();
    assert!((b.angular_velocity.x - 3.).abs() < TOLERANCE);
    b.force = V::X * 8.;
    b.torque = V::X * 8.;
    let initial = b.orientation;
    step3(std::slice::from_mut(&mut b), G, 0.5).unwrap();
    assert_eq!(b.position, P::new(1., -2.5, 1.));
    assert_ne!(b.orientation, initial);
    assert!((b.angular_velocity.x - 6.).abs() < TOLERANCE);
    assert_eq!((b.force, b.torque), (V::ZERO, V::ZERO));
}

#[test]
fn elastic_spheres_exchange_velocity_and_separating_bodies_do_not_rebounce() {
    let mut pair = [ball(0.), ball(1.)];
    for b in &mut pair {
        b.restitution = 1.;
    }
    pair[0].velocity = V::Y * 2.;
    assert_eq!(step3(&mut pair, V::ZERO, DT).unwrap(), 1);
    assert_eq!(pair[0].velocity, V::ZERO);
    assert_eq!(pair[1].velocity, V::Y * 2.);
    pair[1].position.y = 0.9;
    step3(&mut pair, V::ZERO, DT).unwrap();
    assert_eq!(pair[1].velocity, V::Y * 2.);
    assert!(pair[1].position.y - pair[0].position.y > 0.97);
}

#[test]
fn three_box_stack_settles_without_drift() {
    let mut bodies = [floor(), cube(0.5), cube(1.5), cube(2.5)];
    for _ in 0..600 {
        step3(&mut bodies, G, DT).unwrap();
    }
    assert_eq!(bodies[0], floor());
    for (b, y) in bodies[1..].iter().zip([0.5, 1.5, 2.5]) {
        assert!((b.position - P::new(0., y, 0.)).length() < 0.025, "{b:?}");
        assert!(b.velocity.length() < 0.02, "{b:?}");
    }
}

#[test]
fn friction_spins_sphere_and_restitution_reverses_normal_speed() {
    for friction in [0., 0.7] {
        let mut pair = [floor(), ball(0.5)];
        for b in &mut pair {
            b.friction = friction;
            b.restitution = 0.75;
        }
        pair[1].velocity = V::new(3., -4., 0.);
        step3(&mut pair, V::ZERO, DT).unwrap();
        assert!((pair[1].velocity.y - 3.).abs() < TOLERANCE);
        assert_eq!(pair[1].velocity.x < 3., friction > 0.);
        assert_eq!(pair[1].angular_velocity.z < 0., friction > 0.);
    }
}

#[test]
fn rotated_wall_deflects_along_local_normal_in_either_order() {
    let mut wall = floor();
    wall.position = P::ORIGIN;
    wall.orientation = Rotation3::from_rotation_z(Radians::from_degrees(45.));
    let n = wall.orientation * V::Y;
    let mut sphere = ball(0.);
    sphere.position = P::ORIGIN + n;
    sphere.velocity = -n * 2.;
    sphere.restitution = 1.;
    for mut pair in [[wall, sphere], [sphere, wall]] {
        assert_eq!(step3(&mut pair, V::ZERO, DT).unwrap(), 1);
        let moving = pair.iter().find(|b| b.mass > 0.).unwrap();
        assert!((moving.velocity - n * 2.).length() < TOLERANCE);
        assert!(moving.angular_velocity.length() < TOLERANCE);
    }
}

#[test]
fn off_center_collision_transfers_spin_and_preserves_linear_momentum() {
    let mut ball = ball(0.35);
    ball.position.x = -1.;
    ball.velocity = V::X * 3.;
    let mut pair = [ball, cube(0.)];
    for b in &mut pair {
        b.friction = 0.;
    }
    step3(&mut pair, V::ZERO, DT).unwrap();
    assert!(pair[1].angular_velocity.z < -1.);
    assert!((pair[0].velocity + pair[1].velocity - ball.velocity).length() < TOLERANCE);
}

#[test]
fn rejects_overflow_before_publishing_earlier_motion() {
    let mut bodies = [cube(1.), ball(5.)];
    bodies[0].force = V::X;
    bodies[1].velocity = V::X * f32::MAX;
    let before = bodies;
    assert!(step3(&mut bodies, G, 2.).is_err());
    assert_eq!(bodies, before);
    assert!(
        bodies[0]
            .impulse_at(V::Y, P::new(f32::NAN, 0., 0.))
            .is_err()
    );
    assert_eq!(bodies, before);
}

#[test]
fn failed_step_preserves_pending_forces() {
    let mut bodies = [cube(2.), ball(4.)];
    bodies[0].force = V::X;
    bodies[1].friction = -1.;
    let before = bodies;
    assert!(step3(&mut bodies, G, DT).is_err());
    assert_eq!(bodies, before);
}
