//! Coincident paths and overlapping segments exercise the distinction between
//! a unique crossing and an intersection with positive extent.

use vonk_geometry::{
    BoundingVolume, Centroid, Distance, GeometryError, Intersection, Intersects, Line2,
    LineIntersection, LineSegment2, Ray2, RayCast, SegmentIntersection, SupportMap, Transformable,
    simplify_polyline2,
};
use vonk_math::{Isometry2, Point2, UnitVector2, Vector2};

/// Uses a straight polyline to distinguish projection roundoff from geometric deviation.
#[test]
fn zero_tolerance_ignores_roundoff_on_a_straight_chord() {
    let a = Point2::ORIGIN;
    let b = Point2::new(1., 0.);
    let c = Point2::new(49., 0.);
    assert_eq!(LineSegment2::try_new(a, c).unwrap().distance(b), 0.);
    assert_eq!(simplify_polyline2(&[a, b, c], 0.).unwrap(), [0, 2]);
    let off = Point2::new(1., 2_f32.powi(-60));
    assert_eq!(simplify_polyline2(&[a, off, c], 0.).unwrap(), [0, 1, 2]);
    assert_eq!(simplify_polyline2(&[a, off, c], off.y).unwrap(), [0, 2]);
}

/// Checks original endpoint indices and deterministic choice among equally distant corners.
#[test]
fn finite_chord_simplification_keeps_earliest_ties_and_endpoints() {
    macro_rules! cases {
        ($p:ident,$v:ident,$segment:ident,$simplify:ident) => {{
            let a = $p::ORIGIN;
            let b = a + $v::X;
            let c = b + $v::Y;
            let d = c + $v::X;
            let e = b + $v::X * 2.;
            for (points, tolerance, expected) in [
                (vec![], 0., vec![]),
                (vec![a], 0., vec![0]),
                (vec![a, a], 0., vec![0, 1]),
                (vec![a, a, a], 0., vec![0, 2]),
                (vec![a, b, a], 0., vec![0, 1, 2]),
                (vec![a, e, b], 1., vec![0, 1, 2]),
                (vec![a, c, d, e], 1., vec![0, 3]),
                (vec![a, c, d, e], 0.5, vec![0, 1, 3]),
                (vec![a, b, e], 0., vec![0, 2]),
            ] {
                let keep = $simplify(&points, tolerance).unwrap();
                assert_eq!(keep, expected);
                for pair in keep.windows(2) {
                    let seg = $segment::try_new(points[pair[0]], points[pair[1]]).unwrap();
                    assert!(
                        points[pair[0] + 1..pair[1]]
                            .iter()
                            .all(|&p| seg.distance(p) <= tolerance)
                    );
                }
            }
            for bad in [-1., f32::NAN, f32::INFINITY] {
                assert_eq!($simplify(&[], bad), Err(GeometryError::InvalidInput));
            }
            assert!($simplify(&[a + $v::X * f32::INFINITY], 0.).is_err());
        }};
    }
    cases!(Point2, Vector2, LineSegment2, simplify_polyline2);
    let zigzag: Vec<_> = (0..1024)
        .map(|i| Point2::new(i as f32, (i % 2) as f32))
        .collect();
    assert!(
        simplify_polyline2(&zigzag, 0.)
            .unwrap()
            .into_iter()
            .eq(0..zigzag.len())
    );
}

/// Compares intersections of unbounded lines and finite segments in the same frame.
#[test]
fn full_line_and_segment_geometry() {
    let o = Point2::ORIGIN;
    let p = Point2::new(1., 0.);
    let q = Point2::new(2., 0.);
    let line = Line2::try_new(o, Vector2::X).unwrap();
    let same = Line2::try_new(p, -Vector2::X).unwrap();
    assert_eq!(line.intersection(same), None);
    assert_eq!(
        line.intersection_with(&same),
        Some(LineIntersection::Line(line))
    );
    let other = Line2::try_new(p, Vector2::Y).unwrap();
    assert_eq!(
        other.intersection_with(&line),
        Some(LineIntersection::Point(p))
    );
    let parallel = Line2::try_new(Point2::new(0., 1.), Vector2::X).unwrap();
    assert!(!line.intersects_with(&parallel));
    let far = Line2::try_new(Point2::new(0., f32::MAX), Vector2::new(1., 0.5)).unwrap();
    assert!(line.intersects_with(&far));
    assert_eq!(line.intersection_with(&far), None);
    let s = LineSegment2::try_new(o, q).unwrap();
    let t = LineSegment2::try_new(q, p).unwrap();
    assert_eq!(s.intersection(t), None);
    for (a, b) in [(s, t), (t, s), (t, t)] {
        let Some(SegmentIntersection::Segment(overlap)) = a.intersection_with(&b) else {
            panic!()
        };
        assert_eq!(overlap.bounding_volume(), t.bounding_volume());
        assert!(a.intersects_with(&b));
    }
    let point = LineSegment2::try_new(p, p).unwrap();
    assert_eq!(
        s.intersection_with(&point),
        Some(SegmentIntersection::Point(p))
    );
    let cross = LineSegment2::try_new(Point2::new(1., -1.), Point2::new(1., 1.)).unwrap();
    assert_eq!(
        cross.intersection_with(&s),
        Some(SegmentIntersection::Point(p))
    );
    assert!(!point.intersects_with(&LineSegment2::try_new(o, o).unwrap()));
}

