use vonk_collision::Query;
use vonk_geometry::Aabb2;
use vonk_math::Point2;

/// Checks reproducible contact anchors for boxes sharing a resting face.
#[test]
fn resting_boxes_have_two_stable_anchors() {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::from_array([0.; 2]), Point2::from_array([2.; 2])).unwrap();
    for x in [0., 0.25, 0.5] {
        let b = Aabb2::try_new(Point2::new(x, 1.5), Point2::new(2. + x, 3.)).unwrap();
        let m = q.manifold(&a, &b).unwrap().unwrap();
        assert_eq!(m.contacts.len(), 2);
        assert_eq!(q.manifold(&a, &b).unwrap().unwrap(), m);
        let reverse = q.manifold(&b, &a).unwrap().unwrap();
        assert_eq!(m.normal, reverse.normal.map(|x| -x));
        for p in m.contacts {
            assert_eq!(p.depth, 0.5);
            assert!(reverse.contacts.iter().any(|r| r.b == p.a && r.a == p.b));
        }
    }
}
