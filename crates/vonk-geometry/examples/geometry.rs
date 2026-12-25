//! Find the closest point on a circle through generic geometry traits.

use vonk_geometry::{Circle, prelude::*};
use vonk_math::{Point2, Scalar};

/// Returns the closest point and distance through the shape's shared query traits.
fn nearest<S: ClosestPoint<Point = Point2> + Distance<Point2>>(
    shape: &S,
    p: Point2,
) -> (Point2, Scalar) {
    (shape.closest_point(p), shape.distance_to(&p))
}

fn main() -> Result<(), &'static str> {
    let p = Point2::new(0., 2.);
    let ball = Circle::try_new(Point2::ORIGIN, 1.).ok_or("invalid circle")?;
    let (contact, gap) = nearest(&ball, p);
    assert_eq!(contact, Point2::new(0., 1.));
    assert_eq!(gap, 1.);
    println!("{contact:?} is {gap} unit away");
    Ok(())
}
