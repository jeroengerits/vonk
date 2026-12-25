//! Near-cocircular sites and triangles with a distant apex expose sign errors
//! that change topology even when the rounded coordinates look unchanged.

use vonk_geometry::{GeometryError, Triangle2};
use vonk_math::Point2;

/// Distinguishes opposite incircle signs when a rounded determinant alone cannot select the diagonal.
#[test]
fn an_incircle_perturbation_smaller_than_one_wide_ulp_changes_the_diagonal() {
    use vonk_geometry::{ConvexPolygon, delaunay2};
    let m = 2_f32.powi(60);
    for (x, diagonal) in [(0., [0, 2]), (1., [1, 3]), (-1., [0, 2])] {
        let sites = [
            Point2::ORIGIN,
            Point2::new(m, 0.),
            Point2::new(m, m),
            Point2::new(x, m),
        ];
        let faces = delaunay2(&sites).unwrap();
        assert_eq!(faces.len(), 2);
        assert!(
            faces
                .iter()
                .all(|face| diagonal.iter().all(|i| face.contains(i))),
            "{x}: {faces:?}"
        );
    }
    let input = [Point2::new(-m, -m), Point2::ORIGIN, Point2::new(-1., 0.)];
    let hull = ConvexPolygon::try_from_points(&input).unwrap();
    assert_eq!(hull.area(), m * 0.5);
    assert!(input.iter().all(|&p| hull.contains(p)));
}

/// Uses a remote apex to expose cancellation in a tetrahedral orientation test.
#[test]
fn distant_apex_does_not_flatten_a_unit_base() {
    use vonk_geometry::ConvexPolyhedron;
    use vonk_math::{Point3, Vector3};
    let m = 2_f32.powi(60);
    let a = Point3::ORIGIN;
    let points = [a, a + Vector3::X, a + Vector3::Y, Point3::new(-m, -m, -m)];
    let hull = ConvexPolyhedron::try_from_points(&points).unwrap();
    assert_eq!(hull.volume(), m / 6.);
    assert!(points.into_iter().all(|p| hull.contains(p)));
}

/// Checks that geometry errors identify the violated input or result contract.
#[test]
fn errors_explain_the_failed_contract() {
    /// Formats an error through its display contract for comparison with the expected message.
    fn message(e: &dyn std::error::Error) -> String {
        e.to_string()
    }
    let messages = [
        GeometryError::InvalidInput,
        GeometryError::InsufficientDimension,
        GeometryError::SizeOverflow,
        GeometryError::Unrepresentable,
        GeometryError::InconsistentTopology,
    ]
    .map(|e| message(&e));
    assert!(messages.iter().all(|s| !s.is_empty()));
    assert_eq!(
        messages
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        5
    );
}

/// Uses widely separated coordinate scales to exercise the orientation fallback.
#[test]
fn opposite_scales_preserve_a_nonzero_turn() {
    let m = 2_f32.powi(60);
    let a = Point2::new(-m, -m);
    let b = Point2::ORIGIN;
    let c = Point2::new(-1., 0.);
    for [x, y, z] in [[a, b, c], [b, c, a], [a, c, b]] {
        let t = Triangle2::try_new(x, y, z).unwrap();
        assert_eq!(t.area(), m * 0.5);
        assert!(t.contains(a) && t.contains(b) && t.contains(c));
    }
}
