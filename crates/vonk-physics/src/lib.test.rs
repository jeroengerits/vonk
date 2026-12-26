use vonk_math::{Point2, Vector2};
use vonk_physics::{Body, Collider, step};

fn ball(x: f32) -> Body {
    Body::new(Point2::new(x, 0.), Collider::Circle(1.), 1.)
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
