//! The same sequence drives each index and an independent list of live boxes.
//!
//! Sorting the returned IDs preserves duplicates, so repeated visits to the
//! same entry remain visible in the comparison.

use vonk_geometry::{Aabb2, Aabb3};
use vonk_geometry::{Ray2, Ray3};
use vonk_math::{Vector2, Vector3};
use vonk_spatial::{SparseGrid, SparseVoxelOctree, SweepAndPrune, VoxelGrid};
#[path = "../tests/support/scenes.rs"]
mod scenes;
use scenes::{partition, row, square, strip};
use vonk_math::{Point2, Point3};
use vonk_spatial::{
    AabbQuery, BspNode, BspTree, Bvh, DynamicAabbTree, KdTree, MutableSpatialIndex, Octree,
    QuadTree, RTree, SpatialError, SpatialHash,
};

#[test]
fn partition_regions_and_crossing_boxes_are_independent() {
    let (entries, nodes) = partition();
    let empty = BspTree::try_new(&[], &nodes).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.locate(Point3::ORIGIN), Ok(10));
    let tree = BspTree::try_new(&entries, &nodes).unwrap();
    assert!(!tree.is_empty());
    assert_eq!(tree.len(), 3);
    assert_eq!(tree.bounds(7), Some(strip(0.)));
    assert_eq!(tree.bounds(10), None);
    assert_eq!(tree.locate(Point3::ORIGIN), Ok(10));
    assert_eq!(tree.locate(Point3::new(-1., 0., 0.)), Ok(20));
    compare(tree.query_aabb(strip(0.)), &[7, 8]);
    compare(tree.query_aabb(strip(-2.)), &[9]);
    assert!(BspTree::try_new(&entries, &nodes[..2]).is_err());
}

#[test]
fn planar_hierarchy_includes_touching_neighbors_and_only_forward_rays() {
    let entries: Vec<_> = (0..128).map(|id| (id, square(id as f32))).collect();
    let tree = Bvh::<2>::try_new(&entries).unwrap();
    assert_eq!(tree.len(), 128);
    compare(tree.query_aabb(entries[64].1), &[63, 64, 65]);
    let origin = Point2::new(1.5, -1.);
    compare(
        tree.ray_candidates(Ray2::try_new(origin, Vector2::Y).unwrap()),
        &[1],
    );
    compare(
        tree.ray_candidates(Ray2::try_new(origin, -Vector2::Y).unwrap()),
        &[],
    );
    let one = Bvh::<2>::try_new(&[(7, square(0.))]).unwrap();
    assert_eq!(one.len(), 1);
    assert!(!one.is_empty());
    assert!(Bvh::<2>::try_new(&[]).unwrap().is_empty());
    assert_eq!(one.bounds(7), Some(square(0.)));
    assert_eq!(one.bounds(8), None);
}

#[test]
fn spatial_hierarchy_tracks_original_ids_and_parallel_slab_misses() {
    let tree = Bvh::<3>::try_new(&row()).unwrap();
    assert_eq!(tree.len(), 32);
    assert!(!tree.is_empty());
    assert!(Bvh::<3>::try_new(&[]).unwrap().is_empty());
    assert_eq!(tree.bounds(7), Some(strip(5.25)));
    assert_eq!(tree.bounds(32), None);
    compare(tree.query_aabb(strip(4.)), &[4, 5, 6]);
    for (z, expected) in [(0.5, (0..32).collect::<Vec<_>>()), (2., vec![])] {
        let ray = Ray3::try_new(Point3::new(-1., 0.5, z), Vector3::X).unwrap();
        compare(tree.ray_candidates(ray), &expected);
    }
}

