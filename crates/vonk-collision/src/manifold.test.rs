use vonk_collision::SpatialQuery as Query;
use vonk_geometry::Aabb3;
use vonk_math::Point3;

/// Checks reproducible contact anchors for boxes sharing a resting face.
#[test]
fn resting_boxes_have_four_stable_anchors() {
    let q = Query::default();
    let a = Aabb3::try_new(Point3::from_array([0.; 3]), Point3::from_array([2.; 3])).unwrap();
    for x in [0., 0.25, 0.5] {
        let b = Aabb3::try_new(Point3::new(x, 1.5, 0.), Point3::new(2. + x, 3., 2.)).unwrap();
        let m = q.manifold(&a, &b).unwrap().unwrap();
        assert_eq!(m.contacts.len(), 4);
        assert_eq!(q.manifold(&a, &b).unwrap().unwrap(), m);
        let reverse = q.manifold(&b, &a).unwrap().unwrap();
        assert_eq!(m.normal, reverse.normal.map(|x| -x));
        for p in m.contacts {
            assert_eq!(p.depth, 0.5);
            assert!(reverse.contacts.iter().any(|r| r.b == p.a && r.a == p.b));
        }
    }
}
