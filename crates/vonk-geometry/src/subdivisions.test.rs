//! Duplicate sites must preserve the first input index. Boundary insertions and
//! sites on interior edges exercise both ways of splitting a triangulation.

use std::collections::BTreeSet;
use vonk_geometry::{Aabb2, GeometryError, delaunay2, voronoi2};

#[test]
fn five_sites_partition_the_unit_square() {
    let sites = [
        p(0.1, 0.2),
        p(0.8, 0.1),
        p(0.9, 0.8),
        p(0.3, 0.9),
        p(0.5, 0.4),
    ];
    check_delaunay(&sites, &[0, 1, 2, 3]);
    let triangles = delaunay2(&sites).unwrap();
    assert_eq!(triangles.len(), 4);
    assert!(triangles.iter().all(|t| t.contains(&4)));
    let domain = Aabb2::try_new(p(0., 0.), p(1., 1.)).unwrap();
    let cells = voronoi2(&sites, domain).unwrap();
    assert_eq!(cells.len(), sites.len());
    let mut area = 0.;
    for (cell, owner) in cells.into_iter().zip(sites) {
        let cell = cell.unwrap();
        assert!(cell.contains(owner));
        for &vertex in cell.vertices() {
            assert!(domain.contains(vertex));
            for site in sites {
                assert!(vertex.distance(owner) <= vertex.distance(site) + 1e-6);
            }
        }
        area += cell.area();
    }
    assert!((area - 1.).abs() < 1e-6);
}
use vonk_math::Point2;

const TOLERANCE: f64 = 1e-5;

/// Builds a planar site from the specified coordinates.
fn p(x: f32, y: f32) -> Point2 {
    Point2::new(x, y)
}

/// Supplies four cocircular sites for deterministic diagonal tests.
fn square() -> [Point2; 4] {
    [p(0., 0.), p(4., 0.), p(4., 4.), p(0., 4.)]
}

/// Widens coordinates before taking the difference for geometric reference checks.
fn delta(a: Point2, b: Point2) -> [f64; 2] {
    [
        f64::from(a.x) - f64::from(b.x),
        f64::from(a.y) - f64::from(b.y),
    ]
}

/// Checks face winding, boundary incidences and empty-circle conditions for a triangulation.
fn check_delaunay(sites: &[Point2], boundary: &[usize]) {
    let triangles = delaunay2(sites).unwrap();
    let unique: BTreeSet<_> = (0..sites.len())
        .filter(|&i| !sites[..i].contains(&sites[i]))
        .collect();
    assert_eq!(triangles.len(), 2 * unique.len() - 2 - boundary.len());
    assert_eq!(
        triangles.iter().flatten().copied().collect::<BTreeSet<_>>(),
        unique
    );
    let mut unmatched = BTreeSet::new();
    for tri in triangles {
        let [a, b, c] = tri.map(|i| sites[i]);
        let [x, y] = delta(b, a);
        let [u, v] = delta(c, a);
        let twice_area = x * v - y * u;
        assert!(twice_area > 0.);
        let bx = x * x + y * y;
        let cx = u * u + v * v;
        let ox = (v * bx - y * cx) / (2. * twice_area);
        let oy = (x * cx - u * bx) / (2. * twice_area);
        for &q in sites {
            let [s, t] = delta(q, a);
            assert!(s * s + t * t - 2. * (s * ox + t * oy) >= -TOLERANCE);
        }
        for i in 0..3 {
            let (a, b) = (tri[i], tri[(i + 1) % 3]);
            if !unmatched.remove(&(b, a)) {
                assert!(unmatched.insert((a, b)));
            }
        }
    }
    assert_eq!(
        unmatched,
        boundary
            .iter()
            .copied()
            .zip(boundary.iter().copied().cycle().skip(1))
            .collect()
    );
}

