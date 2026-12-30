use vonk_geometry::{Aabb2, Aabb3, Plane};
use vonk_math::{Point2, Point3, Vector3};
use vonk_spatial::BspNode;

pub fn strip(x: f32) -> Aabb3 {
    Aabb3::try_new(Point3::new(x, 0., 0.), Point3::new(x + 1., 1., 1.)).unwrap()
}

pub fn row() -> Vec<(u64, Aabb3)> {
    (0..32).map(|id| (id, strip(id as f32 * 0.75))).collect()
}

pub fn partition() -> ([(u64, Aabb3); 3], [BspNode; 3]) {
    (
        [(7, strip(0.)), (8, strip(-0.5)), (9, strip(-2.))],
        [
            BspNode::Branch {
                plane: Plane::try_new(Point3::ORIGIN, Vector3::X).unwrap(),
                front: 1,
                back: 2,
            },
            BspNode::Leaf(10),
            BspNode::Leaf(20),
        ],
    )
}

pub fn square(x: f32) -> Aabb2 {
    Aabb2::try_new(Point2::new(x, 0.), Point2::new(x + 1., 1.)).unwrap()
}
