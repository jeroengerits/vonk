//! Reversing a concave perimeter preserves its filled region and centroid.
//! Crossing and backtracking edges invalidate the outline before any query.
//!
//! A triangulation of a concave outline must leave the indentation empty.

#[test]
fn square_clipping_removes_the_right_half() {
    use vonk_geometry::*;
    use vonk_math::*;
    let points = [
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 2.),
        Point2::new(0., 2.),
    ];
    let convex = ConvexPolygon::try_new(points.to_vec()).unwrap();
    let polygon = Polygon::try_new(points.to_vec()).unwrap();
    let q = Point2::new(0.5, 0.5);
    let outside = Point2::new(3., 0.5);
    let ray = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    macro_rules! square {
        ($shape:expr) => {{
            let shape = &$shape;
            assert_eq!(shape.vertices(), points);
            assert_eq!(shape.area(), 4.);
            assert!(shape.contains(q) && shape.contains(points[2]) && !shape.contains(outside));
            assert_eq!(shape.closest_point(q), q);
            assert_eq!(shape.closest_point(outside), Point2::new(2., 0.5));
            assert_eq!(shape.distance(q), 0.);
            assert_eq!(shape.distance(outside), 1.);
            assert_eq!(shape.ray_intersection(ray), Some(1.));
            assert_eq!(
                shape.transformed(Isometry2::IDENTITY).unwrap().vertices(),
                points
            );
            let moved = shape
                .transformed(Isometry2::new(Vector2::X, Rotation2::IDENTITY))
                .unwrap();
            assert!(!moved.contains(q) && moved.contains(outside));
        }};
    }
    square!(polygon);
    square!(convex);
    let hull = ConvexPolygon::try_from_points(&points).unwrap();
    assert_eq!(hull.vertices().len(), 4);
    assert!(points.iter().all(|p| hull.vertices().contains(p)));
    let rect = convex.minimum_area_rectangle().unwrap();
    assert_eq!(rect.center(), Point2::new(1., 1.));
    assert_eq!(rect.half_extents(), Vector2::ONE);
    let triangles = polygon.triangulate().unwrap();
    assert_eq!(triangles.len(), 2);
    let mut edges = std::collections::BTreeMap::new();
    for [a, b, c] in triangles {
        assert_eq!(
            Triangle2::try_new(points[a], points[b], points[c])
                .unwrap()
                .area(),
            2.
        );
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *edges.entry((u.min(v), u.max(v))).or_insert(0) += if u < v { 1 } else { -1 };
        }
    }
    edges.retain(|_, count| *count != 0);
    assert_eq!(
        edges,
        std::collections::BTreeMap::from([((0, 1), 1), ((1, 2), 1), ((2, 3), 1), ((0, 3), -1)])
    );
    let window = ConvexPolygon::try_new(vec![
        points[0],
        Point2::new(1., 0.),
        Point2::new(1., 2.),
        points[3],
    ])
    .unwrap();
    let pieces = polygon.clip_by(&window).unwrap();
    assert_eq!(pieces.iter().map(ConvexPolygon::area).sum::<f32>(), 2.);
    assert!(
        pieces
            .iter()
            .flat_map(|p| p.vertices())
            .all(|&v| window.contains(v))
    );
}

use vonk_geometry::{
    BoundingVolume, Centroid, ClosestPoint, Contains, ConvexPolygon, Distance, GeometryError, Obb2,
    Polygon, Ray2, RayCast, SupportMap, Transformable,
};
use vonk_math::{Isometry2, Point2, Rotation2, UnitVector2, Vector2};

const TOLERANCE: f64 = 1e-5;

/// Checks the boundary after clipping one ear makes a distant diagonal admissible.
#[test]
fn removing_an_ear_unblocks_a_nonadjacent_diagonal() {
    let vertices = vec![
        p(4., 6.),
        p(6., 5.),
        p(4., 0.),
        p(0., 4.),
        p(1., 4.),
        p(2., 3.),
        p(3., 6.),
    ];
    check_triangulation(vertices, &[6, 5, 4, 3, 2, 1, 0]);
}

