//! A stored zero, an empty voxel and an invalid coordinate have distinct
//! outcomes. Non-cubic grids expose accidental aliasing between rows and
//! layers.

use vonk_spatial::{SparseVoxelOctree, SpatialError::*, VoxelGrid};

#[derive(Debug, PartialEq)]
struct Owned(i32);

macro_rules! voxel_tests {
    ($module:ident, $new:expr) => {
        mod $module {
            use super::*;

            /// Checks the same region before insertion, after replacement and after removal.
            #[test]
            fn region_visits_track_insertions_and_removals() {
                let mut grid = $new.unwrap();
                for (value, limit, expected) in
                    [(None, 4, 0), (Some(7), 4, 7), (Some(3), 0, 0), (None, 4, 0)]
                {
                    if let Some(v) = value {
                        grid.set([1; 3], Owned(v)).unwrap();
                    } else {
                        grid.clear([1; 3]).unwrap();
                    }
                    let mut sum = 0;
                    grid.visit([0; 3], [limit; 3], |_, v| sum += v.0).unwrap();
                    assert_eq!(sum, expected);
                }
            }

            /// Separates an occupied zero from absence and from a coordinate outside the grid.
            #[test]
            fn distinguishes_empty_stored_zero_and_out_of_domain() {
                let mut grid = $new.unwrap();
                let last = [3; 3];
                assert_eq!(grid.get(last), Ok(None));
                assert_eq!(grid.set(last, Owned(0)), Ok(None));
                assert_eq!(grid.get(last), Ok(Some(&Owned(0))));
                for bad in [[4, 0, 0], [0, 4, 0], [0, 0, 4], [usize::MAX; 3]] {
                    assert_eq!(grid.get(bad), Err(OutOfDomain));
                    assert_eq!(grid.set(bad, Owned(3)), Err(OutOfDomain));
                    assert_eq!(grid.clear(bad), Err(OutOfDomain));
                }
                assert_eq!(grid.set(last, Owned(5)), Ok(Some(Owned(0))));
                assert_eq!(grid.clear(last), Ok(Some(Owned(5))));
                assert_eq!(grid.clear(last), Ok(None));
                assert_eq!(grid.get(last), Ok(None));
            }

            /// Collects only occupied coordinates owned by the half-open query region.
            #[test]
            fn visits_only_occupied_values_in_half_open_ranges() {
                let mut grid = $new.unwrap();
                for (n, cell) in [[0; 3], [1; 3], [2, 1, 1], [1, 2, 1], [1, 1, 2], [3; 3]]
                    .into_iter()
                    .enumerate()
                {
                    grid.set(cell, Owned(i32::try_from(n).unwrap())).unwrap();
                }
                let mut found = Vec::new();
                grid.visit([1; 3], [2; 3], |cell, value| found.push((cell, value)))
                    .unwrap();
                assert_eq!(found, [([1; 3], &Owned(1))]);
                grid.visit([3; 3], [4; 3], |cell, value| found.push((cell, value)))
                    .unwrap();
                assert_eq!(found[1], ([3; 3], &Owned(5)));
                grid.visit([0; 3], [0, 4, 4], |_, _| panic!()).unwrap();
                grid.visit([4; 3], [4; 3], |_, _| panic!()).unwrap();
                assert_eq!(
                    grid.visit([0, 2, 0], [4, 1, 4], |_, _| panic!()),
                    Err(InvalidInput)
                );
                assert_eq!(
                    grid.visit([0; 3], [4, 4, 5], |_, _| panic!()),
                    Err(OutOfDomain)
                );
                assert_eq!(
                    grid.visit([5; 3], [5; 3], |_, _| panic!()),
                    Err(OutOfDomain)
                );
            }
        }
    };
}
voxel_tests!(dense, VoxelGrid::<Owned>::try_new([4; 3]));
voxel_tests!(sparse, SparseVoxelOctree::<Owned>::try_new(2));

/// Exercises zero dimensions and unaddressable dense allocation sizes.
#[test]
fn dense_dimensions_and_allocation_size_are_checked() {
    for (size, error) in [
        ([1, 0, 1], InvalidInput),
        ([usize::MAX, 2, 1], SizeOverflow),
        ([usize::MAX, 1, 1], SizeOverflow),
    ] {
        assert_eq!(VoxelGrid::<Owned>::try_new(size).unwrap_err(), error);
    }
}

