//! Closed boxes include grazing hits and stationary axes on a face.
//! Sweep fixtures distinguish exact endpoint contact from a miss rounded to one.

/// Checks that adjacent sweep times remain distinguishable before conversion to a unit fraction.
#[test]
fn wide_box_cast_preserves_nearby_times() {
    let a = Aabb2::try_new(Point2::from_array([0.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Aabb2::try_new(Point2::from_array([2.; 2]), Point2::from_array([3.; 2])).unwrap();
    assert_eq!(a.shape_cast_f64(&b, [2.00000001; 2]), Some(1. / 2.00000001));
    assert_eq!(a.shape_cast_f64(&b, [0.999999999; 2]), None);
}

use vonk_geometry::{
    Aabb2, BoundingVolume, Centroid, Contains, Distance, Intersection, Intersects, Obb2, Ray2,
    RayCast, Rectangle, SampleInterior, SampleSurface, ShapeCast, SignedDistance, SupportMap,
    Transformable,
};
use vonk_math::{Isometry2, Point2, Radians, Rotation2, UnitInterval, UnitVector2, Vector2};

macro_rules! box_queries {
    ($module:ident, $box:ident, $point:ident, $vector:ident, $ray:ident, $d:literal) => {
        mod $module {
            use super::*;

            /// Separates forward intersection from the ability to store a single-precision distance.
            #[test]
            fn closed_forward_hits_include_unrepresentable_distances() {
                let o = $point::ORIGIN;
                let b = $box::try_new(o, o + $vector::ONE).unwrap();
                let ray = |p, v| $ray::try_new(p, v).unwrap();
                assert!(b.intersects_ray(ray(o + $vector::ONE * 0.5, $vector::X)));
                assert!(b.intersects_ray(ray(o - $vector::X, $vector::X)));
                assert!(b.intersects_ray(ray(o - $vector::X, $vector::X + $vector::Y)));
                assert!(!b.intersects_ray(ray(o - $vector::X, -$vector::X)));
                let far = o + $vector::X * f32::MAX;
                let target = $box::try_new(far, far).unwrap();
                let r = ray(o - $vector::X * f32::MAX, $vector::X);
                assert_eq!(target.ray_intersection(r), None);
                assert!(target.intersects_ray(r));
            }

            /// Checks both extrema of each axis after rounding an expanded box.
            #[test]
            fn expansion_rounds_outward_on_every_face() {
                let square = |x: f32| {
                    $box::try_new($point::from_array([-x; $d]), $point::from_array([x; $d]))
                        .unwrap()
                };
                let b = square(1.);
                assert_eq!(b.try_expanded(0.), Some(b));
                assert_eq!(b.try_expanded(f64::EPSILON), Some(square(1_f32.next_up())));
                assert_eq!(square(f32::MAX).try_expanded(1.), None);
                for padding in [-1., f64::NAN, f64::INFINITY, f64::MAX] {
                    assert_eq!(b.try_expanded(padding), None);
                }
            }
        }
    };
}
box_queries!(box2, Aabb2, Point2, Vector2, Ray2, 2);

/// Uses a contact just outside the sweep to detect acceptance after narrowing time.
#[test]
fn sweep_rejects_miss_that_rounds_to_one() {
    let start = Point2::new(-1e-8, 0.);
    let a = Rectangle::try_new(start, start).unwrap();
    let b = Rectangle::try_new(Point2::new(1., 0.), Point2::new(2., 0.)).unwrap();
    assert_eq!(a.shape_cast(&b, Vector2::X), None);
}

/// Compares sample counts with the relative lengths of rectangle edges.
#[test]
fn unequal_edges_are_weighted_by_length() {
    let u = |x| UnitInterval::try_new(x).unwrap();
    let b = Rectangle::try_new(Point2::ORIGIN, Point2::new(1., 3.)).unwrap();
    let horizontal = (0..80)
        .filter(|&i| {
            let p = b.sample_surface(u((i as f32 + 0.5) / 80.)).unwrap();
            assert!(b.contains(p));
            p.y == 0. || p.y == 3.
        })
        .count();
    assert_eq!(horizontal, 20);
    assert_eq!(b.sample_interior([u(1.), u(0.)]), Some(Point2::new(1., 0.)));
    let point = Rectangle::try_new(Point2::ORIGIN, Point2::ORIGIN).unwrap();
    assert_eq!(point.sample_surface(u(0.)), None);
    assert_eq!(point.sample_interior([u(0.); 2]), None);
}

/// Exercises entry and exit on the boundaries of a finite translation.
#[test]
fn closed_slab_sweeps() {
    macro_rules! sweep {
        ($b:ty,$p:ident,$v:ident) => {
            let o = $p::ORIGIN;
            let x = $v::X;
            let y = $v::Y;
            let a = <$b>::try_new(o, o + x + y).unwrap();
            let b = <$b>::try_new(o + x * 3. + y, o + x * 4. + y).unwrap();
            assert_eq!(a.shape_cast(&b, x * 4.), UnitInterval::try_new(0.5));
            assert_eq!(a.shape_cast(&a, $v::ZERO), UnitInterval::try_new(0.));
            assert_eq!(a.shape_cast(&b, $v::ZERO), None);
            assert_eq!(a.shape_cast(&b, y), None);
            assert_eq!(a.shape_cast(&b, x * 2.), UnitInterval::try_new(1.));
            assert_eq!(a.shape_cast(&b, x * 2_f32.next_down()), None);
            assert_eq!(a.shape_cast(&b, x * f32::INFINITY), None);
            let c = <$b>::try_new(o + x * 3. + y * 3., o + x * 3. + y * 3.).unwrap();
            assert_eq!(a.shape_cast(&c, (x + y) * 2.), UnitInterval::try_new(1.));
            assert_eq!(a.shape_cast(&c, x * 1e20), None);
        };
    }
    sweep!(Aabb2, Point2, Vector2);
}

/// Checks closed containment and overlap for pairs of boxes.
#[test]
fn closed_box_pairs() {
    macro_rules! pairs {
        ($b:ty,$p:ident,$v:ident) => {
            let p = |x| $p::ORIGIN + $v::X * x;
            let a = <$b>::try_new(p(0.), p(2.)).unwrap();
            for (x, y, gap) in [
                (0., 2., 0.),
                (1., 1., 0.),
                (1., 3., 0.),
                (2., 4., 0.),
                (5., 6., 3.),
            ] {
                let b = <$b>::try_new(p(x), p(y)).unwrap();
                assert_eq!(a.contains_target(&b), y <= 2.);
                assert_eq!(a.distance_to(&b), gap);
                assert_eq!(b.distance_to(&a), gap);
                assert_eq!(a.intersects_with(&b), gap == 0.);
                assert_eq!(a.intersection_with(&b), <$b>::try_new(p(x), p(y.min(2.))));
                assert_eq!(a.intersection_with(&b), b.intersection_with(&a));
            }
        };
    }
    pairs!(Aabb2, Point2, Vector2);
}

/// Exercises support endpoints alongside distances on each side of the boundary.
#[test]
fn box_extrema_and_boundary_distance() {
    let b = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 4.)).unwrap();
    assert_eq!(b.bounding_volume(), Some(b));
    assert_eq!(b.centroid(), Point2::new(1., 2.));
    assert_eq!(b.signed_distance(b.center()), -1.);
    assert_eq!(b.signed_distance(Point2::new(5., 8.)), 5.);
    let o = b.transformed(Isometry2::IDENTITY).unwrap();
    assert_eq!(o.signed_distance(o.center()), -1.);
    let d = UnitVector2::try_new(Vector2::new(1., -2.)).unwrap();
    for p in [o.support_point(d), b.support_point(d)] {
        assert_eq!(p, Some(Point2::new(2., 0.)));
    }
    let flat = Rectangle::try_new(Point2::ORIGIN, Point2::new(0., 4.)).unwrap();
    assert_eq!(flat.signed_distance(flat.center()), 0.);
    let rot = Rotation2::try_new(Radians::from_degrees(45.)).unwrap();
    let o = Obb2::try_new(Point2::new(5., 2.), Vector2::new(2., 1.), rot).unwrap();
    let dir = UnitVector2::try_new(Vector2::X).unwrap();
    let support = o.support_point(dir).unwrap();
    let bounds = o.bounding_volume().unwrap();
    for x in [-2., 2.] {
        for y in [-1., 1.] {
            let p = o.center() + rot * Vector2::new(x, y);
            assert!(p.x <= support.x + 1e-6);
            assert!(bounds.contains(p));
        }
    }
}

/// Checks projections when the query coordinate is much larger than the box.
#[test]
fn distant_queries_still_project_onto_the_box() {
    let b = Obb2::try_new(Point2::ORIGIN, Vector2::ONE, Rotation2::IDENTITY).unwrap();
    assert_eq!(
        b.closest_point(Point2::new(f32::MAX, 0.)),
        Point2::new(1., 0.)
    );
}

/// Compares transformed box geometry with its enclosing axis-aligned bounds.
#[test]
fn enclosing_bounds_and_rigid_transforms() {
    assert!(Aabb2::from_points(&[Point2::ORIGIN, Point2::new(0., f32::NAN)]).is_none());
    let a = Point2::new(-1., 3.);
    let b = Point2::new(1., -1.);
    assert!(Aabb2::from_points(&[]).is_none());
    let bounds = Aabb2::from_points(&[a, b]).unwrap();
    assert_eq!(bounds.center(), Point2::new(0., 1.));
    assert_eq!(bounds.half_extents(), Vector2::new(1., 2.));
    let pose = Isometry2::new(Vector2::X, Rotation2::IDENTITY);
    let moved = bounds.transformed(pose).unwrap();
    assert_eq!(bounds.try_transform(&pose), Some(moved));
    assert_eq!(moved.try_transform(&Isometry2::IDENTITY), Some(moved));
    assert!(moved.contains(pose * a));
    let ray = Ray2::try_new(Point2::new(1., 4.), -Vector2::Y).unwrap();
    assert_eq!(moved.ray_intersection(ray), Some(1.));
}

/// Distinguishes a ray parallel to a slab inside its interval from a parallel miss.
#[test]
fn box_slab_boundaries_and_parallel_rays() {
    macro_rules! closed {
        ($p:ident, $v:ident, $b:ident, $r:ident, $pose:ident) => {{
            let o = $p::ORIGIN;
            let flat = $b::try_new(o, o + $v::Y).unwrap();
            for (origin, dir, expected) in [
                (o + $v::X, -$v::X, Some(1.)),
                (o + $v::Y, $v::Y, Some(0.)),
                (o - $v::X, -$v::X, None),
                (o + $v::Y * 2., $v::X, None),
            ] {
                let ray = $r::try_new(origin, dir).unwrap();
                assert_eq!(flat.ray_intersection(ray), expected);
                assert_eq!(flat.ray_cast(ray), expected);
                assert_eq!(
                    flat.transformed($pose::IDENTITY).unwrap().ray_cast(ray),
                    expected
                );
            }
            let corner = $r::try_new(o - $v::X + $v::Y, $v::X - $v::Y).unwrap();
            assert!(flat.ray_cast(corner).is_some());
            let huge = $b::try_new(o - $v::X * f32::MAX, o + $v::X * f32::MAX).unwrap();
            assert_eq!(
                huge.ray_cast($r::try_new(huge.min(), $v::X).unwrap()),
                Some(0.)
            );
        }};
    }
    closed!(Point2, Vector2, Rectangle, Ray2, Isometry2);
    let b = Rectangle::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let ray = |x, y| Ray2::try_new(Point2::new(x, y), Vector2::new(-0., 1.)).unwrap();
    assert_eq!(b.ray_intersection(ray(0., -1.)), Some(1.));
    assert_eq!(b.ray_intersection(ray(1., 1.)), Some(0.));
    assert_eq!(b.ray_intersection(ray(3., 1.)), None);
    assert_eq!(b.ray_intersection(ray(1., 3.)), None);
    assert!(b.intersects(Aabb2::try_new(b.max(), b.max()).unwrap()));
    assert!(Aabb2::try_new(b.max(), b.min()).is_none());
    assert_eq!(b.closest_point(Point2::new(-1., 4.)), Point2::new(0., 2.));
}

/// Uses a rotated frame to check oriented-box containment and projection.
#[test]
fn oriented_bounds_use_local_coordinates() {
    let r = Rotation2::try_new(Radians::from_degrees(90.)).unwrap();
    let b = Obb2::try_new(Point2::new(1., 0.), Vector2::new(2., 0.5), r).unwrap();
    assert!(b.contains(Point2::new(1., 1.)));
    assert!(!b.contains(Point2::new(2., 0.)));
    let square = Obb2::try_new(Point2::ORIGIN, Vector2::ONE, Rotation2::IDENTITY).unwrap();
    assert_eq!(square.distance(Point2::new(3., 0.)), 2.);
    assert!(Obb2::try_new(Point2::ORIGIN, -Vector2::ONE, Rotation2::IDENTITY).is_none());
}
