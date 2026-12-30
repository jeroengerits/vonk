use vonk_math::Point2;
use vonk_spline::Segment2;

const CONTROLS: [Point2; 4] = [
    Point2::new(-4., 1.),
    Point2::new(0., 4.),
    Point2::new(6., 6.),
    Point2::new(10., 0.),
];

pub const BEZIER: Segment2 = Segment2::CubicBezier(CONTROLS);
pub const CATMULL_ROM: Segment2 = Segment2::CatmullRom(CONTROLS);
