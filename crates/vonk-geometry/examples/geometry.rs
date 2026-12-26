//! Query a sphere through generic geometry traits, then project a transformed point.
//!
//! The nearest-point query borrows any shape with 3D projection and distance
//! operations. The second example stretches a surface along local X and places
//! it in camera space. The inverse transpose keeps the transformed normal
//! perpendicular to the transformed tangent.
//!
//! Translation affects the point sent to the camera and leaves the normal
//! and tangent unchanged.

use vonk_geometry::{Sphere, prelude::*};
use vonk_math::{Isometry3, Normal3, PI, Projection3, Rotation3, Scale3, prelude::*};

/// Returns the closest point and distance through the shape's shared query traits.
fn nearest<S: ClosestPoint<Point = Point3> + Distance<Point3>>(
    shape: &S,
    p: Point3,
) -> (Point3, Scalar) {
    (shape.closest_point(p), shape.distance_to(&p))
}

/// Queries a solid and projects a transformed position into camera space.
fn main() -> Result<(), &'static str> {
    let pose = Isometry3::new(
        Vector3::new(0., 0., -4.),
        Rotation3::from_rotation_z(Radians::new(PI / 2.)),
    );
    let stretch = Scale3::new(Vector3::new(2., 1., 1.));
    let map = stretch.to_affine().then(pose.to_affine());
    let p = map.transform_point(Point3::new(1., 0., 0.));
    assert!(p.approx_eq(Point3::new(0., 2., -4.)));
    let ball = Sphere::try_new(Point3::new(0., 0., -4.), 1.).ok_or("invalid sphere")?;
    let (contact, gap) = nearest(&ball, p);
    assert!(contact.approx_eq(Point3::new(0., 1., -4.)));
    assert!(gap.approx_eq(1.));

    let normal = Normal3::try_new(Vector3::X + Vector3::Y).ok_or("zero normal")?;
    let n = map.transform_normal(normal).ok_or("singular map")?;
    let tangent = map.transform_vector(Vector3::X - Vector3::Y);
    assert!(n.to_vector().dot(tangent).abs() < 1e-6);

    let lens =
        Projection3::perspective(Radians::new(PI / 2.), 1., 1., 10.).ok_or("invalid bounds")?;
    let projected = lens.project(p).ok_or("undefined homogeneous point")?;
    // A 90° vertical field of view puts the top edge at y = 4 at this depth.
    assert!(projected.y.approx_eq(0.5));
    assert!(
        lens.unproject(projected)
            .ok_or("unprojection failed")?
            .approx_eq(p)
    );
    println!("{p:?} projects to {projected:?}");
    Ok(())
}
