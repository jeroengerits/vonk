use vonk_math::{Radians, Transform2, Transform3, UnitQuaternion, Vector2, Vector3};

pub fn planar() -> Transform2 {
    Transform2::new(Vector2::X, Radians::ZERO, Vector2::new(2., 3.))
}

pub fn spatial() -> Transform3 {
    Transform3::new(
        Vector3::X,
        UnitQuaternion::IDENTITY,
        Vector3::new(2., 3., 4.),
    )
}