/// Uses an indented outline to check area conservation without accepting nonfinite query points.
#[test]
fn concave_outline_rejects_nonfinite_queries_and_preserves_area() {
    let vertices = [
        [0., 0.],
        [6., 0.],
        [6., 6.],
        [4., 6.],
        [3., 1.],
        [2., 6.],
        [0., 6.],
    ]
    .map(Point2::from_array);
    let polygon = Polygon::try_new(vertices.to_vec()).unwrap();
    assert!(!polygon.contains(Point2::new(f32::NAN, 0.)));
    let faces = polygon.triangulate().unwrap();
    assert_eq!(faces.len(), 5);
    let area: f32 = faces
        .into_iter()
        .map(|[a, b, c]| {
            vonk_geometry::Triangle2::try_new(vertices[a], vertices[b], vertices[c])
                .unwrap()
                .area()
        })
        .sum();
    assert_eq!(area, 31.);
}

/// Computes an enclosing-area oracle by trying each hull edge orientation.
fn exhaustive_area(vertices: &[Point2]) -> f64 {
    let mut best = f64::INFINITY;
    for (i, &a) in vertices.iter().enumerate() {
        let b = vertices[(i + 1) % vertices.len()];
        let dx = f64::from(b.x) - f64::from(a.x);
        let dy = f64::from(b.y) - f64::from(a.y);
        let width = |u: f64, v: f64| {
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            for q in vertices {
                let t = f64::from(q.x) * u + f64::from(q.y) * v;
                min = min.min(t);
                max = max.max(t);
            }
            max - min
        };
        best = best.min(width(dx, dy) * width(-dy, dx) / (dx * dx + dy * dy));
    }
    best
}

/// Computes rectangle area from its two full side lengths.
fn rectangle_area(rect: Obb2) -> f64 {
    let h = rect.half_extents();
    4. * f64::from(h.x) * f64::from(h.y)
}

/// Compares the caliper minimum with exhaustive edge orientations under perimeter reversal.
#[test]
fn calipers_match_exhaustive_search_for_both_windings() {
    let rotated = [p(-1., -2.), p(1., -2.), p(1., 2.), p(-1., 2.)]
        .map(|q| p(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y));
    assert!((exhaustive_area(&rotated) - 8.).abs() < TOLERANCE);
    for mut vertices in [
        rotated.to_vec(),
        vec![
            p(1., -2.),
            p(5., 0.),
            p(6., 4.),
            p(2., 6.),
            p(-3., 4.),
            p(-2., 1.),
        ],
        vec![p(0., 0.), p(1., 0.), p(2., 0.), p(2., 2.), p(0., 2.)],
    ] {
        for _ in 0..2 {
            let hull = ConvexPolygon::try_new(vertices.clone()).unwrap();
            let rect = hull.minimum_area_rectangle().unwrap();
            assert!(vertices.iter().all(|&q| rect.contains(q)));
            assert!((rectangle_area(rect) / exhaustive_area(&vertices) - 1.).abs() < TOLERANCE);
            if vertices.len() == 5 {
                assert_eq!(rect.rotation(), Rotation2::IDENTITY);
            }
            vertices.reverse();
        }
    }
}

/// Checks enclosure after the chosen center has been rounded to geometry precision.
#[test]
fn calipers_reproject_after_rounding_the_center() {
    let x = 16_777_216.;
    let points = [p(x, x), p(x + 2., x), p(x + 2., x + 4.), p(x, x + 4.)];
    let rect = ConvexPolygon::try_from_points(&points)
        .unwrap()
        .minimum_area_rectangle()
        .unwrap();
    assert!(points.into_iter().all(|q| rect.contains(q)));
    assert_eq!(rect.half_extents(), Vector2::new(2., 2.));
}

/// Builds a planar fixture point from its coordinates.
fn p(x: f32, y: f32) -> Point2 {
    Point2::new(x, y)
}

/// Supplies a concave outline whose separated arms can survive the same clipping window.
fn horseshoe() -> Vec<Point2> {
    vec![
        p(0., 0.),
        p(6., 0.),
        p(6., 6.),
        p(4., 6.),
        p(4., 1.),
        p(2., 1.),
        p(2., 6.),
        p(0., 6.),
    ]
}

