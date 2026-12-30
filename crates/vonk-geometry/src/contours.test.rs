//! Exhaustive corner masks check crossed edges and reversed winding.
//! Neighboring cells must agree on shared faces, including samples exactly on
//! the level set.

use vonk_geometry::GeometryError;

#[test]
fn eight_sample_ramp_crosses_halfway_between_columns() {
    use vonk_geometry::{marching_cubes, marching_squares};
    let samples: Vec<_> = (0..512).map(|i| (i % 8) as f32).collect();
    let lines = marching_squares(&samples[..64], [8, 8], 3.5).unwrap();
    assert_eq!(lines.len(), 7);
    let mut starts = Vec::new();
    for line in lines {
        assert_eq!((line.start().x, line.end().x), (3.5, 3.5));
        assert_eq!(line.length(), 1.);
        starts.push(line.start().y.min(line.end().y));
    }
    starts.sort_by(f32::total_cmp);
    assert_eq!(starts, [0., 1., 2., 3., 4., 5., 6.]);
    let mesh = marching_cubes(&samples, [8; 3], 3.5).unwrap().unwrap();
    assert_eq!(mesh.vertices().len(), 64);
    assert_eq!(mesh.indices().len(), 98);
    assert!(mesh.vertices().iter().all(|v| v.x == 3.5));
    assert_eq!(mesh.area(), 49.);
    for i in 0..98 {
        assert_eq!(mesh.triangle(i).unwrap().normal(), -vonk_math::Vector3::X);
    }
}
use vonk_math::Scalar;

const TOLERANCE: Scalar = 1e-6;

mod cubes {
    use super::*;
    use std::collections::{HashMap, HashSet};
    use vonk_geometry::{TriangleMesh, marching_cubes};
    use vonk_math::{Point3, Vector3};

    /// Extracts a triangle surface from the supplied scalar samples for mesh checks.
    fn surface(samples: &[Scalar], size: [usize; 3]) -> TriangleMesh {
        marching_cubes(samples, size, 0.).unwrap().unwrap()
    }

    /// Checks indexed triangles and edge incidences, optionally requiring a closed mesh.
    fn check_mesh(mesh: &TriangleMesh, size: [usize; 3], closed: bool) -> usize {
        let mut edges = HashMap::<_, Vec<_>>::new();
        let mut triangles = HashSet::new();
        let mut used = HashSet::new();
        for (i, &[a, b, c]) in mesh.indices().iter().enumerate() {
            let mut face = [a, b, c];
            face.sort_unstable();
            assert!(triangles.insert(face));
            assert!(mesh.triangle(i).unwrap().area() > 0.);
            used.extend(face);
            for (p, q) in [(a, b), (b, c), (c, a)] {
                edges.entry([p.min(q), p.max(q)]).or_default().push(p < q);
            }
        }
        assert_eq!(used.len(), mesh.vertices().len());
        for (&[a, b], signs) in &edges {
            if !closed && signs.len() == 1 {
                let [p, q] = [a, b].map(|i| mesh.vertices()[i].to_array());
                assert!(
                    (0..3).any(|axis| p[axis] == q[axis]
                        && (p[axis] == 0. || p[axis] == (size[axis] - 1) as Scalar)),
                    "open edge: {p:?} {q:?}"
                );
            } else {
                assert_eq!(signs.len(), 2, "{mesh:?}");
                assert_ne!(signs[0], signs[1]);
            }
        }
        edges.len()
    }

    /// Enumerates binary corner masks and compares winding after sign reversal.
    #[test]
    fn all_masks_cover_crossed_edges_and_reverse_winding() {
        for mask in 0..256 {
            for weights in [[1.; 8], [2., 3., 5., 7., 11., 13., 17., 19.]] {
                let values: [Scalar; 8] = std::array::from_fn(|i| {
                    if mask & (1 << i) == 0 {
                        -weights[i]
                    } else {
                        weights[i]
                    }
                });
                let mesh = marching_cubes(&values, [2; 3], 0.).unwrap();
                if mask == 0 || mask == 255 {
                    assert_eq!(mesh, None);
                    continue;
                }
                let mesh = mesh.unwrap();
                check_mesh(&mesh, [2; 3], false);
                for i in 0..8 {
                    for axis in 0..3 {
                        let j = i | (1 << axis);
                        if values[i].is_sign_positive() == values[j].is_sign_positive() {
                            continue;
                        }
                        let mut p = std::array::from_fn(|k| ((i >> k) & 1) as Scalar);
                        p[axis] = values[i] / (values[i] - values[j]);
                        let p = Point3::from_array(p);
                        assert_eq!(
                            mesh.vertices()
                                .iter()
                                .filter(|v| v.distance(p) < TOLERANCE)
                                .count(),
                            1
                        );
                    }
                }
                let inverse = surface(&values.map(|s| -s), [2; 3]);
                assert_eq!(mesh.indices().len(), inverse.indices().len(), "mask {mask}");
                for i in 0..mesh.indices().len() {
                    let t = mesh.triangle(i).unwrap();
                    let other = (0..inverse.indices().len())
                        .map(|j| inverse.triangle(j).unwrap())
                        .find(|other| other.vertices().iter().all(|v| t.vertices().contains(v)))
                        .unwrap();
                    assert!(t.normal().abs_diff_eq(-other.normal(), TOLERANCE));
                }
            }
        }
    }

