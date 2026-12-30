use vonk_math::Point2;

pub fn open_arch() -> Vec<Point2> {
    let mut points = Vec::with_capacity(64);
    points.push(Point2::new(-33., 0.));
    for x in -32..=-3 {
        points.push(Point2::new(x as f32, -4.));
    }
    points.push(Point2::new(-3., 12.));
    points.push(Point2::new(3., 12.));
    for x in 3..=32 {
        points.push(Point2::new(x as f32, -4.));
    }
    points.push(Point2::new(33., 0.));
    points
}