#[test]
fn lattice_neighbors_break_equal_distances_by_id() {
    let one = KdTree::<2>::try_new(&[(7, Point2::ORIGIN)]).unwrap();
    assert_eq!(one.len(), 1);
    assert!(!one.is_empty());
    assert!(KdTree::<2>::try_new(&[]).unwrap().is_empty());
    let points: Vec<_> = (0..256)
        .map(|i| (i, Point2::new((i % 16) as f32, (i / 16) as f32)))
        .collect();
    let tree = KdTree::<2>::try_new(&points).unwrap();
    assert_eq!(tree.len(), 256);
    assert_eq!(tree.point(42), Some(Point2::new(10., 2.)));
    assert_eq!(tree.point(256), None);
    let q = Point2::new(8.5, 2.25);
    assert_eq!(tree.nearest(q), Ok(Some(40)));
    assert_eq!(
        tree.k_nearest(q, 8).unwrap(),
        [40, 41, 56, 57, 24, 25, 39, 42]
    );
    compare(
        tree.within_radius(q, 3.).unwrap(),
        &[
            7, 8, 9, 10, 22, 23, 24, 25, 26, 27, 38, 39, 40, 41, 42, 43, 54, 55, 56, 57, 58, 59,
            71, 72, 73, 74, 88, 89,
        ],
    );
}

#[test]
fn center_distances_differ_from_distances_to_box_faces() {
    let points: Vec<_> = row().into_iter().map(|(id, b)| (id, b.center())).collect();
    let tree = KdTree::<3>::try_new(&points).unwrap();
    assert_eq!(tree.len(), 32);
    assert!(!tree.is_empty());
    assert!(KdTree::<3>::try_new(&[]).unwrap().is_empty());
    assert_eq!(tree.point(7), Some(Point3::new(5.75, 0.5, 0.5)));
    assert_eq!(tree.point(32), None);
    let q = strip(4.).center();
    assert_eq!(tree.nearest(q), Ok(Some(5)));
    assert_eq!(tree.k_nearest(q, 8).unwrap(), [5, 6, 4, 7, 3, 8, 2, 9]);
    compare(tree.within_radius(q, 2.).unwrap(), &[3, 4, 5, 6, 7, 8]);
    compare(
        tree.within_radius(Point3::new(4.5, 0.5, 3.), 2.).unwrap(),
        &[],
    );
}

macro_rules! check_unit_index {
    ($index:expr, $unit:expr, $moved:expr) => {{
        let mut index = $index;
        let (unit, moved) = ($unit, $moved);
        assert!(index.is_empty());
        index.insert(7, unit).unwrap();
        assert_eq!(index.len(), 1);
        assert!(!index.is_empty());
        assert_eq!(index.bounds(7), Some(unit));
        compare(index.query_aabb(unit), &[7]);
        assert_eq!(index.insert(7, moved), Err(SpatialError::DuplicateId));
        index.insert(8, unit).unwrap();
        compare(index.query_aabb(unit), &[7, 8]);
        assert_eq!(index.remove(8), Ok(unit));
        index.update(7, moved).unwrap();
        assert_eq!(index.bounds(7), Some(moved));
        compare(index.query_aabb(unit), &[]);
        compare(index.query_aabb(moved), &[7]);
        index.update(7, unit).unwrap();
        assert_eq!(index.remove(7), Ok(unit));
        assert_eq!(index.bounds(7), None);
        assert_eq!(index.remove(7), Err(SpatialError::MissingId));
        assert!(index.is_empty());
        assert_eq!(index.len(), 0);
    }};
}

fn diagonal2(x: f32) -> Aabb2 {
    Aabb2::try_new(Point2::new(x, x), Point2::new(x + 1., x + 1.)).unwrap()
}

macro_rules! check_strip_index {
    ($index:expr) => {{
        let mut index = $index;
        assert!(index.is_empty());
        for (id, bounds) in row() {
            index.insert(id, bounds).unwrap();
        }
        assert!(!index.is_empty());
        assert_eq!(index.len(), 32);
        assert_eq!(index.bounds(7), Some(strip(5.25)));
        compare(index.query_aabb(strip(4.)), &[4, 5, 6]);
        let far = strip(40.);
        index.insert(32, far).unwrap();
        assert_eq!(index.len(), 33);
        compare(index.query_aabb(far), &[32]);
        assert_eq!(index.insert(32, strip(0.)), Err(SpatialError::DuplicateId));
        assert_eq!(index.remove(32), Ok(far));
        index.update(7, far).unwrap();
        compare(index.query_aabb(strip(5.25)), &[6, 8]);
        compare(index.query_aabb(far), &[7]);
        assert_eq!(index.bounds(7), Some(far));
        index.update(7, strip(5.25)).unwrap();
        assert_eq!(index.remove(7), Ok(strip(5.25)));
        assert_eq!(index.len(), 31);
        assert_eq!(index.bounds(7), None);
        assert_eq!(index.update(7, far), Err(SpatialError::MissingId));
        compare(index.query_aabb(strip(5.25)), &[6, 8]);
        let face = Aabb3::try_new(Point3::new(4., 0., 1.), Point3::new(5., 1., 1.)).unwrap();
        let above = Aabb3::try_new(Point3::new(4., 0., 1.125), Point3::new(5., 1., 2.)).unwrap();
        compare(index.query_aabb(face), &[4, 5, 6]);
        compare(index.query_aabb(above), &[]);
    }};
}