/// Builds an axis-aligned perimeter between the specified corners.
fn box_outline(lo: Point2, hi: Point2) -> Vec<Point2> {
    vec![lo, p(hi.x, lo.y), hi, p(lo.x, hi.y)]
}

/// Distinguishes a positive-area clipped piece from an edge or point touching the window.
#[test]
fn clipping_keeps_area_but_omits_point_and_line_contacts() {
    let subject = Polygon::try_new(box_outline(p(0., 0.), p(2., 2.))).unwrap();
    for (lo, hi, area) in [
        (p(-1., -1.), p(3., 3.), 4.),
        (p(0., 0.), p(2., 2.), 4.),
        (p(1., 0.), p(3., 2.), 2.),
        (p(2., 0.), p(3., 1.), 0.),
        (p(2., 2.), p(3., 3.), 0.),
        (p(3., 3.), p(4., 4.), 0.),
    ] {
        let mut vertices = box_outline(lo, hi);
        for _ in 0..2 {
            let window = ConvexPolygon::try_new(vertices.clone()).unwrap();
            let pieces = subject.clip_by(&window).unwrap();
            assert_eq!(pieces.len(), usize::from(area > 0.));
            assert_eq!(pieces.iter().map(ConvexPolygon::area).sum::<f32>(), area);
            assert!(
                pieces
                    .iter()
                    .flat_map(ConvexPolygon::vertices)
                    .all(|&q| window.contains(q) && subject.contains(q))
            );
            vertices.reverse();
        }
    }
}

/// Checks both arms independently to rule out triangles across their empty gap.
#[test]
fn clipping_disconnected_regions_does_not_bridge_the_gap() {
    let subject = Polygon::try_new(horseshoe()).unwrap();
    let window = ConvexPolygon::try_new(box_outline(p(-1., 3.), p(7., 5.))).unwrap();
    let pieces = subject.clip_by(&window).unwrap();
    let mut arm_areas = [0.; 2];
    for piece in pieces {
        let right = piece.vertices()[0].x >= 4.;
        for &q in piece.vertices() {
            assert!(if right { q.x >= 4. } else { q.x <= 2. });
            assert!(f64::from(window.distance(q).max(subject.distance(q))) <= TOLERANCE);
        }
        arm_areas[usize::from(right)] += f64::from(piece.area());
    }
    assert!(arm_areas.iter().all(|&area| (area - 4.).abs() < TOLERANCE));
}

/// Exercises a positive-width cut whose intersection vertices cannot be represented distinctly.
#[test]
fn clipping_rejects_a_tip_when_the_two_cut_points_round_together() {
    let window = ConvexPolygon::try_new(box_outline(p(0., 0.), p(1., 2.))).unwrap();
    let tip = |x| Polygon::try_new(vec![p(-1., 0.), p(x, 1.), p(-1., 2.)]).unwrap();
    assert_eq!(
        tip(2_f32.powi(-60)).clip_by(&window),
        Err(GeometryError::Unrepresentable)
    );
    assert!(tip(0.).clip_by(&window).unwrap().is_empty());
    assert_eq!(tip(1.).clip_by(&window).unwrap()[0].area(), 0.5);
}

/// Distinguishes narrow but representable clipped polygons from collapsed output.
#[test]
fn clipping_preserves_tiny_slivers_or_reports_collapse() {
    let subject = Polygon::try_new(box_outline(p(0., 0.), p(1., 1.))).unwrap();
    let width = 2_f32.powi(-60);
    let window = ConvexPolygon::try_new(box_outline(p(0., 0.), p(width, 1.))).unwrap();
    assert_eq!(subject.clip_by(&window).unwrap()[0].area(), width);
    let across_origin = Polygon::try_new(box_outline(p(-1., 0.), p(1., 1.))).unwrap();
    let thin_window = ConvexPolygon::try_new(box_outline(p(-width, 0.), p(width, 1.))).unwrap();
    assert_eq!(
        across_origin.clip_by(&thin_window).unwrap()[0].area(),
        2. * width
    );
    let thin = Polygon::try_new(vec![p(0., 0.), p(2., 0.), p(0., f32::from_bits(1))]).unwrap();
    let window = ConvexPolygon::try_new(box_outline(p(1., 0.), p(2., 1.))).unwrap();
    assert_eq!(thin.clip_by(&window), Err(GeometryError::Unrepresentable));
}

