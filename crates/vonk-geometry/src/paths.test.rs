//! Coincident paths and overlapping segments exercise the distinction between
//! a unique crossing and an intersection with positive extent.
//!
//! A nonzero plane distance can narrow to signed zero. Side tests therefore
//! check the sign before narrowing, including at the extremes of a box.

#[test]
fn directed_paths_distinguish_crossings_from_coincidence() {
    use vonk_geometry::*;
    use vonk_math::*;
    macro_rules! paths {
        ($p:ident,$v:ident,$line:ident,$ray:ident,$seg:ident,$iso:ident,$rotation:ident,$distance:expr) => {{
            let (x, y) = ($v::X, $v::Y);
            let zero = $p::ORIGIN;
            let q = zero + 0.5 * $v::ONE;
            let start = q - 1.5 * x;
            let pose = $iso::new(y, $rotation::IDENTITY);
            let line = $line::try_new(start, x).unwrap();
            let ray = $ray::try_new(start, x).unwrap();
            assert!($line::try_new(start, $v::ZERO).is_none());
            assert!($ray::try_new(start, $v::ZERO).is_none());
            assert_eq!($ray::try_new(start, 2. * x).unwrap().direction(), x);
            assert_eq!($line::try_new(start, 2. * x).unwrap().direction(), x);
            assert_eq!(line.at(-1.), Some(start - x));
            assert_eq!(ray.at(-1.), None);
            assert_eq!(line.closest_point(start - x), start - x);
            assert_eq!(ray.closest_point(start - x), start);
            assert_eq!(line.origin(), start);
            assert_eq!(line.direction(), x);
            assert_eq!(line.at(1.), Some(start + x));
            assert_eq!(line.closest_point(q), q);
            assert_eq!(line.closest_point(q + y), q);
            assert_eq!(line.distance(q), 0.);
            assert_eq!(line.distance(q + y), 1.);
            assert_eq!(line.transformed($iso::IDENTITY), Some(line));
            assert_eq!(line.transformed(pose).unwrap().origin(), start + y);
            assert_eq!(ray.origin(), start);
            assert_eq!(ray.direction(), x);
            assert_eq!(ray.at(1.), Some(start + x));
            assert_eq!(ray.closest_point(q), q);
            assert_eq!(ray.distance(q), 0.);
            assert_eq!(ray.distance(start - x), 1.);
            assert_eq!(ray.transformed($iso::IDENTITY), Some(ray));
            assert_eq!(ray.transformed(pose).unwrap().origin(), start + y);
            let segment = $seg::try_new(zero, zero + 2. * x).unwrap();
            assert_eq!(segment.start(), zero);
            assert_eq!(segment.end(), zero + 2. * x);
            assert_eq!(segment.length(), 2.);
            assert_eq!(segment.at(0.5), Some(zero + x));
            assert_eq!(segment.at(1.5), None);
            assert_eq!(segment.closest_point(q), zero + 0.5 * x);
            assert_eq!(segment.closest_point(zero + 3. * x), zero + 2. * x);
            assert_eq!(segment.distance(q), $distance);
            assert_eq!(segment.transformed($iso::IDENTITY), Some(segment));
            assert_eq!(segment.transformed(pose).unwrap().end(), zero + 2. * x + y);
        }};
    }
    paths!(
        Point2,
        Vector2,
        Line2,
        Ray2,
        LineSegment2,
        Isometry2,
        Rotation2,
        0.5
    );
    paths!(
        Point3,
        Vector3,
        Line3,
        Ray3,
        LineSegment3,
        Isometry3,
        Rotation3,
        0.5_f32.sqrt()
    );
    let a = Line2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    let b = Line2::try_new(Point2::ORIGIN, Vector2::Y).unwrap();
    assert_eq!(a.intersection(b), Some(Point2::new(0., 0.5)));
    assert_eq!(a.intersection(a), None);
    let s = LineSegment2::try_new(Point2::ORIGIN, Point2::new(2., 0.)).unwrap();
    let start = Point2::new(1., -1.);
    let vertical = LineSegment2::try_new(start, Point2::new(1., 1.)).unwrap();
    assert_eq!(s.intersection(vertical), Some(Point2::new(1., 0.)));
    assert_eq!(s.intersection(s), None);
    assert_eq!(
        s.ray_intersection(Ray2::try_new(start, Vector2::Y).unwrap()),
        Some(1.)
    );
    assert_eq!(
        s.ray_intersection(Ray2::try_new(start, Vector2::X).unwrap()),
        None
    );
    assert_eq!(
        Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap().origin(),
        Point2::ORIGIN
    );
}