fn adjacent(count: u64) -> Vec<(u64, u64)> {
    (1..count).map(|id| (id - 1, id)).collect()
}

#[test]
fn dynamic_strip_uses_tight_boxes_for_queries_and_pairs() {
    assert!(DynamicAabbTree::<3>::try_new(-0.25).is_err());
    check_strip_index!(DynamicAabbTree::<3>::try_new(0.25).unwrap());
    let mut tree = DynamicAabbTree::<3>::try_new(0.25).unwrap();
    for (id, bounds) in row() {
        tree.insert(id, bounds).unwrap();
    }
    let mut pairs = tree.overlapping_pairs();
    pairs.sort_unstable();
    assert_eq!(pairs, adjacent(32));
}

#[test]
fn rtree_strip_updates_and_removals_preserve_touching_neighbors() {
    check_strip_index!(RTree::<3>::new());
}

#[test]
fn hash_strip_radius_includes_the_tangent_face_of_box_two() {
    assert!(SpatialHash::<3>::try_new(Point3::ORIGIN, 0.).is_err());
    check_strip_index!(SpatialHash::<3>::try_new(Point3::ORIGIN, 1.).unwrap());
    let mut hash = SpatialHash::<3>::try_new(Point3::ORIGIN, 1.).unwrap();
    for (id, bounds) in row() {
        hash.insert(id, bounds).unwrap();
    }
    compare(
        hash.within_radius(strip(4.).center(), 2.).unwrap(),
        &[2, 3, 4, 5, 6, 7, 8],
    );
}

#[test]
fn planar_sweep_preserves_touching_pairs_after_reordering() {
    let mut sweep = SweepAndPrune::<2>::default();
    for id in 0..64 {
        sweep.insert(id, square(id as f32)).unwrap();
    }
    assert_eq!(sweep.overlapping_pairs(), adjacent(64));
    sweep.insert(64, square(64.)).unwrap();
    assert_eq!(sweep.overlapping_pairs(), adjacent(65));
    assert_eq!(sweep.remove(64), Ok(square(64.)));
    sweep.update(32, square(64.)).unwrap();
    let mut expected = adjacent(64);
    expected.retain(|&(a, b)| a != 32 && b != 32);
    let mut moved = expected.clone();
    moved.push((32, 63));
    moved.sort_unstable();
    assert_eq!(sweep.overlapping_pairs(), moved);
    sweep.update(32, square(32.)).unwrap();
    assert_eq!(sweep.remove(32), Ok(square(32.)));
    assert_eq!(sweep.overlapping_pairs(), expected);
}

#[test]
fn spatial_sweep_distinguishes_isolated_insertion_move_and_removal() {
    let mut sweep = SweepAndPrune::<3>::default();
    for (id, bounds) in row() {
        sweep.insert(id, bounds).unwrap();
    }
    assert_eq!(sweep.overlapping_pairs(), adjacent(32));
    sweep.insert(32, strip(40.)).unwrap();
    assert_eq!(sweep.overlapping_pairs(), adjacent(32));
    assert_eq!(sweep.insert(32, strip(0.)), Err(SpatialError::DuplicateId));
    assert_eq!(sweep.remove(32), Ok(strip(40.)));
    sweep.update(7, strip(40.)).unwrap();
    let mut expected = adjacent(32);
    expected.retain(|&(a, b)| a != 7 && b != 7);
    assert_eq!(sweep.overlapping_pairs(), expected);
    assert_eq!(sweep.remove(7), Ok(strip(40.)));
    sweep.insert(7, strip(5.25)).unwrap();
    assert_eq!(sweep.remove(7), Ok(strip(5.25)));
    assert_eq!(sweep.remove(7), Err(SpatialError::MissingId));
    assert_eq!(sweep.overlapping_pairs(), expected);
}

