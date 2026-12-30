use vonk_math::{Point2, Vector2};
use vonk_physics::{Body, Collider};

pub fn moving_body() -> Body {
    let mut body = Body::new(Point2::new(-3., 5.), Collider::Circle(1.5), 2.);
    body.velocity = Vector2::new(1., -2.);
    body.force = Vector2::new(8., 0.);
    body
}

pub fn approaching_pair() -> [Body; 2] {
    let mut light = Body::new(Point2::ORIGIN, Collider::Circle(1.), 2.);
    light.force = Vector2::new(8., 0.);
    light.restitution = 1.;
    let mut heavy = Body::new(Point2::new(2.5, 0.), Collider::Circle(1.), 6.);
    heavy.restitution = 0.5;
    [light, heavy]
}
