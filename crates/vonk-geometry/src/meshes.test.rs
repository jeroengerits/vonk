//! A point inside a closed shell separates surface distance from solid distance.
//! Terrain queries must agree with the diagonal used to triangulate each cell.
//!
//! A reversed face and an inward dent test separate requirements for a
//! convex polyhedron: consistent winding and convexity.

#[test]
fn tetrahedron_surface_and_solid_have_different_interior_distances() {
    use vonk_geometry::*;
    use vonk_math::*;
    let vertices = [
        Point3::ORIGIN,
        Point3::new(2., 0., 0.),
        Point3::new(0., 2., 0.),
        Point3::new(0., 0., 2.),
    ];
    let indices = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let mesh = TriangleMesh::try_new(vertices.to_vec(), indices.to_vec()).unwrap();
    assert_eq!(mesh.vertices(), vertices);
    assert_eq!(mesh.indices(), indices);
    assert_eq!(
        mesh.triangle(0).unwrap().vertices(),
        [vertices[0], vertices[2], vertices[1]]
    );
    assert!(mesh.triangle(4).is_none());
    assert!(mesh.area().approx_eq(6. + 2. * 3_f32.sqrt()));
    let q = Point3::new(0.5, 0.5, 0.5);
    let ray = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    assert!(
        mesh.closest_point(q)
            .approx_eq(Point3::ORIGIN + Vector3::ONE * (2. / 3.))
    );
    assert!(mesh.distance(q).approx_eq(0.5 / 3_f32.sqrt()));
    assert_eq!(mesh.ray_intersection(ray), Some(1.));
    let pose = Isometry3::new(Vector3::X, Rotation3::IDENTITY);
    assert_eq!(
        mesh.transformed(Isometry3::IDENTITY).unwrap().vertices(),
        vertices
    );
    assert_eq!(
        mesh.transformed(pose).unwrap().vertices(),
        vertices.map(|p| p + Vector3::X)
    );
    let solid = ConvexPolyhedron::try_new(mesh).unwrap();
    assert_eq!(solid.mesh().indices(), indices);
    let hull = ConvexPolyhedron::try_from_points(&vertices).unwrap();
    for body in [&solid, &hull] {
        assert_eq!(body.mesh().indices().len(), 4);
        assert!(body.volume().approx_eq(4. / 3.));
        assert!(body.contains(q) && !body.contains(Point3::new(1., 1., 1.)));
        assert_eq!(body.closest_point(q), q);
        assert_eq!(body.distance(q), 0.);
        assert_eq!(body.distance(ray.origin()), 1.);
        assert_eq!(body.ray_intersection(ray), Some(1.));
        assert!(body.transformed(Isometry3::IDENTITY).unwrap().contains(q));
        assert!(!body.transformed(pose).unwrap().contains(q));
    }
}

#[test]
fn sloping_height_samples_keep_x_and_z_distinct() {
    use vonk_geometry::HeightField;
    let field = HeightField::try_new(2, 2, vec![0., 1., 2., 3.]).unwrap();
    assert!(HeightField::try_new(2, 2, vec![0.; 3]).is_none());
    assert_eq!(field.dimensions(), [2, 2]);
    assert_eq!(field.samples(), [0., 1., 2., 3.]);
    assert_eq!(field.height_at(0.25, 0.75), Some(1.75));
    assert_eq!(field.height_at(0.75, 0.25), Some(1.25));
    assert_eq!(field.height_at(1., 1.), Some(3.));
    assert_eq!(field.height_at(1., 1.25), None);
    let mesh = field.to_mesh();
    assert_eq!(mesh.indices().len(), 2);
    assert_eq!(
        mesh.vertices(),
        [
            Point3::ORIGIN,
            Point3::new(1., 1., 0.),
            Point3::new(0., 2., 1.),
            Point3::new(1., 3., 1.)
        ]
    );
    assert!((mesh.area() - 6_f32.sqrt()).abs() < 1e-6);
    let wide = HeightField::try_new(3, 2, vec![0., 1., 2., 3., 4., 5.]).unwrap();
    assert_eq!(wide.dimensions(), [3, 2]);
    assert_eq!(wide.height_at(2., 1.), Some(5.));
    assert_eq!(wide.height_at(1., 2.), None);
}

use vonk_geometry::{
    BoundingVolume, Centroid, ClosestPoint, Contains, ConvexPolyhedron, Distance, HeightField,
    Ray3, RayCast, SupportMap, SurfaceArea, Transformable, TriangleMesh, Volume,
};
use vonk_math::{Isometry3, Point3, Rotation3, UnitVector3, Vector3};