#[test]
fn byte_cells_distinguish_absence_and_domain_errors() {
    assert!(SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 0.).is_err());
    let mut grid = SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap();
    assert_eq!(grid.get([1, 1]), None);
    grid.insert([1, 1], 1);
    assert_eq!(grid.get([1, 1]), Some(&1));
    assert_eq!(grid.get([-1, 1]), None);
    assert!(VoxelGrid::<u8>::try_new([8, 0, 8]).is_err());
    assert!(SparseVoxelOctree::<u8>::try_new(usize::BITS).is_err());
    let mut dense = VoxelGrid::<u8>::try_new([8; 3]).unwrap();
    let mut sparse = SparseVoxelOctree::<u8>::try_new(3).unwrap();
    dense.set([1; 3], 1).unwrap();
    sparse.set([1; 3], 1).unwrap();
    for (key, expected) in [
        ([1; 3], Ok(Some(&1u8))),
        ([7; 3], Ok(None)),
        ([1, 1, 8], Err(SpatialError::OutOfDomain)),
    ] {
        assert_eq!(dense.get(key), expected);
        assert_eq!(sparse.get(key), expected);
    }
}

#[test]
fn planar_dynamic_pairs_exclude_padding_only_contacts() {
    assert!(DynamicAabbTree::<2>::try_new(-0.25).is_err());
    check_unit_index!(
        DynamicAabbTree::<2>::try_new(0.25).unwrap(),
        square(0.),
        diagonal2(3.)
    );
    let mut tree = DynamicAabbTree::<2>::try_new(0.25).unwrap();
    for (id, x) in [(7, 0.), (8, 1.), (9, 2.125)] {
        tree.insert(id, square(x)).unwrap();
    }
    assert_eq!(tree.overlapping_pairs(), [(7, 8)]);
}

#[test]
fn planar_hash_counts_each_multicell_box_once() {
    assert!(SpatialHash::<2>::try_new(Point2::ORIGIN, 0.).is_err());
    check_unit_index!(
        SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap(),
        square(0.),
        diagonal2(3.)
    );
    let mut hash = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap();
    hash.insert(7, square(0.)).unwrap();
    compare(hash.within_radius(Point2::ORIGIN, 2.).unwrap(), &[7]);
    hash.insert(8, square(2.)).unwrap();
    hash.insert(9, diagonal2(2.)).unwrap();
    compare(hash.within_radius(Point2::ORIGIN, 2.).unwrap(), &[7, 8]);
}

#[test]
fn planar_rtree_relocates_one_id_without_leaving_a_stale_row() {
    check_unit_index!(RTree::<2>::new(), square(0.), diagonal2(3.));
}

#[test]
fn quad_root_rejects_external_moves_without_losing_the_entry() {
    let root = Aabb2::try_new(Point2::ORIGIN, Point2::new(8., 8.)).unwrap();
    assert!(QuadTree::try_new(root, 0, 5).is_err());
    check_unit_index!(
        QuadTree::try_new(root, 4, 5).unwrap(),
        square(0.),
        diagonal2(3.)
    );
    let mut tree = QuadTree::try_new(root, 4, 5).unwrap();
    tree.insert(7, square(0.)).unwrap();
    assert_eq!(tree.update(7, square(8.)), Err(SpatialError::OutOfDomain));
    compare(tree.query_aabb(square(0.)), &[7]);
}