    /// Varies corner magnitudes without changing their signs to distinguish interior tunnel connectivity.
    #[test]
    fn opposite_corner_tunnel_depends_on_trilinear_saddle() {
        for (a, chi) in [(2., 2), (3., 2), (4., 0)] {
            for corner in 0..4 {
                for sign in [1., -1.] {
                    let mut samples = [-sign; 8];
                    samples[corner] = sign * a;
                    samples[7 - corner] = sign * a;
                    let mesh = surface(&samples, [2; 3]);
                    let edges = check_mesh(&mesh, [2; 3], false);
                    assert_eq!(
                        mesh.vertices().len() + mesh.indices().len(),
                        edges + chi,
                        "{samples:?}"
                    );
                    let other = surface(&samples.map(|v| -v), [2; 3]);
                    for i in 0..mesh.indices().len() {
                        let tri = mesh.triangle(i).unwrap();
                        assert!((0..other.indices().len()).any(|j| {
                            other
                                .triangle(j)
                                .unwrap()
                                .vertices()
                                .iter()
                                .all(|v| tri.vertices().contains(v))
                        }));
                    }
                }
            }
        }
    }

    /// Includes exact-threshold samples so coincident crossings must reuse a vertex.
    #[test]
    fn all_ternary_masks_merge_exact_crossings() {
        for mask in 0..3_usize.pow(8) {
            let mut k = mask;
            let values: [_; 8] = std::array::from_fn(|_| {
                let v = (k % 3) as Scalar - 1.;
                k /= 3;
                v
            });
            let mesh =
                marching_cubes(&values, [2; 3], 0.).unwrap_or_else(|e| panic!("{e:?} {values:?}"));
            if let Some(mesh) = mesh {
                check_mesh(&mesh, [2; 3], false);
            }
        }
    }

