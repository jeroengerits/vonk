use vonk_collision::SpatialQuery as Query;
use vonk_geometry::Aabb2;
use vonk_math::Point2;

/// Checks that later clipping planes cannot create a patch after removal of every incident vertex.
#[test]
fn clipping_an_empty_face_cannot_create_contacts_on_later_planes() {
    use vonk_geometry::Obb3;
    use vonk_math::{Point3, Radians, Rotation3, Vector3};
    let half = Vector3::new(4., 0.1, 0.1);
    let a = Obb3::try_new(Point3::ORIGIN, half, Rotation3::IDENTITY).unwrap();
    let rotation = Rotation3::from_rotation_x(Radians::new(0.75))
        * Rotation3::from_rotation_y(Radians::new(0.75))
        * Rotation3::from_rotation_z(Radians::new(-1.5));
    let b = Obb3::try_new(Point3::new(1.25, 2., 1.5), half, rotation).unwrap();
    let q = Query::default();
    assert_eq!(q.manifold(&a, &b), Ok(None));
    let coarse = Query {
        angular: 0.999999,
        ..q
    };
    assert_eq!(
        coarse.manifold(&a, &b),
        Err(vonk_collision::CollisionError::Stalled)
    );
}

/// Uses mirrored box placements to check contact depth and normal orientation.
#[test]
fn left_and_right_face_contacts_have_opposite_normals() {
    let bounds = |x| Aabb2::try_new(Point2::new(x, -1.), Point2::new(x + 2., 1.)).unwrap();
    for sign in [-1., 1.] {
        let m = Query::default()
            .manifold(&bounds(0.), &bounds(2. * sign))
            .unwrap()
            .unwrap();
        assert_eq!(m.normal, [f64::from(sign), 0.]);
        assert_eq!(m.contacts.len(), 2);
        assert!(m.contacts.iter().all(|c| c.depth == 0. && c.a == c.b));
    }
}

/// Checks that swapping a corner contact does not introduce a second witness.
#[test]
fn rotated_corner_yields_one_contact_in_either_order() {
    use vonk_geometry::Obb2;
    use vonk_math::{Radians, Rotation2, Vector2};
    let q = Query::default();
    let a = Obb2::try_new(Point2::ORIGIN, Vector2::ONE, Rotation2::IDENTITY).unwrap();
    let b = Obb2::try_new(
        Point2::new(2., 0.),
        Vector2::ONE,
        Rotation2::try_new(Radians::new(0.7)).unwrap(),
    )
    .unwrap();
    for (x, y) in [(a, b), (b, a)] {
        let m = q.manifold(&x, &y).unwrap().unwrap();
        assert_eq!(m.contacts.len(), 1);
        assert!(m.contacts[0].depth > 0.);
    }
}

/// Uses subdivided hull boundaries to verify that contact features represent whole faces.
#[test]
fn hull_faces_merge_triangles_and_collinear_edges() {
    use vonk_geometry::{Aabb3, ConvexPolygon, ConvexPolyhedron};
    use vonk_math::Point3;
    let q = Query::default();
    let polygon = ConvexPolygon::try_new(
        [[0., 0.], [0., 2.], [2., 2.], [2., 1.], [2., 0.]]
            .map(Point2::from_array)
            .to_vec(),
    )
    .unwrap();
    let other = Aabb2::try_new(Point2::new(2., 0.), Point2::new(4., 2.)).unwrap();
    assert_eq!(
        q.manifold(&polygon, &other)
            .unwrap()
            .unwrap()
            .contacts
            .len(),
        2
    );
    let corners: [_; 8] = std::array::from_fn(|i| {
        Point3::new((i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32)
    });
    let hull = ConvexPolyhedron::try_from_points(&corners).unwrap();
    let b = Aabb3::try_new(Point3::new(1., 0., 0.), Point3::new(2., 1., 1.)).unwrap();
    let m = q.manifold(&hull, &b).unwrap().unwrap();
    assert_eq!(m.contacts.len(), 4);
    for c in m.contacts {
        assert_eq!(c.a, c.b);
        assert_eq!(c.depth, 0.);
    }
}

/// Separates an edge overlap of positive length from a single common endpoint.
#[test]
fn edge_clips_to_shared_span_or_one_corner() {
    let a = Aabb2::try_new(Point2::new(0., 0.), Point2::new(2., 2.)).unwrap();
    for y in [1., 2.] {
        let b = Aabb2::try_new(Point2::new(2., y), Point2::new(4., 4.)).unwrap();
        let m = Query::default().manifold(&a, &b).unwrap().unwrap();
        assert_eq!(m.contacts.len(), if y == 1. { 2 } else { 1 });
        for p in m.contacts {
            assert_eq!(p.a, p.b);
            assert_eq!(p.a[0], 2.);
            assert!(p.a[1] >= f64::from(y));
        }
    }
}