/// Checks canonical triangles while preserving the original representative of duplicate sites.
#[test]
fn delaunay_canonicalizes_coordinates_and_preserves_first_duplicate() {
    let [a, b, c, d] = square();
    let mut sites = [a, b, c, d, p(-0., 0.)];
    for _ in 0..sites.len() {
        let faces = delaunay2(&sites).unwrap();
        let first = |q| sites.iter().position(|&s| s == q).unwrap();
        assert_eq!(faces, [[a, b, c].map(first), [a, c, d].map(first)]);
        sites.rotate_left(1);
    }
    let circle = [
        p(5., 0.),
        p(3., 4.),
        p(0., 5.),
        p(-3., 4.),
        p(-5., 0.),
        p(0., -5.),
    ];
    check_delaunay(&circle, &[0, 1, 2, 3, 4, 5]);
    assert!(delaunay2(&circle).unwrap().iter().all(|t| t.contains(&4)));
}

/// Exercises subdivisions where inserting a point requires splitting a shared edge.
#[test]
fn delaunay_splits_boundary_and_interior_edges_and_legalizes_faces() {
    let [a, b, c, d] = square();
    let sites = [
        a,
        b,
        c,
        d,
        p(2., 2.),
        p(0., 1.),
        p(2., 0.),
        p(4., 1.),
        p(2., 4.),
        p(1., 3.),
        p(3., 2.),
        d,
    ];
    check_delaunay(&sites[..4], &[0, 1, 2, 3]);
    check_delaunay(&sites[..5], &[0, 1, 2, 3]);
    check_delaunay(&sites, &[0, 6, 1, 7, 2, 8, 3, 5]);
    check_delaunay(
        &[p(0., 0.), p(1., 1.), p(2., 2. + f32::EPSILON * 2.)],
        &[0, 1, 2],
    );
}

/// Separates invalid coordinates from a valid cloud with no planar triangles.
#[test]
fn delaunay_handles_invalid_and_lower_dimensional_clouds() {
    let line = [p(0., 0.), p(0., 0.), p(1., 1.), p(-2., -2.)];
    for n in 0..=line.len() {
        assert!(delaunay2(&line[..n]).unwrap().is_empty());
    }
    assert_eq!(
        delaunay2(&[p(f32::INFINITY, 0.)]),
        Err(GeometryError::InvalidInput)
    );
}

/// Supplies the finite clipping window used by the cell-area reference calculations.
fn bounds() -> Aabb2 {
    Aabb2::try_new(p(0., 0.), p(4., 4.)).unwrap()
}

/// Returns squared separation in working precision for nearest-site comparisons.
fn distance2(q: [f64; 2], site: Point2) -> f64 {
    (q[0] - f64::from(site.x)).powi(2) + (q[1] - f64::from(site.y)).powi(2)
}

/// Clips against every competing site to obtain an independent reference cell area.
fn all_sites_area(sites: &[Point2], owner: Point2) -> f64 {
    let mut ring = vec![[0., 0.], [4., 0.], [4., 4.], [0., 4.]];
    for &other in sites {
        let diff = |q| distance2(q, other) - distance2(q, owner);
        let mut next = Vec::new();
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let (da, db) = (diff(a), diff(b));
            if da >= 0. {
                next.push(a);
            }
            if da * db < 0. {
                next.push(std::array::from_fn(|i| (da * b[i] - db * a[i]) / (da - db)));
            }
        }
        ring = next;
    }
    0.5 * ring
        .iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum::<f64>()
}