#[test]
fn plane_range_and_hit_preserve_signed_orientation() {
    use vonk_geometry::*;
    use vonk_math::*;
    let q = Point3::new(0.5, 0.5, 0.5);
    let x = Vector3::X;
    let p = Plane::try_new(Point3::ORIGIN, x).unwrap();
    assert!(Plane::try_new(Point3::ORIGIN, Vector3::ZERO).is_none());
    assert_eq!(p.normal(), x);
    assert_eq!(p.signed_distance(q), 0.5);
    assert_eq!(p.signed_distance_f64(q), 0.5);
    assert_eq!(p.signed_distance_f64(q - x), -0.5);
    assert_eq!(
        p.signed_distance_range(
            Aabb3::try_new(Point3::ORIGIN, Point3::ORIGIN + Vector3::ONE).unwrap()
        ),
        [0., 1.]
    );
    assert_eq!(p.closest_point(q), Point3::new(0., 0.5, 0.5));
    assert_eq!(
        p.ray_intersection(Ray3::try_new(q - 1.5 * x, x).unwrap()),
        Some(1.)
    );
    assert_eq!(p.ray_intersection(Ray3::try_new(q, x).unwrap()), None);
    assert_eq!(
        p.transformed(Isometry3::IDENTITY)
            .unwrap()
            .signed_distance(q),
        0.5
    );
    assert_eq!(
        p.transformed(Isometry3::new(x, Rotation3::IDENTITY))
            .unwrap()
            .signed_distance(q),
        -0.5
    );
}

use vonk_geometry::{
    Aabb3, BoundingVolume, Centroid, ClosestPoint, Distance, GeometryError, Intersection,
    Intersects, Line2, Line3, LineIntersection, LineSegment2, LineSegment3, Plane,
    PlaneIntersection, Ray2, Ray3, RayCast, RayPlaneIntersection, SegmentIntersection,
    SignedDistance, SupportMap, Transformable, simplify_polyline2, simplify_polyline3,
};
use vonk_math::{Isometry3, Point2, Point3, Rotation3, UnitVector2, UnitVector3, Vector2, Vector3};

const TOLERANCE: f64 = 4. * f64::EPSILON;

/// Checks plane-side classification when signed distance narrows to a subnormal value.
#[test]
fn plane_distances_keep_subnormal_signs_and_extreme_corners() {
    let plane = Plane::try_new(Point3::ORIGIN, Vector3::new(f32::MAX, 1., 0.)).unwrap();
    let p = Point3::new(0., -f32::from_bits(1), 0.);
    assert_eq!(plane.signed_distance(p), 0.);
    let d = plane.signed_distance_f64(p);
    assert!(d < 0.);
    assert_eq!(
        plane.signed_distance_range(Aabb3::try_new(p, Point3::ORIGIN).unwrap()),
        [d, 0.]
    );
    assert!(
        plane
            .signed_distance_f64(Point3::new(f32::NAN, 0., 0.))
            .is_nan()
    );
    let plane = Plane::try_new(Point3::ORIGIN, Vector3::new(3., -4., 0.)).unwrap();
    let b = Aabb3::try_new(Point3::ORIGIN, Point3::new(5., 5., 1.)).unwrap();
    let [min, max] = plane.signed_distance_range(b);
    assert!((min + 4.).abs() <= TOLERANCE);
    assert!((max - 3.).abs() <= TOLERANCE);
}