/// Exercises the point-like limit of a zero-length segment.
#[test]
fn collapsed_segment_properties() {
    let p = Point2::new(f32::MAX, 0.);
    let s = LineSegment2::try_new(p, p).unwrap();
    assert_eq!(s.centroid(), p);
    assert_eq!(s.bounding_volume().unwrap().max(), p);
    assert_eq!(
        s.support_point(UnitVector2::try_new(Vector2::Y).unwrap()),
        Some(p)
    );
    let s = LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., 2.)).unwrap();
    assert_eq!(s.centroid(), Point2::new(0., 1.));
    assert_eq!(
        s.support_point(UnitVector2::try_new(Vector2::X).unwrap()),
        Some(s.start())
    );
}

/// Compares query adapters while preserving distinct line, ray and segment parameter domains.
#[test]
fn path_adapters_keep_domains() {
    let segment = LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., 2.)).unwrap();
    let across = Ray2::try_new(Point2::new(-1., 1.), Vector2::X).unwrap();
    assert_eq!(segment.ray_cast(across), Some(1.));
    assert_eq!(across.try_transform(&Isometry2::IDENTITY), Some(across));
    assert_eq!(
        Line2::try_new(Point2::ORIGIN, Vector2::X)
            .unwrap()
            .distance_to(&Point2::new(-1., 2.)),
        2.
    );
}

/// Distinguishes isolated crossings from a collinear interval of intersection.
#[test]
fn planar_intersections_distinguish_points_from_overlaps() {
    let behind = LineSegment2::try_new(Point2::new(-4., 0.), Point2::new(-1., 0.)).unwrap();
    assert_eq!(behind.length(), 3.);
    assert_eq!(
        behind.ray_intersection(Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap()),
        None
    );
    let a = Point2::new(0., 1.);
    let b = Point2::new(2., 1.);
    let mid = Point2::new(1., 1.);
    let v = Point2::new(1., 0.);
    let line = Line2::try_new(a, Vector2::X).unwrap();
    assert_eq!(
        line.intersection(Line2::try_new(v, Vector2::Y).unwrap()),
        Some(mid)
    );
    assert_eq!(line.intersection(line), None);
    let s = LineSegment2::try_new(a, b).unwrap();
    assert_eq!(
        s.intersection(LineSegment2::try_new(v, mid).unwrap()),
        Some(mid)
    );
    assert_eq!(s.intersection(LineSegment2::try_new(a, mid).unwrap()), None);
    assert_eq!(
        s.intersection(LineSegment2::try_new(mid, mid).unwrap()),
        Some(mid)
    );
    assert_eq!(
        s.ray_intersection(Ray2::try_new(Point2::new(-1., 1.), Vector2::X).unwrap()),
        Some(1.)
    );
}

/// Checks projections before, within and beyond a finite path's parameter range.
#[test]
fn projection_respects_parameter_domains() {
    let a = Point2::ORIGIN;
    let p = Point2::new(-2., 3.);
    let line = Line2::try_new(a, Vector2::X).unwrap();
    let ray = Ray2::try_new(a, 2. * Vector2::X).unwrap();
    let segment = LineSegment2::try_new(a, Point2::new(1., 0.)).unwrap();
    assert_eq!(line.closest_point(p), Point2::new(-2., 0.));
    assert_eq!(line.distance(p), 3.);
    assert_eq!(ray.closest_point(p), a);
    assert_eq!(ray.at(2.), Some(Point2::new(2., 0.)));
    assert_eq!(ray.at(-1.), None);
    assert_eq!(segment.closest_point(Point2::new(2., 3.)), segment.end());
    assert_eq!(segment.at(0.5), Some(Point2::new(0.5, 0.)));
    assert_eq!(segment.at(1.1), None);
}

/// Uses finite extreme coordinates and a collapsed segment as valid construction inputs.
#[test]
fn coincident_and_extreme_endpoints_are_valid() {
    let o = Point2::ORIGIN;
    let p = Point2::new(f32::MAX, 0.);
    let s = LineSegment2::try_new(Point2::new(-f32::MAX, 0.), p).unwrap();
    assert_eq!(s.closest_point(o), o);
    assert_eq!(LineSegment2::try_new(o, o).unwrap().closest_point(p), o);
    assert!(Ray2::try_new(p, Vector2::ZERO).is_none());
    assert!(Line2::try_new(p, Vector2::splat(f32::NAN)).is_none());
    assert!(LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., f32::INFINITY)).is_none());
}