/// Checks cell areas and nearest-owner inequalities without relying on triangulation adjacency.
#[test]
fn voronoi_matches_all_site_clipping_and_nearest_half_planes() {
    for sites in [
        vec![p(1., 1.)],
        vec![p(0., 1.), p(1., 1.), p(3., 1.), p(8., 1.)],
        square().to_vec(),
        vec![
            p(-1., 2.),
            p(3., 1.),
            p(2., 2.),
            p(0., 0.),
            p(-0., 0.),
            p(1., 3.),
            p(2., 5.),
            p(12., 3.),
        ],
    ] {
        let cells = voronoi2(&sites, bounds()).unwrap();
        assert_eq!(cells.len(), sites.len());
        let mut area = 0.;
        for (i, cell) in cells.iter().enumerate() {
            let owner = sites[i];
            let expected = if sites[..i].contains(&owner) {
                0.
            } else {
                all_sites_area(&sites, owner)
            };
            let Some(cell) = cell else {
                assert_eq!(expected, 0.);
                continue;
            };
            assert!((f64::from(cell.area()) - expected).abs() < TOLERANCE);
            area += f64::from(cell.area());
            for &q in cell.vertices() {
                assert!(bounds().contains(q));
                let v = q.to_array().map(f64::from);
                assert!(
                    sites
                        .iter()
                        .all(|&s| distance2(v, owner) <= distance2(v, s) + TOLERANCE)
                );
            }
        }
        assert!((area - 16.).abs() < TOLERANCE);
    }
}

/// Verifies adjacent cells agree on their boundary without erasing a small cell.
#[test]
fn voronoi_shares_the_bisector_and_preserves_a_small_cell() {
    let bounds = Aabb2::try_new(p(0., 0.), p(1., 1.)).unwrap();
    for x in [1., 2_f32.powi(-60)] {
        let cells = voronoi2(&[p(0., 0.), p(x, 0.), p(-0., 0.)], bounds).unwrap();
        assert!(cells[2].is_none());
        assert_eq!(cells[0].as_ref().unwrap().area(), x * 0.5);
        for cell in &cells[..2] {
            let vertices = cell.as_ref().unwrap().vertices();
            assert!(vertices.contains(&p(x * 0.5, 0.)));
            assert!(vertices.contains(&p(x * 0.5, 1.)));
        }
    }
    let outside = voronoi2(&[p(-1., 0.), p(1., 0.)], bounds).unwrap();
    assert!(outside[0].is_none());
    assert_eq!(outside[1].as_ref().unwrap().area(), 1.);
}

/// Uses tiny opposite-sign coordinates to exercise cancellation at a shared bisector.
#[test]
fn voronoi_preserves_small_bisectors_across_the_origin() {
    let bounds = Aabb2::try_new(p(-1., -1.), p(1., 1.)).unwrap();
    let x = 2_f32.powi(-60);
    let cells = voronoi2(&[p(-x, 0.), p(0., 0.), p(x, 0.)], bounds).unwrap();
    assert_eq!(cells[1].as_ref().unwrap().area(), 2. * x);
}

/// Checks area and ownership for every nonempty selection from a small site grid.
#[test]
fn voronoi_grid_partitions_hold_for_every_nonempty_subset() {
    let grid = [
        p(0., 0.),
        p(2., 0.),
        p(4., 0.),
        p(0., 2.),
        p(2., 2.),
        p(4., 2.),
        p(0., 4.),
        p(2., 4.),
        p(4., 4.),
    ];
    for mask in 1..1 << grid.len() {
        let sites: Vec<_> = grid
            .iter()
            .enumerate()
            .filter_map(|(i, &q)| (mask & (1 << i) != 0).then_some(q))
            .collect();
        let cells = voronoi2(&sites, bounds()).unwrap();
        for (&q, cell) in sites.iter().zip(cells) {
            let cell = cell.unwrap();
            assert!(cell.contains(q));
            assert!((f64::from(cell.area()) - all_sites_area(&sites, q)).abs() < TOLERANCE);
        }
    }
}

/// Exercises input validation even when no subdivision edges would be needed.
#[test]
fn voronoi_validates_input_even_for_trivial_diagrams() {
    assert!(voronoi2(&[], bounds()).unwrap().is_empty());
    let flat = Aabb2::try_new(p(0., 0.), p(0., 1.)).unwrap();
    assert_eq!(voronoi2(&[], flat), Err(GeometryError::InvalidInput));
    assert_eq!(
        voronoi2(&[p(f32::NAN, 0.)], bounds()),
        Err(GeometryError::InvalidInput)
    );
    assert_eq!(
        voronoi2(&[p(0., 0.), p(f32::from_bits(1), 0.)], bounds()),
        Err(GeometryError::Unrepresentable)
    );
}
