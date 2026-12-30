use vonk_math::{Point2, Vector2};
use vonk_physics::{Body, Collider, step};

#[path = "../tests/support/motion.rs"]
mod motion;

#[test]
fn new_body_starts_at_rest_and_impulse_only_changes_velocity() {
    let body = Body::new(Point2::new(-3., 5.), Collider::Circle(1.5), 2.);
    assert_eq!(
        body,
        Body {
            position: Point2::new(-3., 5.),
            collider: Collider::Circle(1.5),
            mass: 2.,
            velocity: Vector2::ZERO,
            force: Vector2::ZERO,
            restitution: 0.,
        }
    );
    let mut moving = motion::moving_body();
    moving.impulse(Vector2::new(6., -4.));
    assert_eq!(
        moving,
        Body {
            velocity: Vector2::new(4., -4.),
            force: Vector2::new(8., 0.),
            ..body
        }
    );
}

#[test]
fn unequal_masses_split_overlap_and_bounce_once_after_a_rejected_step() {
    let mut pair = motion::approaching_pair();
    let gravity = Vector2::new(0., 2.);
    pair[1].restitution = 1.5;
    let rejected = pair;
    assert!(matches!(
        step(&mut pair, gravity, 0.5),
        Err(vonk_collision::CollisionError::InvalidInput)
    ));
    assert_eq!(pair, rejected);
    pair[1].restitution = 0.5;
    let [light, heavy] = pair;
    assert_eq!(step(&mut pair, gravity, 0.5).unwrap(), 1);
    let after = [
        Body {
            position: Point2::new(0.625, 0.5),
            velocity: Vector2::new(-0.25, 1.),
            force: Vector2::ZERO,
            ..light
        },
        Body {
            position: Point2::new(2.625, 0.5),
            velocity: Vector2::new(0.75, 1.),
            ..heavy
        },
    ];
    assert_eq!(pair, after);
    assert_eq!(step(&mut pair, gravity, 0.5).unwrap(), 0);
    assert_eq!(
        pair,
        [
            Body {
                position: Point2::new(0.5, 1.5),
                velocity: Vector2::new(-0.25, 2.),
                ..after[0]
            },
            Body {
                position: Point2::new(3., 1.5),
                velocity: Vector2::new(0.75, 2.),
                ..after[1]
            },
        ]
    );
}

fn ball(x: f32) -> Body {
    Body::new(Point2::new(x, 0.), Collider::Circle(1.), 1.)
}

#[test]
fn later_pairs_see_corrections_without_revisiting_earlier_pairs() {
    let mut forward = [ball(0.), ball(1.), ball(3.)];
    let mut reverse = [ball(3.), ball(1.), ball(0.)];
    assert_eq!(step(&mut forward, Vector2::ZERO, 0.5).unwrap(), 2);
    assert_eq!(forward, [ball(-0.5), ball(1.25), ball(3.25)]);
    assert_eq!(step(&mut reverse, Vector2::ZERO, 0.5).unwrap(), 2);
    assert_eq!(reverse, [ball(3.), ball(1.5), ball(-0.5)]);
}

#[test]
fn separating_overlap_splits_correction_by_inverse_mass_without_bouncing() {
    let mut pair = [ball(0.), ball(0.5)];
    pair[0].mass = 3.;
    pair[1].velocity = Vector2::X;
    assert_eq!(step(&mut pair, Vector2::ZERO, 0.5).unwrap(), 1);
    assert_eq!(pair[0].position, Point2::new(-0.25, 0.));
    assert_eq!(pair[1].position, Point2::new(1.75, 0.));
    assert_eq!(pair[1].velocity, Vector2::X);
}

#[test]
fn fixed_pairs_and_separated_bodies_produce_no_contacts() {
    let mut bodies = [ball(1.), ball(2.), ball(5.)];
    for b in &mut bodies[..2] {
        b.mass = 0.;
        b.impulse(Vector2::X);
    }
    let initial = bodies;
    assert_eq!(step(&mut bodies, Vector2::ZERO, 1.).unwrap(), 0);
    assert_eq!(bodies, initial);
}

#[test]
fn invalid_inputs_preserve_pending_forces() {
    let mut a = ball(0.);
    a.force = Vector2::Y;
    let mut pair = [a, ball(2.)];
    for dt in [0., -1., f32::NAN] {
        assert!(step(&mut pair, Vector2::ZERO, dt).is_err());
    }
    pair[1].collider = Collider::Circle(0.);
    assert!(step(&mut pair, Vector2::ZERO, 1.).is_err());
    assert_eq!(pair[0], a);
}

#[test]
fn gravity_force_and_impulse_use_mass_and_consume_force_once() {
    let mut b = ball(0.);
    b.mass = 2.;
    b.force = Vector2::new(4., 0.);
    b.impulse(Vector2::new(2., 0.));
    let mut bodies = [b];
    for _ in 0..2 {
        step(&mut bodies, Vector2::new(0., 2.), 0.5).unwrap();
    }
    assert_eq!(bodies[0].position, Point2::new(2., 1.5));
}

#[test]
fn touching_elastic_balls_exchange_velocity() {
    let mut pair = [ball(0.), ball(3.)];
    pair[0].velocity = Vector2::new(1., 0.);
    for b in &mut pair {
        b.restitution = 1.;
    }
    assert_eq!(step(&mut pair, Vector2::ZERO, 1.).unwrap(), 1);
    assert_eq!(pair[0].velocity, Vector2::ZERO);
    assert_eq!(pair[1].velocity, Vector2::new(1., 0.));
}

#[test]
fn resolves_against_fixed_floor_and_rejects_invalid_steps_atomically() {
    let shape = Collider::Box(Vector2::new(2., 1.));
    let mut pair = [
        Body::new(Point2::ORIGIN, shape, 1.),
        Body::new(Point2::new(0., 3.), shape, 0.),
    ];
    step(&mut pair, Vector2::new(0., 2.), 1.).unwrap();
    assert_eq!(pair[0].position, Point2::new(0., 1.));
    assert_eq!(pair[0].velocity, Vector2::ZERO);
    assert_eq!(pair[1].position, Point2::new(0., 3.));
    pair[1].mass = -1.;
    let old = pair;
    assert!(step(&mut pair, Vector2::new(0., 2.), 1.).is_err());
    assert_eq!(pair, old);
}
