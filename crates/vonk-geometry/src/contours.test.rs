//! Exhaustive corner masks check crossed edges and reversed winding.
//! Neighboring cells must agree on shared edges, including samples exactly on
//! the level set.

use vonk_geometry::GeometryError;
use vonk_math::Scalar;

const TOLERANCE: Scalar = 1e-6;

mod squares {
    use super::*;
    use vonk_geometry::marching_squares;
    use vonk_math::Point2;

    /// Returns crossing pairs for one square so ambiguous face connectivity can be compared.
    fn pairs(samples: [Scalar; 4]) -> Vec<[usize; 2]> {
        let edge = |p: Point2| {
            [p.y == 0., p.x == 1., p.y == 1., p.x == 0.]
                .iter()
                .position(|&on| on)
                .unwrap()
        };
        let mut pairs: Vec<_> = marching_squares(&samples, [2; 2], 0.)
            .unwrap()
            .iter()
            .map(|s| {
                let mut pair = [edge(s.start()), edge(s.end())];
                pair.sort_unstable();
                pair
            })
            .collect();
        pairs.sort_unstable();
        pairs
    }

    /// Enumerates each planar sign pattern and its complement.
    #[test]
    fn all_masks_and_complements() {
        let expected: [&[_]; 8] = [
            &[],
            &[[0, 3]],
            &[[0, 1]],
            &[[1, 3]],
            &[[2, 3]],
            &[[0, 2]],
            &[[0, 1], [2, 3]],
            &[[1, 2]],
        ];
        for (mask, &edges) in expected.iter().enumerate() {
            let values = std::array::from_fn(|i| if mask & (1 << i) == 0 { -1. } else { 1. });
            assert_eq!(pairs(values), edges, "mask {mask}");
            assert_eq!(pairs(values.map(|s| -s)), edges, "mask {}", 15 - mask);
        }
    }

    /// Checks both signs of the saddle determinant and the deterministic exact tie.
    #[test]
    fn saddle_uses_bilinear_determinant_and_fixed_diagonal_on_ties() {
        assert_eq!(pairs([1., -3., -3., 6.]), [[0, 3], [1, 2]]);
        assert_eq!(pairs([3., -1., -6., 3.]), [[0, 1], [2, 3]]);
        assert_eq!(pairs([-2., 1., 6., -3.]), [[0, 1], [2, 3]]);
    }

    /// Uses a scalar ramp to check output order, interpolation and endpoint reuse.
    #[test]
    fn ramp_interpolates_in_cell_order_and_reuses_endpoints() {
        let samples = [0., 3., 0., 3., 0., 3.];
        let segments = marching_squares(&samples, [2, 3], 1.).unwrap();
        assert_eq!(segments.len(), 2);
        for (y, s) in segments.iter().enumerate() {
            for p in [s.start(), s.end()] {
                assert!((p.x - 1. / 3.).abs() < TOLERANCE);
            }
            assert_eq!(s.start().y.min(s.end().y), y as Scalar);
            assert_eq!(s.start().y.max(s.end().y), y as Scalar + 1.);
        }
        assert_eq!(segments[0].start(), segments[1].end());
        assert_eq!(marching_squares(&samples, [2, 3], 1.).unwrap(), segments);
    }

    /// Counts distinct edges and vertex incidences around a single enclosed peak.
    #[test]
    fn interior_peak_has_four_unique_edges_and_no_loose_ends() {
        let mut samples = [-1.; 9];
        samples[4] = 1.;
        let segments = marching_squares(&samples, [3; 2], 0.).unwrap();
        assert_eq!(segments.len(), 4);
        for s in &segments {
            assert_eq!(s.start().distance(Point2::new(1., 1.)), 0.5);
            assert_eq!(segments.iter().filter(|t| t.end() == s.start()).count(), 1);
            assert!(
                !segments
                    .iter()
                    .any(|t| t.end() == s.start() && t.start() == s.end())
            );
        }
    }

    /// Distinguishes a shared exact endpoint from distinct crossings lost to rounding.
    #[test]
    fn exact_endpoints_merge_and_rounding_loss_is_reported() {
        for samples in [[0.; 4], [0., -1., -1., -1.], [1.; 4]] {
            assert!(marching_squares(&samples, [2; 2], 0.).unwrap().is_empty());
        }
        let s = marching_squares(&[-1., 0., -1., -1., 0., -1.], [3, 2], 0.).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].start().x, 1.);
        assert_eq!(s[0].end().x, 1.);
        assert_eq!(s[0].start().distance(s[0].end()), 1.);
        assert_eq!(
            marching_squares(&[-1., -1., -1., 1e-20], [2; 2], 0.),
            Err(GeometryError::Unrepresentable)
        );
    }

    /// Checks validation independently of whether valid samples would yield any contour.
    #[test]
    fn rejects_invalid_lattices() {
        for (samples, size, iso) in [
            (&[0.; 4][..], [1, 4], 0.),
            (&[0.; 4], [2, 3], 0.),
            (&[Scalar::NAN; 4], [2; 2], 0.),
            (&[0.; 4], [2; 2], Scalar::INFINITY),
        ] {
            assert_eq!(
                marching_squares(samples, size, iso),
                Err(GeometryError::InvalidInput)
            );
        }
        assert_eq!(
            marching_squares(&[], [usize::MAX, 2], 0.),
            Err(GeometryError::SizeOverflow)
        );
    }
}