/// Checks winding, total area and uncancelled perimeter edges using original vertex indices.
fn check_triangulation(vertices: Vec<Point2>, boundary: &[usize]) {
    let polygon = Polygon::try_new(vertices).unwrap();
    let triangles = polygon.triangulate().unwrap();
    assert_eq!(triangles.len(), boundary.len() - 2);
    let mut unmatched = std::collections::BTreeSet::new();
    let mut twice_area = 0.;
    for tri in triangles {
        let [a, b, c] = tri.map(|i| polygon.vertices()[i]);
        let area = (b - a).perp_dot(c - a);
        assert!(area > 0.);
        twice_area += area;
        for i in 0..3 {
            let (u, v) = (tri[i], tri[(i + 1) % 3]);
            if !unmatched.remove(&(v, u)) {
                assert!(unmatched.insert((u, v)));
            }
        }
    }
    assert_eq!(twice_area, 2. * polygon.area());
    let expected = boundary
        .iter()
        .copied()
        .zip(boundary.iter().copied().cycle().skip(1))
        .collect();
    assert_eq!(unmatched, expected);
}

/// Compares ear triangles with the original indexed boundary after interior edges cancel.
#[test]
fn ears_preserve_original_boundary_indices_and_area() {
    check_triangulation(vec![p(0., 0.), p(0., 1.), p(1., 0.)], &[2, 1, 0]);
    check_triangulation(
        vec![
            p(0., 0.),
            p(1., 0.),
            p(2., 0.),
            p(2., 1.),
            p(0., 1.),
            p(0., 0.5),
        ],
        &[0, 2, 3, 4],
    );
    let mut deep = horseshoe();
    check_triangulation(deep.clone(), &[0, 1, 2, 3, 4, 5, 6, 7]);
    deep.reverse();
    check_triangulation(deep, &[7, 6, 5, 4, 3, 2, 1, 0]);
}

/// Places a corner directly on a proposed diagonal to prevent a degenerate ear cut.
#[test]
fn ears_cannot_span_another_vertex_on_the_diagonal() {
    let vertices = vec![p(0., 0.), p(2., 0.), p(2., 2.), p(1., 1.), p(0., 2.)];
    let triangles = Polygon::try_new(vertices.clone())
        .unwrap()
        .triangulate()
        .unwrap();
    assert!(triangles.iter().all(|t| t.contains(&3)));
    check_triangulation(vertices, &[0, 1, 2, 3, 4]);
}

/// Checks that redundant hull sites disappear without changing the order of extreme corners.
#[test]
fn graham_scan_keeps_only_extremes_in_canonical_order() {
    let corners = [p(0., 0.), p(4., 0.), p(4., 4.), p(0., 4.)];
    let [a, b, c, d] = corners;
    let mut sites = [
        c,
        p(2., 2.),
        d,
        p(0., 2.),
        b,
        p(4., 3.),
        a,
        p(2., 0.),
        p(-0., 0.),
        c,
    ];
    for _ in 0..sites.len() {
        let hull = ConvexPolygon::try_from_points(&sites).unwrap();
        assert_eq!(hull.vertices(), corners);
        assert!(sites.iter().all(|&q| hull.contains(q)));
        sites.rotate_left(1);
    }
}

/// Distinguishes invalid input from a finite cloud that spans no area.
#[test]
fn graham_scan_distinguishes_invalid_and_lower_dimensional_clouds() {
    let line = [p(1., -1.), p(2., -2.), p(0., 0.), p(-0., -0.)];
    for n in 0..=line.len() {
        assert_eq!(
            ConvexPolygon::try_from_points(&line[..n]),
            Err(GeometryError::InsufficientDimension)
        );
    }
    assert_eq!(
        ConvexPolygon::try_from_points(&[p(0., f32::NAN)]),
        Err(GeometryError::InvalidInput)
    );
    let thin = [p(1., -1.), p(0., 0.), p(-1., 1. - f32::EPSILON)];
    assert_eq!(
        ConvexPolygon::try_from_points(&thin).unwrap().vertices(),
        thin
    );
}