#[test]
fn octree_checks_the_root_on_the_third_axis() {
    let root = Aabb3::try_new(Point3::ORIGIN, Point3::new(8., 8., 8.)).unwrap();
    let moved = Aabb3::try_new(Point3::new(3., 3., 3.), Point3::new(4., 4., 4.)).unwrap();
    assert!(Octree::try_new(root, 4, 65).is_err());
    check_unit_index!(Octree::try_new(root, 4, 5).unwrap(), strip(0.), moved);
    let mut tree = Octree::try_new(root, 4, 5).unwrap();
    tree.insert(7, strip(0.)).unwrap();
    let outside = Aabb3::try_new(Point3::new(0., 0., 8.), Point3::new(1., 1., 9.)).unwrap();
    assert_eq!(tree.update(7, outside), Err(SpatialError::OutOfDomain));
    compare(tree.query_aabb(strip(0.)), &[7]);
}

/// Distinguishes user-facing failure descriptions across spatial index operations.
#[test]
fn spatial_failures_have_distinct_error_messages() {
    use SpatialError::*;
    let errors: [&dyn std::error::Error; 5] = [
        &InvalidInput,
        &OutOfDomain,
        &SizeOverflow,
        &DuplicateId,
        &MissingId,
    ];
    let mut messages = std::collections::HashSet::new();
    for error in errors {
        assert!(!error.to_string().is_empty());
        assert!(messages.insert(error.to_string()));
    }
}

/// Compares IDs independent of traversal order and rejects duplicate candidates.
fn compare(mut found: Vec<u64>, expected: &[u64]) {
    found.sort_unstable();
    assert!(
        found.windows(2).all(|p| p[0] != p[1]),
        "duplicate matches: {found:?}"
    );
    assert_eq!(found, expected);
}

/// Checks the same expected query through the object-safe bounds interface.
fn compare_query<B>(index: &dyn AabbQuery<B>, bounds: B, expected: &[u64]) {
    compare(index.query_aabb(bounds), expected);
}

#[test]
fn coincident_rtree_entries_move_and_leave_independently() {
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    let moved = Aabb2::try_new(Point2::new(3., 3.), Point2::new(4., 4.)).unwrap();
    let touching = Aabb2::try_new(Point2::new(1., 0.), Point2::new(2., 1.)).unwrap();
    let mut tree = RTree::<2>::new();
    MutableSpatialIndex::insert(&mut tree, 7, bounds).unwrap();
    compare(AabbQuery::query_aabb(&tree, bounds), &[7]);
    MutableSpatialIndex::insert(&mut tree, 8, bounds).unwrap();
    compare(AabbQuery::query_aabb(&tree, touching), &[7, 8]);
    assert_eq!(
        MutableSpatialIndex::insert(&mut tree, 7, moved),
        Err(SpatialError::DuplicateId)
    );
    compare(AabbQuery::query_aabb(&tree, moved), &[]);
    MutableSpatialIndex::update(&mut tree, 7, moved).unwrap();
    compare(AabbQuery::query_aabb(&tree, bounds), &[8]);
    compare(AabbQuery::query_aabb(&tree, moved), &[7]);
    assert_eq!(MutableSpatialIndex::remove(&mut tree, 7), Ok(moved));
    compare(AabbQuery::query_aabb(&tree, moved), &[]);
    assert_eq!(MutableSpatialIndex::remove(&mut tree, 8), Ok(bounds));
    compare(AabbQuery::query_aabb(&tree, bounds), &[]);
    assert_eq!(
        MutableSpatialIndex::remove(&mut tree, 8),
        Err(SpatialError::MissingId)
    );
}

