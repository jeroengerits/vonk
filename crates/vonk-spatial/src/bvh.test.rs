//! A direct slab scan checks forward intervals in wide precision. The triangle
//! example then checks that candidate filtering preserves real hits and
//! discards box-only contacts.

use vonk_geometry::{Aabb2, Ray2};
use vonk_math::{Point2, Vector2};
use vonk_spatial::{Bvh, SpatialError};

/// Computes a forward-ray reference hit by intersecting independent slab intervals.
fn forward_hit(lo: [f32; 2], hi: [f32; 2], origin: [f32; 2], direction: [f32; 2]) -> bool {
    let mut starts = vec![0.0];
    let mut ends = Vec::new();
    for i in 0..2 {
        if direction[i] == 0. {
            if !(lo[i]..=hi[i]).contains(&origin[i]) {
                return false;
            }
        } else {
            let (start, end) = if direction[i] > 0. {
                (lo[i], hi[i])
            } else {
                (hi[i], lo[i])
            };
            let t = |x| (f64::from(x) - f64::from(origin[i])) / f64::from(direction[i]);
            starts.push(t(start));
            ends.push(t(end));
        }
    }
    starts
        .iter()
        .all(|start| ends.iter().all(|end| start <= end))
}

mod bvh2 {
    use super::*;
    type Tree = Bvh<2>;
    fn p(x: f32, y: f32) -> Point2 {
        Point2::new(x, y)
    }
    /// Builds test bounds in the same frame used by the point fixtures.
    fn bounds(x: f32, y: f32, u: f32, v: f32) -> Aabb2 {
        Aabb2::try_new(p(x, y), p(u, v)).unwrap()
    }

    /// Distinguishes an empty hierarchy from a rejected duplicate ID.
    #[test]
    fn empty_and_duplicate_ids() {
        let tree = Tree::try_new(&[]).unwrap();
        let b = bounds(0., 0., 1., 1.);
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.bounds(3), None);
        assert!(tree.query_aabb(b).is_empty());
        assert!(
            tree.ray_candidates(Ray2::try_new(p(0., 0.), Vector2::X).unwrap())
                .is_empty()
        );
        assert_eq!(
            Tree::try_new(&[(3, b), (3, b)]).unwrap_err(),
            SpatialError::DuplicateId
        );
    }

    /// Uses centroid ties and boundary contact to compare hierarchy pruning with exhaustive scanning.
    #[test]
    fn identical_centroids_and_touching_boxes_match_scan() {
        let entries: Vec<_> = (0..97)
            .rev()
            .map(|id| {
                let r = (id % 17) as f32;
                (id, bounds(-r, -r, r, r))
            })
            .collect();
        let tree = Tree::try_new(&entries).unwrap();
        assert!(!tree.is_empty());
        assert_eq!(tree.len(), entries.len());
        for &(id, b) in &entries {
            assert_eq!(tree.bounds(id), Some(b));
        }
        for x in [0., 1., 4., 16., 17.] {
            let q = bounds(x, 0., 20., 0.);
            let mut expected: Vec<_> = entries
                .iter()
                .filter(|(_, b)| b.intersects(q))
                .map(|&(id, _)| id)
                .collect();
            let mut actual = tree.query_aabb(q);
            actual.sort_unstable();
            expected.sort_unstable();
            assert_eq!(actual, expected);
        }
    }

    /// Compares candidate leaves with a wide-precision ray-box oracle.
    #[test]
    fn forward_rays_match_independent_wide_intervals() {
        let m = f32::MAX;
        let entries = [
            (1, bounds(0., 0., 1., 1.)),
            (2, bounds(-2., -2., -1., -1.)),
            (3, bounds(0., 1., 1., 1.)),
            (4, bounds(m, 0., m, 0.)),
            (5, bounds(-m, 0., -m, 0.)),
            (6, bounds(-1., -1., 1., 1.)),
            (7, bounds(-1., -1., 1., 1.)),
            (8, bounds(-m, -m, m, m)),
        ];
        let tree = Tree::try_new(&entries).unwrap();
        for (o, d) in [
            (p(-m, 0.), Vector2::X),
            (p(m, 0.), -Vector2::X),
            (p(-1., 1.), Vector2::X),
            (p(-1., 1_f32.next_up()), Vector2::X),
            (p(-1., 0.), p(1., 1.).to_vector()),
            (p(0., 0.), Vector2::Y),
            (p(0., 0.), Vector2::X),
            (p(2., 2.), Vector2::X),
        ] {
            let ray = Ray2::try_new(o, d).unwrap();
            let expected: Vec<_> = entries
                .iter()
                .filter(|(_, b)| {
                    forward_hit(
                        b.min().to_array(),
                        b.max().to_array(),
                        o.to_array(),
                        ray.direction().to_array(),
                    )
                })
                .map(|&(id, _)| id)
                .collect();
            let mut actual = tree.ray_candidates(ray);
            actual.sort_unstable();
            assert_eq!(actual, expected, "{ray:?}");
        }
        let far = Ray2::try_new(p(-m, 0.), Vector2::X).unwrap();
        assert_eq!(entries[3].1.ray_intersection(far), None);
        assert!(tree.ray_candidates(far).contains(&4));
    }
}

#[path = "../examples/spatial.rs"]
mod example;

#[test]
fn example_assertions() {
    example::main().unwrap();
}

#[test]
fn box_candidate_can_miss_the_triangle() {
    use vonk_geometry::{BoundingVolume, Triangle2};

    let triangle =
        Triangle2::try_new(Point2::ORIGIN, Point2::new(2., 0.), Point2::new(0., 2.)).unwrap();
    let ray = Ray2::try_new(Point2::new(1.5, 1.5), Vector2::X).unwrap();
    let bounds = triangle.bounding_volume().unwrap();
    assert_eq!(
        Bvh::<2>::try_new(&[(7, bounds)])
            .unwrap()
            .ray_candidates(ray),
        [7]
    );
    let triangles = [triangle];
    let index = example::IndexedTriangles::try_new(&triangles).unwrap();
    assert_eq!(index.ray_intersection(ray).unwrap(), None);
}