/// Computes the same filled centroid with clockwise and counterclockwise input.
#[test]
fn concave_centroid_is_winding_independent() {
    let mut v = vec![
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 1.),
        Point2::new(1., 1.),
        Point2::new(1., 2.),
        Point2::new(0., 2.),
    ];
    for _ in 0..2 {
        let p = Polygon::try_new(v.clone()).unwrap();
        let q = Point2::new(1.5, 1.5);
        assert!(!p.contains_target(&q));
        assert_eq!(p.distance_to(&q), 0.5);
        assert_eq!(
            p.ray_cast(Ray2::try_new(q, -Vector2::X).unwrap()),
            Some(0.5)
        );
        assert_eq!(p.try_transform(&Isometry2::IDENTITY).as_ref(), Some(&p));
        assert_eq!(p.centroid(), Point2::new(5. / 6., 5. / 6.));
        assert_eq!(p.bounding_volume().unwrap().max(), Point2::new(2., 2.));
        v.reverse();
    }
}

/// Exercises query traits without transferring ownership of the polygon vertices.
#[test]
fn polygon_adapters_borrow_the_outline() {
    let p = ConvexPolygon::try_new(vec![
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(0., 2.),
    ])
    .unwrap();
    let ray = Ray2::try_new(Point2::new(-1., 1.), Vector2::X).unwrap();
    assert!(p.contains_target(&Point2::new(1., 1.)));
    assert_eq!(p.distance_to(&ray.origin()), 1.);
    assert_eq!(
        ClosestPoint::closest_point(&p, ray.origin()),
        Point2::new(0., 1.)
    );
    assert_eq!(p.bounding_volume().unwrap().max(), Point2::new(2., 2.));
    assert_eq!(p.ray_cast(ray), p.ray_intersection(ray));
    assert_eq!(p.try_transform(&Isometry2::IDENTITY).as_ref(), Some(&p));
    assert_eq!(p.centroid(), Point2::new(2. / 3., 2. / 3.));
    assert_eq!(
        p.support_point(UnitVector2::try_new(Vector2::X).unwrap()),
        Some(Point2::new(2., 0.))
    );
}

/// Checks that a concavity remains outside while perimeter points remain inside.
#[test]
fn concave_polygon_preserves_winding_and_includes_edges() {
    let mut points = vec![
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 2.),
        Point2::new(1., 1.),
        Point2::new(0., 2.),
    ];
    for _ in 0..2 {
        let p = Polygon::try_new(points.clone()).unwrap();
        assert_eq!(p.area(), 3.);
        assert!(p.contains(Point2::new(1., 1.)));
        assert!(!p.contains(Point2::new(1., 1.5)));
        let ray = Ray2::try_new(Point2::new(1., 1.5), -Vector2::Y).unwrap();
        assert_eq!(p.ray_intersection(ray), Some(0.5));
        assert!(ConvexPolygon::try_new(points.clone()).is_none());
        points.reverse();
    }
}

/// Exercises invalid outlines with self-intersections and overlapping reversed edges.
#[test]
fn polygons_reject_crossings_and_backtracking() {
    let [a, b, c, d] = [
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 1.),
        Point2::new(0., 1.),
    ];
    assert!(Polygon::try_new(vec![a, c, b, d]).is_none());
    assert!(Polygon::try_new(vec![a, b, Point2::new(1., 0.), d]).is_none());
    assert!(Polygon::try_new(vec![a, b, c, a, d]).is_none());
    let p = ConvexPolygon::try_new(vec![a, b, c, d]).unwrap();
    assert_eq!(p.area(), 2.);
    assert_eq!(
        p.ray_intersection(Ray2::try_new(a, -Vector2::X).unwrap()),
        Some(0.)
    );
    assert_eq!(p.distance(Point2::new(3., 1.)), 1.);
}
