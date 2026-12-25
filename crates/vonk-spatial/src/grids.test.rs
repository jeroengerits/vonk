//! Unequal dimensions reveal stride errors. Positions on translated cell faces
//! and large integer keys check boundary ownership independently of iteration
//! order.

use vonk_math::Point2;
use vonk_spatial::{Grid2, SparseGrid, SpatialError::*};

#[derive(Debug, PartialEq)]
struct Owned(i32);

mod grid2 {
    use super::*;
    type Sparse = SparseGrid<Owned, 2>;

    /// Changes individual cells to detect row stride aliasing.
    #[test]
    fn storage_order_and_mutation_use_x_first_strides() {
        let mut grid =
            Grid2::try_new([3, 2], Point2::ORIGIN, 1., (0..6).map(Owned).collect()).unwrap();
        assert!(grid.iter().map(|value| value.0).eq(0..6));
        assert_eq!(grid.get([1, 1]), Ok(&Owned(4)));
        grid.get_mut([1, 1]).unwrap().0 = -1;
        assert_eq!(grid.iter().nth(4), Some(&Owned(-1)));
        assert_eq!(grid.get([3, 0]), Err(OutOfDomain));
        assert_eq!(grid.get_mut([usize::MAX; 2]), Err(OutOfDomain));
    }

    /// Distinguishes inconsistent backing storage from an unsupported grid size.
    #[test]
    fn construction_checks_size_and_buffer_length() {
        let make = |size, n| Grid2::try_new(size, Point2::ORIGIN, 1., vec![0; n]);
        assert_eq!(make([0; 2], 0).unwrap_err(), InvalidInput);
        assert_eq!(make([usize::MAX; 2], 0).unwrap_err(), SizeOverflow);
        assert_eq!(make([3, 2], 6 - 1).unwrap_err(), InvalidInput);
        assert_eq!(make([3, 2], 6 + 1).unwrap_err(), InvalidInput);
    }

    /// Exercises invalid nonfinite lattice parameters and nonpositive widths.
    #[test]
    fn finite_origin_and_positive_finite_width_are_required() {
        for width in [0., -1., f32::NAN, f32::INFINITY] {
            assert_eq!(
                Grid2::try_new([1; 2], Point2::ORIGIN, width, vec![0]).unwrap_err(),
                InvalidInput
            );
            assert_eq!(
                Sparse::try_new(Point2::ORIGIN, width).unwrap_err(),
                InvalidInput
            );
        }
        for x in [f32::NEG_INFINITY, f32::NAN] {
            let bad = Point2::from_array([x; 2]);
            assert_eq!(
                Grid2::try_new([1; 2], bad, 1., vec![0]).unwrap_err(),
                InvalidInput
            );
            assert_eq!(Sparse::try_new(bad, 1.).unwrap_err(), InvalidInput);
            assert_eq!(
                Sparse::try_new(Point2::ORIGIN, 1.).unwrap().cell(bad),
                Err(InvalidInput)
            );
            assert_eq!(
                Grid2::try_new([1; 2], Point2::ORIGIN, 1., vec![0])
                    .unwrap()
                    .cell(bad),
                Err(InvalidInput)
            );
        }
    }

    /// Queries both sides of translated cell faces to check unique ownership.
    #[test]
    fn translated_faces_are_lower_inclusive_and_upper_exclusive() {
        let p = |x| Point2::from_array([x; 2]);
        let dense = Grid2::try_new([2; 2], p(-1.), 1., vec![0; 4]).unwrap();
        let sparse = Sparse::try_new(p(-1.), 1.).unwrap();
        for (x, expected) in [
            (-1.0_f32.next_up(), -1),
            (-1., 0),
            (-2.0_f32.powi(-60), 0),
            (0., 1),
            (0.0_f32.next_up(), 1),
            (1.0_f32.next_down(), 1),
            (1., 2),
        ] {
            assert_eq!(sparse.cell(p(x)), Ok([expected; 2]));
            let bounded = match expected {
                0 => Ok([0; 2]),
                1 => Ok([1; 2]),
                _ => Err(OutOfDomain),
            };
            assert_eq!(dense.cell(p(x)), bounded);
        }
        let shifted = Sparse::try_new(p(2.), 0.5).unwrap();
        assert_eq!(shifted.cell(p(1.0_f32.next_down())), Ok([-3; 2]));
        assert_eq!(shifted.cell(p(1.)), Ok([-2; 2]));
    }

    /// Exercises signed index limits with coordinates whose face assignment requires rounding correction.
    #[test]
    fn signed_conversion_checks_limits_after_face_correction() {
        let p = |x| Point2::from_array([x; 2]);
        let limit = 2.0_f32.powi(31);
        let sparse = Sparse::try_new(p(limit), 1.).unwrap();
        assert_eq!(sparse.cell(p(0.)), Ok([i32::MIN; 2]));
        assert_eq!(sparse.cell(p(-1.0e-20)), Err(OutOfDomain));
        let sparse = Sparse::try_new(p(-limit), 1.).unwrap();
        assert_eq!(sparse.cell(p(-1.0e-20)), Ok([i32::MAX; 2]));
        assert_eq!(sparse.cell(p(0.)), Err(OutOfDomain));
        assert_eq!(sparse.cell(p(f32::MAX)), Err(OutOfDomain));
    }

    /// Checks that looking up missing keys does not allocate entries or alias neighboring cells.
    #[test]
    fn sparse_keys_are_independent_and_reads_do_not_insert() {
        let mut grid = Sparse::try_new(Point2::ORIGIN, 1.).unwrap();
        let a = [-5_000_000; 2];
        let mut b = a;
        b[1] = 5_000_000;
        assert_eq!(grid.get(a), None);
        assert_eq!(grid.get_mut(b), None);
        assert_eq!(grid.iter().count(), 0);
        assert_eq!(grid.insert(a, Owned(1)), None);
        assert_eq!(grid.insert(b, Owned(2)), None);
        grid.get_mut(a).unwrap().0 += 3;
        assert_eq!(grid.insert(a, Owned(3)), Some(Owned(4)));
        let mut cells: Vec<_> = grid.iter().map(|(key, value)| (key, value.0)).collect();
        cells.sort_unstable();
        assert_eq!(cells, [(a, 3), (b, 2)]);
        assert_eq!(grid.remove(a), Some(Owned(3)));
        assert_eq!(grid.remove(a), None);
        assert_eq!(grid.get(b), Some(&Owned(2)));
    }
}

/// Uses a dense index beyond exact double-precision integer representation.
#[cfg(target_pointer_width = "64")]
#[test]
fn dense_keys_can_exceed_exact_f64_integer_range() {
    let grid = Grid2::try_new(
        [usize::MAX, 1],
        Point2::new(1., 0.),
        1.,
        vec![(); usize::MAX],
    )
    .unwrap();
    assert_eq!(
        grid.cell(Point2::new(2.0_f32.powi(63), 0.)),
        Ok([(1 << 63) - 1, 0])
    );
    assert_eq!(
        grid.cell(Point2::new(2.0_f32.powi(64), 0.)),
        Err(OutOfDomain)
    );
}