#[test]
fn flat_bounds_cross_split_planes_without_stale_or_duplicate_candidates() -> Result<(), SpatialError>
{
    let rect = |x, y, u, v| Aabb2::try_new(Point2::new(x, y), Point2::new(u, v)).unwrap();
    let root = rect(-8., -8., 8., 8.);
    let mut region = QuadTree::try_new(root, 1, 6)?;
    let mut hash = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.)?;
    let mut dynamic = DynamicAabbTree::<2>::try_new(1.)?;
    let mut tree = RTree::<2>::new();
    let indexes: [&mut dyn MutableSpatialIndex<Aabb2>; 4] =
        [&mut region, &mut hash, &mut dynamic, &mut tree];
    let origin = rect(0., 0., 0., 0.);
    let edge = rect(-8., -0., 8., 0.);
    for index in indexes {
        index.insert(u64::MAX, edge)?;
        index.insert(0, rect(0., -8., 0., 8.))?;
        index.insert(7, rect(-2., -2., 0., 0.))?;
        compare(index.query_aabb(origin), &[0, 7, u64::MAX]);
        index.update(7, rect(f32::from_bits(1), 0., 2., 2.))?;
        compare(index.query_aabb(origin), &[0, u64::MAX]);
        assert_eq!(index.remove(u64::MAX)?, edge);
        index.insert(u64::MAX, rect(8., 8., 8., 8.))?;
        compare(index.query_aabb(edge), &[0, 7]);
        compare(index.query_aabb(root), &[0, 7, u64::MAX]);
    }
    Ok(())
}

/// Exercises failed mutations through the shared mutable-index contract.
fn check_rejections<B: Copy + PartialEq + std::fmt::Debug>(
    index: &mut dyn MutableSpatialIndex<B>,
    id: u64,
    next: B,
    occupied: bool,
) {
    assert_eq!(index.update(999, next), Err(SpatialError::MissingId));
    assert_eq!(index.remove(999), Err(SpatialError::MissingId));
    if occupied {
        assert_eq!(index.insert(id, next), Err(SpatialError::DuplicateId));
    }
}

/// Applies a mutation to each index and the live-object reference table.
fn apply_step<B: Copy + PartialEq + std::fmt::Debug>(
    indexes: [&mut dyn MutableSpatialIndex<B>; 4],
    live: &mut std::collections::BTreeMap<u64, B>,
    step: u64,
    id: u64,
    next: B,
) -> Result<(), SpatialError> {
    match step {
        0..64 => {
            for index in indexes {
                index.insert(id, next)?;
            }
            assert_eq!(live.insert(id, next), None);
        }
        64..128 => {
            for index in indexes {
                index.update(id, next)?;
            }
            assert!(live.insert(id, next).is_some());
        }
        128..192 => {
            let old = live.remove(&id).unwrap();
            for index in indexes {
                assert_eq!(index.remove(id)?, old);
            }
        }
        _ => assert!(live.is_empty()),
    }
    Ok(())
}