/// Uses a straight polyline to distinguish projection roundoff from geometric deviation.
#[test]
fn zero_tolerance_ignores_roundoff_on_a_straight_chord() {
    let a = Point2::ORIGIN;
    let b = Point2::new(1., 0.);
    let c = Point2::new(49., 0.);
    assert_eq!(LineSegment2::try_new(a, c).unwrap().distance(b), 0.);
    assert_eq!(simplify_polyline2(&[a, b, c], 0.).unwrap(), [0, 2]);
    let a = Point3::ORIGIN;
    let b = Point3::new(1., 0., 1.);
    let c = Point3::new(49., 0., 49.);
    assert_eq!(LineSegment3::try_new(a, c).unwrap().distance(b), 0.);
    assert_eq!(simplify_polyline3(&[a, b, c], 0.).unwrap(), [0, 2]);
    let off = Point3::new(1., 2_f32.powi(-60), 1.);
    assert_eq!(simplify_polyline3(&[a, off, c], 0.).unwrap(), [0, 1, 2]);
    assert_eq!(simplify_polyline3(&[a, off, c], off.y).unwrap(), [0, 2]);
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
    cases!(Point3, Vector3, LineSegment3, simplify_polyline3);
    let zigzag: Vec<_> = (0..1024)
        .map(|i| Point3::new(i as f32, 0., (i % 2) as f32))
        .collect();
    assert!(
        simplify_polyline3(&zigzag, 0.)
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

/// Reverses the planes to check symmetry of the returned intersection geometry.
#[test]
fn plane_pair_geometry_in_both_orders() {
    let o = Point3::ORIGIN;
    let z = Plane::try_new(o, Vector3::Z).unwrap();
    let a = Plane::try_new(o, -Vector3::Z).unwrap();
    assert_eq!(z.intersection_with(&a), Some(PlaneIntersection::Plane(z)));
    let above = Plane::try_new(Point3::new(0., 0., 1.), Vector3::Z).unwrap();
    assert!(!z.intersects_with(&above));
    let x = Plane::try_new(Point3::new(2., 0., 0.), Vector3::X).unwrap();
    for (a, b) in [(x, above), (above, x)] {
        let Some(PlaneIntersection::Line(l)) = a.intersection_with(&b) else {
            panic!()
        };
        assert_eq!(l.distance(Point3::new(2., 3., 1.)), 0.);
    }
    for (v, expected) in [
        (Vector3::X, None),
        (
            Vector3::Z,
            Some(RayPlaneIntersection::Point(Point3::new(0., 0., 1.))),
        ),
        (-Vector3::Z, None),
    ] {
        let r = Ray3::try_new(o, v).unwrap();
        assert_eq!(r.intersection_with(&above), expected);
        assert_eq!(above.intersection_with(&r), expected);
        assert_eq!(r.intersects_with(&above), expected.is_some());
        assert_eq!(above.intersects_with(&r), expected.is_some());
        if v == Vector3::X {
            assert_eq!(r.intersection_with(&z), Some(RayPlaneIntersection::Ray(r)));
            assert_eq!(z.intersection_with(&r), r.intersection_with(&z));
            assert_eq!(z.ray_cast(r), None);
        }
    }
}

/// Exercises the point-like limit of a zero-length segment.
#[test]
fn collapsed_segment_properties() {
    let p = Point3::new(f32::MAX, 0., 0.);
    let s = LineSegment3::try_new(p, p).unwrap();
    assert_eq!(s.centroid(), p);
    assert_eq!(s.bounding_volume().unwrap().max(), p);
    assert_eq!(
        s.support_point(UnitVector3::try_new(Vector3::Z).unwrap()),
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
    let p = Point3::new(0., 0., -2.);
    let plane = Plane::try_new(Point3::ORIGIN, Vector3::Z).unwrap();
    let ray = Ray3::try_new(p, Vector3::Z).unwrap();
    assert_eq!(SignedDistance::signed_distance(&plane, p), -2.);
    assert_eq!(plane.distance_to(&p), 2.);
    assert_eq!(ClosestPoint::closest_point(&plane, p), Point3::ORIGIN);
    assert_eq!(plane.try_transform(&Isometry3::IDENTITY), Some(plane));
    let segment = LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., 2.)).unwrap();
    let across = Ray2::try_new(Point2::new(-1., 1.), Vector2::X).unwrap();
    assert_eq!(segment.ray_cast(across), Some(1.));
    assert_eq!(plane.ray_cast(ray), plane.ray_intersection(ray));
    assert_eq!(ray.try_transform(&Isometry3::IDENTITY), Some(ray));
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
    let o = Point3::ORIGIN;
    let p = Point3::new(f32::MAX, 0., 0.);
    let s = LineSegment3::try_new(Point3::new(-f32::MAX, 0., 0.), p).unwrap();
    assert_eq!(s.closest_point(o), o);
    assert_eq!(LineSegment3::try_new(o, o).unwrap().closest_point(p), o);
    assert!(Ray3::try_new(p, Vector3::ZERO).is_none());
    assert!(Line3::try_new(p, Vector3::splat(f32::NAN)).is_none());
    assert!(LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., f32::INFINITY)).is_none());
}

/// Separates intersections in front of the ray from parallel and backward cases.
#[test]
fn plane_distinguishes_forward_parallel_and_backward_hits() {
    let plane = Plane::try_new(Point3::new(0., 0., -2.), Vector3::Z).unwrap();
    let ray = |v| Ray3::try_new(Point3::ORIGIN, v).unwrap();
    assert_eq!(plane.ray_intersection(ray(-Vector3::Z)), Some(2.));
    assert_eq!(plane.ray_intersection(ray(Vector3::Z)), None);
    assert_eq!(plane.ray_intersection(ray(Vector3::X)), None);
    assert_eq!(plane.signed_distance(Point3::ORIGIN), 2.);
    assert_eq!(
        plane.closest_point(Point3::ORIGIN),
        Point3::new(0., 0., -2.)
    );
    assert!(Plane::try_new(Point3::ORIGIN, Vector3::ZERO).is_none());
    let pose = Isometry3::new(Vector3::Z, Rotation3::IDENTITY);
    assert_eq!(
        plane
            .transformed(pose)
            .unwrap()
            .signed_distance(Point3::ORIGIN),
        1.
    );
}
