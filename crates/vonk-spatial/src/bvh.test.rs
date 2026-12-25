//! A direct slab scan checks forward intervals in wide precision. The mesh
//! example then checks that candidate filtering preserves real hits and
//! discards box-only contacts.

use vonk_geometry::{Aabb2, Aabb3, Ray2, Ray3};
use vonk_math::{Point2, Point3, Vector2, Vector3};
use vonk_spatial::{Bvh, SpatialError};

/// Computes a forward-ray reference hit by intersecting independent slab intervals.
fn forward_hit<const D: usize>(
    lo: [f32; D],
    hi: [f32; D],
    origin: [f32; D],
    direction: [f32; D],
) -> bool {
    let mut starts = vec![0.0];
    let mut ends = Vec::new();
    for i in 0..D {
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

macro_rules! checks {
    ($module:ident,$d:literal,$point:ident,$bounds:ident,$ray:ident,$vector:ident) => {
        mod $module {
            use super::*;
            type Tree = Bvh<$d>;
            /// Places the fixture coordinates on the first and last axes of the selected dimension.
            fn p(x: f32, y: f32) -> $point {
                let mut coords = [0.; $d];
                coords[0] = x;
                coords[$d - 1] = y;
                $point::from_array(coords)
            }
            /// Builds test bounds in the same frame used by the point fixtures.
            fn bounds(x: f32, y: f32, u: f32, v: f32) -> $bounds {
                $bounds::try_new(p(x, y), p(u, v)).unwrap()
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
                    tree.ray_candidates($ray::try_new(p(0., 0.), $vector::X).unwrap())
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
                    (p(-m, 0.), $vector::X),
                    (p(m, 0.), -$vector::X),
                    (p(-1., 1.), $vector::X),
                    (p(-1., 1_f32.next_up()), $vector::X),
                    (p(-1., 0.), p(1., 1.).to_vector()),
                    (p(0., 0.), $vector::Y),
                    (p(0., 0.), $vector::X),
                    (p(2., 2.), $vector::X),
                ] {
                    let ray = $ray::try_new(o, d).unwrap();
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
                let far = $ray::try_new(p(-m, 0.), $vector::X).unwrap();
                assert_eq!(entries[3].1.ray_intersection(far), None);
                assert!(tree.ray_candidates(far).contains(&4));
            }
        }
    };
}
checks!(bvh2, 2, Point2, Aabb2, Ray2, Vector2);
checks!(bvh3, 3, Point3, Aabb3, Ray3, Vector3);

#[path = "../examples/spatial.rs"]
mod example;

mod mesh {
    use super::*;
    use vonk_geometry::{BoundingVolume, TriangleMesh};

    /// Runs the mesh query example as an executable integration check.
    #[test]
    fn example_assertions() {
        example::main().unwrap();
    }

    /// Checks candidate refinement against exhaustive triangle tests under winding reversal.
    #[test]
    fn both_windings_shared_edge_and_misses_match_the_surface_scan() {
        let vertices = vec![
            Point3::ORIGIN,
            Point3::new(2., 0., 0.),
            Point3::new(0., 2., 0.),
            Point3::new(2., 2., 0.),
            Point3::new(0., 0., -2.),
            Point3::new(2., 0., -2.),
            Point3::new(0., 2., -2.),
        ];
        let mesh = TriangleMesh::try_new(vertices, vec![[4, 5, 6], [0, 1, 2], [3, 1, 2]]).unwrap();
        let index = example::IndexedMesh::try_new(&mesh).unwrap();
        for (x, y) in [(0.5, 0.5), (1., 1.), (1.5, 1.5), (3., 3.)] {
            for side in [-1., 1.] {
                let ray = Ray3::try_new(Point3::new(x, y, 3. * side), -side * Vector3::Z).unwrap();
                assert_eq!(
                    index.ray_intersection(ray).unwrap(),
                    mesh.ray_intersection(ray)
                );
            }
        }
    }

    /// Distinguishes broad-phase box overlap from an actual triangle hit.
    #[test]
    fn a_box_hit_can_miss_the_entire_mesh() {
        let mesh = TriangleMesh::try_new(
            vec![
                Point3::ORIGIN,
                Point3::new(2., 0., 0.),
                Point3::new(0., 2., 0.),
            ],
            vec![[0, 1, 2]],
        )
        .unwrap();
        let ray = Ray3::try_new(Point3::new(1.5, 1.5, 1.), -Vector3::Z).unwrap();
        let bounds = mesh.triangle(0).unwrap().bounding_volume().unwrap();
        assert_eq!(bounds.ray_intersection(ray), Some(1.));
        assert_eq!(mesh.ray_intersection(ray), None);
        let index = example::IndexedMesh::try_new(&mesh).unwrap();
        assert_eq!(
            index.ray_intersection(ray).unwrap(),
            mesh.ray_intersection(ray)
        );
    }
}
