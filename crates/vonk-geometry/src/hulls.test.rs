//! A sampled cube and an oblique prism distinguish extreme vertices from
//! redundant points on facets or edges. Outward winding is checked against the
//! enclosed volume.

use std::collections::BTreeMap;
use vonk_geometry::{Centroid, ConvexPolyhedron, GeometryError, TriangleMesh};
use vonk_math::{Point3, Scalar, Vector3};

const TOLERANCE: Scalar = 1e-6;

/// Constructs a hull and checks the boundary against the supplied sites.
fn checked_hull(points: &[Point3]) -> ConvexPolyhedron {
    let hull = ConvexPolyhedron::try_from_points(points).unwrap();
    assert!(hull.volume().is_finite() && hull.volume() > 0.);
    assert!(points.iter().all(|&p| hull.contains(p)));
    let mesh = hull.mesh();
    let vertices = mesh.vertices();
    let faces = mesh.indices();
    let mut edges = BTreeMap::new();
    for (i, &[a, b, c]) in faces.iter().enumerate() {
        for edge in [(a, b), (b, c), (c, a)] {
            assert!(edges.insert(edge, i).is_none());
        }
    }
    assert_eq!(vertices.len() + faces.len(), edges.len() / 2 + 2);
    assert!(vertices.iter().all(|v| points.contains(v)));
    let mut seen = vec![false; faces.len()];
    let mut stack = vec![0];
    while let Some(i) = stack.pop() {
        if !seen[i] {
            seen[i] = true;
            let [a, b, c] = faces[i];
            stack.extend([edges[&(b, a)], edges[&(c, b)], edges[&(a, c)]]);
        }
    }
    assert!(seen.into_iter().all(|visited| visited));
    let rebuilt = TriangleMesh::try_new(vertices.to_vec(), faces.to_vec()).unwrap();
    assert_eq!(ConvexPolyhedron::try_new(rebuilt), Some(hull.clone()));
    hull
}

/// Supplies a noncoplanar four-point fixture with known volume.
fn tetrahedron(scale: Scalar) -> [Point3; 4] {
    let o = Point3::ORIGIN;
    [
        o,
        o + Vector3::Z * scale,
        o + Vector3::Y * scale,
        o + Vector3::X * scale,
    ]
}

/// Checks the orientation of boundary triangles independently of their aggregate volume.
#[test]
fn tetrahedron_has_outward_winding_and_solid_volume() {
    let points = tetrahedron(1.);
    let hull = checked_hull(&points);
    assert_eq!(hull.mesh().vertices(), &points);
    assert_eq!(
        hull.mesh().indices(),
        &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]]
    );
    assert!((hull.volume() - 1. / 6.).abs() <= TOLERANCE);
    assert_eq!(hull.centroid(), Point3::new(0.25, 0.25, 0.25));
    assert!(!hull.contains(Point3::new(0.5, 0.5, 0.5)));
}

/// Mixes corners with redundant cube samples to check canonical hull output.
#[test]
fn sampled_cube_keeps_only_corners_in_canonical_order() {
    let mut points = Vec::new();
    let mut corners = Vec::new();
    for x in 0..=4 {
        for y in 0..=4 {
            for z in 0..=4 {
                let p = Point3::new(x as f32 / 4., y as f32 / 4., z as f32 / 4.);
                points.push(p);
                if x % 4 == 0 && y % 4 == 0 && z % 4 == 0 {
                    corners.push(p);
                }
            }
        }
    }
    points.extend([Point3::new(-0., 0., -0.), corners[7]]);
    let hull = checked_hull(&points);
    assert_eq!(hull.volume(), 1.);
    assert_eq!(hull.mesh().vertices(), corners);
    assert_eq!(hull.mesh().indices().len(), 12);
    points.reverse();
    points.rotate_left(31);
    assert_eq!(checked_hull(&points), hull);
    assert_eq!(checked_hull(&corners), hull);
}

/// Checks that adjacent oblique facets agree about intermediate edge vertices.
#[test]
fn oblique_prism_discards_collinear_samples_on_shared_edges() {
    let mut points = Vec::new();
    for &(x, y) in &[(0., 0.), (3., 0.), (4., 1.), (3., 2.), (0., 2.), (-1., 1.)] {
        for z in 0..=5 {
            let z = z as f32;
            points.push(Point3::new(x + z, y - z, x + y + z));
        }
    }
    let hull = checked_hull(&points);
    assert_eq!(hull.mesh().vertices().len(), 12);
    assert_eq!(hull.mesh().indices().len(), 20);
    assert_eq!(hull.volume(), 40.);
    points.reverse();
    assert_eq!(checked_hull(&points), hull);
}

/// Uses a translated thin simplex to expose cancellation in its orientation.
#[test]
fn translated_thin_tetrahedron_preserves_unit_determinant() {
    let p = Point3::new(1_000_000., -2_000_000., 4_000_000.);
    let k = 1_000_000.;
    let points = [
        p,
        p + Vector3::new(k, 1., 0.),
        p + Vector3::new(0., k, 1.),
        p + Vector3::new(k + 1., k + 1., 1.),
    ];
    let hull = checked_hull(&points);
    assert!((hull.volume() - 1. / 6.).abs() <= TOLERANCE);
    let mut thin = tetrahedron(1.);
    thin[1].z = 1e-32;
    assert!((checked_hull(&thin).volume() / thin[1].z - 1. / 6.).abs() <= TOLERANCE);
}

/// Distinguishes planar or collinear sites from a three-dimensional hull.
#[test]
fn rejects_lower_dimensional_clouds() {
    let o = Point3::ORIGIN;
    let x = o + Vector3::X;
    let y = o + Vector3::Y;
    for cloud in [
        &[][..],
        &[o; 5],
        &[o, x, y],
        &[o, x, x + Vector3::X, o - Vector3::X],
        &[o, x, y, x + Vector3::Y, Point3::new(-0., 0., -0.)],
    ] {
        assert_eq!(
            ConvexPolyhedron::try_from_points(cloud),
            Err(GeometryError::InsufficientDimension)
        );
    }
}

/// Checks input-coordinate and output-volume failures separately.
#[test]
fn rejects_nonfinite_coordinates_and_unrepresentable_volume() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut points = tetrahedron(1.);
        points[3].x = value;
        assert_eq!(
            ConvexPolyhedron::try_from_points(&points),
            Err(GeometryError::InvalidInput)
        );
    }
    for scale in [1e-20, 1e20] {
        assert_eq!(
            ConvexPolyhedron::try_from_points(&tetrahedron(scale)),
            Err(GeometryError::Unrepresentable)
        );
    }
}