/// Distinguishes row and layer strides in a rectangular grid.
#[test]
fn dense_non_cubic_rows_and_layers_do_not_alias() {
    let mut grid = VoxelGrid::try_new([2, 3, 4]).unwrap();
    let mut expected = Vec::new();
    for (cell, value) in [
        ([1, 0, 0], 0),
        ([0, 1, 0], 1),
        ([0, 0, 1], 2),
        ([1, 2, 3], 3),
    ] {
        assert_eq!(grid.set(cell, value), Ok(None));
        expected.push((cell, value));
    }
    let mut actual = Vec::new();
    grid.visit([0; 3], [2, 3, 4], |cell, &value| actual.push((cell, value)))
        .unwrap();
    assert_eq!(actual, expected);
}

/// Exercises root-level transitions for an octree of unit side length.
#[test]
fn a_single_voxel_can_be_replaced_and_reinserted_at_the_root() {
    let mut tree = SparseVoxelOctree::try_new(0).unwrap();
    assert_eq!(tree.get([1, 0, 0]), Err(OutOfDomain));
    for i in 0..4 {
        assert_eq!(tree.set([0; 3], Owned(i)), Ok(None));
        assert_eq!(tree.set([0; 3], Owned(5)), Ok(Some(Owned(i))));
        let mut found = Vec::new();
        tree.visit([0; 3], [1; 3], |p, value| found.push((p, value)))
            .unwrap();
        assert_eq!(found, [([0; 3], &Owned(5))]);
        assert_eq!(tree.clear([0; 3]), Ok(Some(Owned(5))));
        tree.visit([0; 3], [1; 3], |_, _| panic!()).unwrap();
    }
}

/// Removes one deep voxel without removing its occupied sibling.
#[test]
fn largest_cube_keeps_neighbors_when_clearing_a_shared_path() {
    for depth in [usize::BITS, u32::MAX] {
        assert_eq!(
            SparseVoxelOctree::<Owned>::try_new(depth).unwrap_err(),
            SizeOverflow
        );
    }
    let depth = usize::BITS - 1;
    let end = 1usize << depth;
    let last = [end - 1; 3];
    let neighbor = [end - 1, end - 2, end - 1];
    let mut tree = SparseVoxelOctree::try_new(depth).unwrap();
    tree.set([0; 3], 1).unwrap();
    tree.set(last, 2).unwrap();
    tree.set(neighbor, 3).unwrap();
    assert_eq!(tree.clear(last), Ok(Some(2)));
    assert_eq!(tree.get(neighbor), Ok(Some(&3)));
    assert_eq!(tree.get([0; 3]), Ok(Some(&1)));
    let mut found = Vec::new();
    tree.visit([end - 2; 3], [end; 3], |p, &v| found.push((p, v)))
        .unwrap();
    assert_eq!(found, [(neighbor, 3)]);
    tree.clear([0; 3]).unwrap();
    tree.clear(neighbor).unwrap();
    tree.visit([0; 3], [end; 3], |_, _| panic!()).unwrap();
    assert_eq!(tree.set(last, 4), Ok(None));
    assert_eq!(tree.get(last), Ok(Some(&4)));
}

/// Replays sparse edits against dense storage and compares region contents.
#[test]
fn sparse_edits_and_region_results_match_dense_cubes() {
    for depth in 1..=4 {
        let side = 1usize << depth;
        let mut dense = VoxelGrid::try_new([side; 3]).unwrap();
        let mut sparse = SparseVoxelOctree::try_new(depth).unwrap();
        let mut state = 17u32;
        let mut coordinate = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 16) as usize % side
        };
        for i in 0..256 {
            let p = std::array::from_fn(|_| coordinate());
            assert_eq!(sparse.get(p), dense.get(p));
            if i % 3 == 0 {
                assert_eq!(sparse.clear(p), dense.clear(p));
            } else {
                assert_eq!(sparse.set(p, i), dense.set(p, i));
            }
            assert_eq!(sparse.get(p), dense.get(p));
            let min = std::array::from_fn(|_| coordinate());
            let max = min.map(|x| (x + coordinate() + 1).min(side));
            for (lo, hi) in [(min, max), ([0; 3], [side; 3])] {
                let mut expected = Vec::new();
                let mut actual = Vec::new();
                dense
                    .visit(lo, hi, |cell, &value| expected.push((cell, value)))
                    .unwrap();
                sparse
                    .visit(lo, hi, |cell, &value| actual.push((cell, value)))
                    .unwrap();
                expected.sort_unstable();
                actual.sort_unstable();
                assert_eq!(actual, expected);
            }
        }
    }
}