macro_rules! replay {
    ($name:ident, $d:literal, $p:ident, $b:ident, $region:ident, $bsp:expr) => {
        /// Runs the same sequence of mutation and query checks for the selected dimension.
        #[test]
        fn $name() -> Result<(), SpatialError> {
            let point = |x| $p::from_array([x; $d]);
            let bounds = |x, y| $b::try_new(point(x), point(y)).unwrap();
            let root = bounds(-1e35, 1e35);
            let mut region = $region::try_new(root, 3, 7)?;
            let mut hash = SpatialHash::<$d>::try_new(point(-1.), 1.)?;
            let mut dynamic = DynamicAabbTree::<$d>::try_new(0.75)?;
            let mut rtree = RTree::<$d>::new();
            let mut live = std::collections::BTreeMap::new();
            for step in 0..=192_u64 {
                let id = (step * 29) % 64;
                let x = ((step * 17) % 47) as f32 - 23.;
                let next = match step % 17 {
                    0 => bounds(1e30, 1e30),
                    1 => bounds(-1e20, 1e20),
                    2 => bounds(-2_f32.powi(-60), 0.),
                    _ => bounds(x, x + (step % 5) as f32),
                };
                let expected_state = (live.len(), live.is_empty(), live.get(&id).copied());
                for state in [
                    (region.len(), region.is_empty(), region.bounds(id)),
                    (hash.len(), hash.is_empty(), hash.bounds(id)),
                    (dynamic.len(), dynamic.is_empty(), dynamic.bounds(id)),
                    (rtree.len(), rtree.is_empty(), rtree.bounds(id)),
                ] {
                    assert_eq!(state, expected_state);
                }
                let indexes: [&mut dyn MutableSpatialIndex<$b>; 4] =
                    [&mut region, &mut hash, &mut dynamic, &mut rtree];
                for index in indexes {
                    check_rejections(index, id, next, live.contains_key(&id));
                }
                for actual in [
                    region.bounds(id),
                    hash.bounds(id),
                    dynamic.bounds(id),
                    rtree.bounds(id),
                ] {
                    assert_eq!(actual, expected_state.2);
                }
                if step % 8 == 0 || step == 63 || step == 127 {
                    let entries: Vec<_> = live.iter().map(|(&id, &b)| (id, b)).collect();
                    let bvh = Bvh::<$d>::try_new(&entries)?;
                    let centers: Vec<_> = entries.iter().map(|&(id, b)| (id, b.min())).collect();
                    let kd = KdTree::<$d>::try_new(&centers)?;
                    let mut pairs = Vec::new();
                    for (i, &(u, a)) in entries.iter().enumerate() {
                        for &(v, b) in &entries[i + 1..] {
                            if a.intersects(b) {
                                pairs.push((u, v));
                            }
                        }
                    }
                    let mut found = dynamic.overlapping_pairs();
                    found.sort_unstable();
                    assert_eq!(found, pairs);
                    for query in [
                        root,
                        next,
                        bounds(0., 0.),
                        bounds(-1., 1.),
                        bounds(1e30, 1e30),
                        bounds(2., 2.),
                    ] {
                        let expected: Vec<_> = entries
                            .iter()
                            .filter(|(_, b)| b.intersects(query))
                            .map(|&(id, _)| id)
                            .collect();
                        let indexes: [&dyn AabbQuery<$b>; 5] =
                            [&region, &hash, &dynamic, &rtree, &bvh];
                        for index in indexes {
                            compare_query(index, query, &expected);
                        }
                        ($bsp)(&entries, query, &expected)?;
                        let center = query.min();
                        let distance = |p: $p| {
                            center
                                .to_array()
                                .into_iter()
                                .zip(p.to_array())
                                .map(|(x, y)| (f64::from(x) - f64::from(y)).powi(2))
                                .sum::<f64>()
                        };
                        let mut nearest: Vec<_> =
                            centers.iter().map(|&(id, p)| (distance(p), id)).collect();
                        nearest.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                        assert_eq!(kd.nearest(center)?, nearest.first().map(|p| p.1));
                        assert!(
                            kd.k_nearest(center, 7)?
                                .into_iter()
                                .eq(nearest.iter().take(7).map(|p| p.1))
                        );
                        for radius in [0_f32, 2., 1e31] {
                            let r2 = f64::from(radius).powi(2);
                            let boxes: Vec<_> = entries
                                .iter()
                                .filter(|(_, b)| distance(b.closest_point(center)) <= r2)
                                .map(|p| p.0)
                                .collect();
                            compare(hash.within_radius(center, radius)?, &boxes);
                            let points: Vec<_> = centers
                                .iter()
                                .filter(|(_, p)| distance(*p) <= r2)
                                .map(|p| p.0)
                                .collect();
                            compare(kd.within_radius(center, radius)?, &points);
                        }
                    }
                }
                if (64..128).contains(&step) {
                    assert_eq!(
                        region.update(id, bounds(f32::MAX, f32::MAX)),
                        Err(SpatialError::OutOfDomain)
                    );
                    assert_eq!(region.bounds(id), Some(live[&id]));
                }
                apply_step(
                    [&mut region, &mut hash, &mut dynamic, &mut rtree],
                    &mut live,
                    step,
                    id,
                    next,
                )?;
            }
            Ok(())
        }
    };
}

replay!(
    compare_planar_indexes,
    2,
    Point2,
    Aabb2,
    QuadTree,
    |_: &[(u64, Aabb2)], _: Aabb2, _: &[u64]| Ok::<_, SpatialError>(())
);
replay!(
    compare_spatial_indexes,
    3,
    Point3,
    Aabb3,
    Octree,
    |entries: &[(u64, Aabb3)], query: Aabb3, expected: &[u64]| {
        let bsp = BspTree::try_new(entries, &[BspNode::Leaf(10)])?;
        compare(vonk_spatial::AabbQuery::query_aabb(&bsp, query), expected);
        Ok::<_, SpatialError>(())
    }
);
