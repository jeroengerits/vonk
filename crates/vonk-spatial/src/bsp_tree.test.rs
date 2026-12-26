//! Region lookup remains meaningful with no objects. Oblique planes and tiny
//! negative distances expose accidental reversal or rounding of the selected
//! half-space.

use BspNode::{Branch, Leaf};
use vonk_geometry::{Aabb3, Plane};
use vonk_math::{Point3, Vector3};
use vonk_spatial::{BspNode, BspTree, SpatialError};

/// Builds a splitting branch with explicit front and back children.
fn branch(normal: Vector3, front: usize, back: usize) -> BspNode {
    Branch {
        plane: Plane::try_new(Point3::ORIGIN, normal).unwrap(),
        front,
        back,
    }
}

/// Supplies a box with equal side lengths for classification against a plane.
fn cube(x: f32, y: f32, z: f32, half: f32) -> Aabb3 {
    let c = Point3::new(x, y, z);
    let h = Vector3::splat(half);
    Aabb3::try_new(c - h, c + h).unwrap()
}

/// Checks that leaf region identity does not depend on stored object IDs.
#[test]
fn lone_leaf_covers_space_and_region_and_object_ids_are_independent() {
    let b = cube(1., 1., 1., 1.);
    let tree = BspTree::try_new(&[(5, b)], &[Leaf(5)]).unwrap();
    assert!(!tree.is_empty());
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.bounds(5), Some(b));
    assert_eq!(tree.bounds(9), None);
    assert_eq!(tree.query_aabb(cube(0., 0., 0., 0.)), [5]);
    assert_eq!(tree.locate(Point3::new(-f32::MAX, 0., 0.)), Ok(5));
    assert_eq!(
        tree.locate(Point3::new(f32::NAN, 0., 0.)),
        Err(SpatialError::InvalidInput)
    );
    assert_eq!(
        BspTree::try_new(&[(5, b), (5, b)], &[Leaf(9)]).unwrap_err(),
        SpatialError::DuplicateId
    );
}

/// Queries nested partitions without objects to isolate region classification.
#[test]
fn empty_index_still_locates_nested_oblique_and_reversed_regions() {
    let nodes = [
        branch(Vector3::new(1., -1., 0.), 1, 2),
        branch(-Vector3::Z, 3, 4),
        Leaf(2),
        Leaf(3),
        Leaf(4),
    ];
    let tree = BspTree::try_new(&[], &nodes).unwrap();
    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert!(tree.query_aabb(cube(0., 0., 0., 10.)).is_empty());
    assert_eq!(tree.locate(Point3::new(-1., 1., 0.)), Ok(2));
    assert_eq!(tree.locate(Point3::new(1., 1., 0.)), Ok(3));
    assert_eq!(tree.locate(Point3::new(2., 1., -4.)), Ok(3));
    assert_eq!(tree.locate(Point3::new(2., 1., 4.)), Ok(4));
    let reversed = [branch(Vector3::new(-1., 1., 0.), 1, 2), Leaf(1), Leaf(2)];
    let tree = BspTree::try_new(&[], &reversed).unwrap();
    assert_eq!(tree.locate(Point3::new(-1., 1., 0.)), Ok(1));
    assert_eq!(tree.locate(Point3::ORIGIN), Ok(1));
}

/// Uses a tiny negative distance that would disappear in single precision.
#[test]
fn point_classification_retains_a_negative_distance_rounding_to_zero() {
    let nodes = [
        branch(Vector3::new(f32::MAX, 1., 0.), 1, 2),
        Leaf(11),
        Leaf(22),
    ];
    let tree = BspTree::try_new(&[], &nodes).unwrap();
    assert_eq!(tree.locate(Point3::new(0., -f32::from_bits(1), 0.)), Ok(22));
}

/// Compares tree results against closed-box scanning near splitting planes.
#[test]
fn crossing_touching_and_nested_boxes_match_closed_scan() {
    let nodes = [
        branch(Vector3::new(1., -1., 0.), 1, 2),
        branch(-Vector3::Z, 3, 4),
        Leaf(2),
        Leaf(3),
        Leaf(4),
    ];
    let entries = [
        (1, cube(0., 0., 0., 0.)),
        (2, cube(0., 0., 0., 2.)),
        (3, cube(2., 0., 0., 1.)),
        (4, cube(-2., 0., 0., 1.)),
        (5, cube(3., 0., 2., 0.5)),
        (6, cube(3., 0., -2., 0.5)),
        (7, cube(-3., 0., 0., 0.5)),
        (8, cube(-3., 0., 0., 0.5)),
        (9, cube(3., 0., 0., 0.25)),
    ];
    let tree = BspTree::try_new(&entries, &nodes).unwrap();
    for query in entries.map(|(_, b)| b).into_iter().chain([
        cube(0., 0., 0., 5.),
        cube(1., 1., 0., 0.),
        cube(-1., -1., 0., 0.),
        cube(5., 5., 5., 0.),
        cube(3., 0., 0.25, 0.),
        cube(3., 0., -0.25, 0.),
        cube(0., 0., 0., f32::MAX),
    ]) {
        let expected: Vec<_> = entries
            .iter()
            .filter(|(_, b)| b.intersects(query))
            .map(|&(id, _)| id)
            .collect();
        let mut actual = tree.query_aabb(query);
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

/// Exercises invalid graph structure independently of the stored object bounds.
#[test]
fn rejects_empty_unreachable_shared_cyclic_and_invalid_child_references() {
    for nodes in [
        vec![],
        vec![Leaf(1), Leaf(2)],
        vec![branch(Vector3::X, 1, 1), Leaf(1)],
        vec![branch(Vector3::X, 1, 0), Leaf(1)],
        vec![branch(Vector3::X, 1, usize::MAX), Leaf(1)],
        vec![
            branch(Vector3::X, 1, 2),
            branch(Vector3::Y, 3, 2),
            Leaf(2),
            Leaf(3),
        ],
    ] {
        assert_eq!(
            BspTree::try_new(&[], &nodes).unwrap_err(),
            SpatialError::InvalidInput
        );
    }
    let duplicates = [branch(Vector3::X, 1, 2), Leaf(1), Leaf(1)];
    assert_eq!(
        BspTree::try_new(&[], &duplicates).unwrap_err(),
        SpatialError::DuplicateId
    );
}

/// Checks the deepest admissible path and its immediate successor.
#[test]
fn allows_at_most_sixty_four_branches_per_path() {
    let mut nodes = vec![Leaf(0)];
    for i in 0..65 {
        nodes[2 * i] = branch(Vector3::X, 2 * i + 1, 2 * i + 2);
        nodes.push(Leaf(i as u64));
        nodes.push(Leaf(i as u64 + 1));
        if i == 63 {
            assert!(BspTree::try_new(&[], &nodes).is_ok());
        }
    }
    assert_eq!(
        BspTree::try_new(&[], &nodes).unwrap_err(),
        SpatialError::InvalidInput
    );
}