    /// Counts paired edges across neighboring cells with differing interpolation magnitudes.
    #[test]
    fn neighboring_cells_with_varied_magnitudes_have_paired_interior_edges() {
        let mut state = 753_u32;
        for _ in 0..80 {
            let values: [_; 125] = std::array::from_fn(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 24) as Scalar - 127.5
            });
            let mesh = surface(&values, [5; 3]);
            check_mesh(&mesh, [5; 3], false);
        }
    }

    /// Exercises the same shared-face ambiguity with each spatial axis as the normal.
    #[test]
    fn neighbors_share_ambiguous_faces_on_every_axis() {
        for axis in 0..3 {
            let mut size = [2; 3];
            size[axis] = 3;
            for (a, b) in [(1., 1.), (1., 2.), (2., 1.)] {
                let mut samples = [-3.; 12];
                for (i, v) in samples.iter_mut().enumerate() {
                    let p = [i % size[0], i / size[0] % size[1], i / (size[0] * size[1])];
                    if p[axis] == 1 {
                        *v = if p[(axis + 1) % 3] == p[(axis + 2) % 3] {
                            a
                        } else {
                            -b
                        };
                    } else if p[axis] == 2 {
                        *v = 3.;
                    }
                }
                let mesh = surface(&samples, size);
                check_mesh(&mesh, size, false);
                assert_eq!(
                    mesh.vertices()
                        .iter()
                        .filter(|p| p.to_array()[axis] == 1.)
                        .count(),
                    4
                );
            }
        }
    }

    /// Checks that neighboring tunnel surfaces share only the arcs selected on the face.
    #[test]
    fn adjacent_tunnels_leave_only_decided_arcs_on_the_shared_face() {
        // Both end slices and the middle slice have AC < BD. The interior
        // maximum at about a quarter of the cell depth has AC > BD.
        let samples = [3., -1., -1., 0.01, 0.97, -1., -1., 0.97, 3., -1., -1., 0.01];
        let mesh = surface(&samples, [2, 2, 3]);
        let edges = check_mesh(&mesh, [2, 2, 3], false);
        assert_eq!(mesh.vertices().len() + mesh.indices().len() + 2, edges);
        let mut arcs = 0;
        for &[a, b, c] in mesh.indices() {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if mesh.vertices()[p].z == 1. && mesh.vertices()[q].z == 1. {
                    arcs += 1;
                }
            }
        }
        assert_eq!(arcs, 4);
    }

    /// Uses a planar scalar ramp to check shared vertices and orientation.
    #[test]
    fn plane_shares_vertices_and_faces_decreasing_values() {
        for iso in [0.25, 1.] {
            let samples: [_; 12] = std::array::from_fn(|i| (i % 3) as Scalar);
            let mesh = marching_cubes(&samples, [3, 2, 2], iso).unwrap().unwrap();
            assert_eq!(mesh.vertices().len(), 4);
            assert_eq!(mesh.indices().len(), 2);
            assert!(mesh.vertices().iter().all(|p| p.x == iso));
            for i in 0..2 {
                assert_eq!(mesh.triangle(i).unwrap().normal(), -Vector3::X);
            }
            assert_eq!(mesh.area(), 1.);
        }
    }

    /// Exercises coincident isovalue faces so adjacent cells cannot emit them twice.
    #[test]
    fn threshold_contacts_and_duplicate_shared_face() {
        for values in [
            [0.; 8],
            [0., -1., -1., -1., -1., -1., -1., -1.],
            [0., 0., -1., -1., -1., -1., -1., -1.],
        ] {
            assert_eq!(marching_cubes(&values, [2; 3], 0.), Ok(None));
        }
        for axis in 0..3 {
            let mut size = [2; 3];
            size[axis] = 3;
            let stride = size[..axis].iter().product::<usize>();
            let values: [_; 12] =
                std::array::from_fn(|i| if i / stride % 3 == 1 { 0. } else { -1. });
            let mesh = surface(&values, size);
            assert_eq!(mesh.vertices().len(), 4);
            assert_eq!(mesh.indices().len(), 2);
            assert_eq!(mesh.area(), 1.);
            check_mesh(&mesh, size, false);
        }
    }

    /// Checks sphere orientation and requires every mesh edge to have opposite incidences.
    #[test]
    fn sampled_sphere_is_closed_and_outward() {
        for radius_squared in [4., 5.5] {
            let values: [_; 343] = std::array::from_fn(|i| {
                radius_squared
                    - [i % 7, i / 7 % 7, i / 49]
                        .map(|n| (n as Scalar - 3.).powi(2))
                        .iter()
                        .sum::<Scalar>()
            });
            let mesh = surface(&values, [7; 3]);
            let edges = check_mesh(&mesh, [7; 3], true);
            assert_eq!(mesh.vertices().len() + mesh.indices().len(), edges + 2);
            for i in 0..mesh.indices().len() {
                let face = mesh.triangle(i).unwrap();
                assert!(
                    face.normal()
                        .dot(face.vertices()[0] - Point3::new(3., 3., 3.))
                        > 0.
                );
            }
        }
    }

    /// Separates invalid lattice inputs from failures representing extracted faces.
    #[test]
    fn rejects_bad_lattices_and_collapsed_faces() {
        for (size, iso) in [([1, 2, 4], 0.), ([2, 2, 3], 0.), ([2; 3], Scalar::NAN)] {
            assert_eq!(
                marching_cubes(&[0.; 8], size, iso),
                Err(GeometryError::InvalidInput)
            );
        }
        assert_eq!(
            marching_cubes(&[Scalar::INFINITY; 8], [2; 3], 0.),
            Err(GeometryError::InvalidInput)
        );
        assert_eq!(
            marching_cubes(&[], [2, usize::MAX, 2], 0.),
            Err(GeometryError::SizeOverflow)
        );
        let mut values = [-1.; 8];
        values[7] = 1e-20;
        assert_eq!(
            marching_cubes(&values, [2; 3], 0.),
            Err(GeometryError::Unrepresentable)
        );
    }
}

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