/// A tetrahedron and a disjoint periodic grid satisfy the global face count but do not form one shell.
#[test]
fn disconnected_shells_are_rejected_even_with_the_expected_face_count() {
    let vertices = (0..13)
        .map(|i| {
            let x = i as f32;
            Point3::new(x, x * x, x * x * x)
        })
        .collect();
    let mut faces = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let vertex = |i: usize, j: usize| 4 + (i % 3) * 3 + j % 3;
    for i in 0..3 {
        for j in 0..3 {
            let a = vertex(i, j);
            let b = vertex(i + 1, j);
            let c = vertex(i + 1, j + 1);
            let d = vertex(i, j + 1);
            faces.extend([[a, b, c], [a, c, d]]);
        }
    }
    let mesh = TriangleMesh::try_new(vertices, faces).unwrap();
    assert_eq!(mesh.indices().len(), 2 * mesh.vertices().len() - 4);
    assert!(ConvexPolyhedron::try_new(mesh).is_none());
}

/// Compares grid extrema with area-weighted mesh centroid behavior.
#[test]
fn grid_and_weighted_surface() {
    let grid = HeightField::try_new(3, 2, vec![0., -3., 1., 2., 8., 1.]).unwrap();
    let bounds = grid.bounding_volume().unwrap();
    assert_eq!(bounds.min(), Point3::new(0., -3., 0.));
    assert_eq!(bounds.max(), Point3::new(2., 8., 1.));
    let m = TriangleMesh::try_new(
        vec![
            Point3::ORIGIN,
            Point3::new(3., 0., 0.),
            Point3::new(0., 3., 0.),
            Point3::new(0., 0., 6.),
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    )
    .unwrap();
    assert_eq!(m.centroid(), Point3::new(1. / 3., 1., 4. / 3.));
}

/// Separates local winding errors from a consistently indexed but nonconvex dent.
#[test]
fn convex_validation_rejects_reversed_face_and_concave_dent() {
    let vertices = vec![
        Point3::ORIGIN,
        Point3::new(2., 0., 0.),
        Point3::new(0., 2., 0.),
        Point3::new(0., 0., 2.),
        Point3::new(0.5, 0.5, 0.25),
    ];
    let mut faces = vec![
        [0, 2, 4],
        [2, 1, 4],
        [1, 0, 4],
        [0, 1, 3],
        [0, 3, 2],
        [1, 2, 3],
    ];
    let dented = TriangleMesh::try_new(vertices.clone(), faces.clone()).unwrap();
    assert!(ConvexPolyhedron::try_new(dented).is_none());
    let mut flat = vertices;
    flat[4].z = 0.;
    assert!(
        ConvexPolyhedron::try_new(TriangleMesh::try_new(flat.clone(), faces.clone()).unwrap())
            .is_some()
    );
    faces[0].swap(1, 2);
    assert!(ConvexPolyhedron::try_new(TriangleMesh::try_new(flat, faces).unwrap()).is_none());
}

/// Queries an interior point against both a boundary and its filled volume.
#[test]
fn surface_and_volume_distances_differ_inside() {
    let mesh = TriangleMesh::try_new(
        vec![
            Point3::ORIGIN,
            Point3::new(4., 0., 0.),
            Point3::new(0., 4., 0.),
            Point3::new(0., 0., 4.),
        ],
        vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    )
    .unwrap();
    let volume = ConvexPolyhedron::try_new(mesh).unwrap();
    assert_eq!(volume.centroid(), Point3::new(1., 1., 1.));
    assert_eq!(volume.bounding_volume(), volume.mesh().bounding_volume());
    assert_eq!(
        volume.support_point(UnitVector3::try_new(Vector3::Z).unwrap()),
        Some(Point3::new(0., 0., 4.))
    );
    let p = Point3::new(0.5, 0.5, 0.5);
    assert_eq!(volume.distance(p), 0.);
    assert_eq!(volume.mesh().distance(p), 0.5);
    assert_eq!(volume.distance_to(&p), 0.);
    let pose = Isometry3::IDENTITY;
    assert_eq!(volume.try_transform(&pose), volume.transformed(pose));
    assert_eq!(
        volume.mesh().try_transform(&pose),
        volume.mesh().transformed(pose)
    );
    assert_eq!(volume.contains_target(&p), volume.contains(p));
    assert_eq!(ClosestPoint::closest_point(&volume, p), p);
    assert_eq!(
        ClosestPoint::closest_point(volume.mesh(), p),
        volume.mesh().closest_point(p)
    );
    assert_eq!(volume.mesh().distance_to(&p), 0.5);
    assert_eq!(volume.mesh().surface_area(), volume.mesh().area());
    assert_eq!(
        volume
            .mesh()
            .ray_cast(Ray3::try_new(p, Vector3::X).unwrap()),
        Some(2.5)
    );
    assert_eq!(volume.surface_area(), volume.mesh().area());
    assert_eq!(Volume::volume(&volume), volume.volume());
    assert_eq!(
        volume.ray_cast(Ray3::try_new(p, Vector3::X).unwrap()),
        Some(0.)
    );
    let pose = Isometry3::new(Vector3::Z, Rotation3::IDENTITY);
    assert!(volume.transformed(pose).unwrap().contains(pose * p));
}

/// Exercises invalid vertex links independently of coincident geometric positions.
#[test]
fn shells_reject_coincident_apices_and_broken_vertex_links() {
    let points = (0..7)
        .map(|i| {
            let x = i as f32;
            Point3::new(x, x * x, x * x * x)
        })
        .collect::<Vec<_>>();
    let bipyramid = vec![
        [0, 1, 3],
        [1, 2, 3],
        [2, 0, 3],
        [1, 0, 4],
        [2, 1, 4],
        [0, 2, 4],
    ];
    let mut coincident = points[..5].to_vec();
    coincident[4] = coincident[3];
    assert!(
        ConvexPolyhedron::try_new(TriangleMesh::try_new(coincident, bipyramid).unwrap()).is_none()
    );
    for faces in [
        [
            [3, 5, 4],
            [0, 2, 3],
            [2, 4, 5],
            [1, 5, 3],
            [1, 3, 2],
            [0, 5, 1],
            [0, 3, 4],
            [0, 1, 2],
        ],
        [
            [0, 5, 4],
            [0, 3, 1],
            [2, 4, 3],
            [0, 2, 5],
            [0, 1, 3],
            [1, 4, 5],
            [1, 5, 2],
            [0, 4, 2],
        ],
        [
            [2, 5, 4],
            [0, 4, 1],
            [1, 2, 3],
            [0, 1, 5],
            [1, 3, 2],
            [0, 5, 2],
            [0, 3, 4],
            [1, 4, 5],
        ],
        [
            [0, 3, 2],
            [1, 3, 4],
            [1, 4, 2],
            [3, 5, 4],
            [2, 4, 5],
            [0, 2, 3],
            [1, 2, 5],
            [1, 5, 3],
        ],
    ] {
        let mesh = TriangleMesh::try_new(points[..6].to_vec(), faces.to_vec()).unwrap();
        assert!(ConvexPolyhedron::try_new(mesh).is_none());
    }
}

/// Checks that indexed faces bound the expected filled region and volume.
#[test]
fn indexed_faces_and_closed_convex_volume() {
    let points = vec![
        Point3::ORIGIN,
        Point3::new(1., 0., 0.),
        Point3::new(0., 1., 0.),
        Point3::new(0., 0., 1.),
    ];
    let mut faces = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    assert!(TriangleMesh::try_new(points.clone(), vec![]).is_none());
    let mut flat = points.clone();
    flat[3] = Point3::new(1., 1., 0.);
    assert!(
        ConvexPolyhedron::try_new(TriangleMesh::try_new(flat, faces.clone()).unwrap()).is_none()
    );
    assert!(TriangleMesh::try_new(points.clone(), vec![[0, 1, 4]]).is_none());
    assert!(TriangleMesh::try_new(points.clone(), vec![[0, 0, 1]]).is_none());
    for _ in 0..2 {
        let mesh = TriangleMesh::try_new(points.clone(), faces.clone()).unwrap();
        assert_eq!(mesh.triangle(4), None);
        let hull = ConvexPolyhedron::try_new(mesh).unwrap();
        let outside = Point3::new(-1., 0., 0.);
        assert_eq!(hull.closest_point(outside), Point3::ORIGIN);
        assert_eq!(hull.distance(outside), 1.);
        assert_eq!(
            hull.ray_intersection(Ray3::try_new(outside, Vector3::X).unwrap()),
            Some(1.)
        );
        assert_eq!(hull.volume(), 1. / 6.);
        assert!(hull.contains(Point3::new(0.25, 0.25, 0.25)));
        assert!(!hull.contains(Point3::new(1., 1., 1.)));
        for face in &mut faces {
            face.swap(0, 1);
        }
    }
    faces.pop();
    assert!(ConvexPolyhedron::try_new(TriangleMesh::try_new(points, faces).unwrap()).is_none());
}

/// Queries both sides of the height-field cell diagonal against its mesh representation.
#[test]
fn terrain_interpolation_matches_mesh_diagonal() {
    let field = HeightField::try_new(2, 2, vec![0., 0., 0., 4.]).unwrap();
    assert_eq!(field.dimensions(), [2, 2]);
    assert_eq!(field.samples(), &[0., 0., 0., 4.]);
    assert_eq!(field.height_at(0.25, 0.75), Some(1.));
    assert_eq!(field.height_at(0.5, 0.5), Some(2.));
    assert_eq!(field.height_at(1., 1.), Some(4.));
    assert_eq!(field.height_at(-1., 0.), None);
    let mesh = field.to_mesh();
    assert_eq!(mesh.indices().len(), 2);
    let ray = Ray3::try_new(Point3::new(0.5, 5., 0.5), -Vector3::Y).unwrap();
    assert_eq!(mesh.ray_intersection(ray), Some(3.));
    assert!(HeightField::try_new(usize::MAX, 2, vec![]).is_none());
    assert!(HeightField::try_new(2, 2, vec![f32::NAN; 4]).is_none());
}
