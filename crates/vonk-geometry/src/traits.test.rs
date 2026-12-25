//! Generic bounds check operand pairs, dimensions and associated outputs.
//! Concrete calls check that importing traits preserves inherent method behavior.
//!
//! Point, vector and interval cases ensure that importing a query trait adds
//! the advertised operations to types defined in `vonk_math`.

use vonk_geometry::{
    Aabb2, BoundingVolume, Capsule2, Centroid, Circle, ClosestPoint, Contains, ConvexPolygon,
    Distance, Ellipse, Intersection, Intersects, Line2, LineIntersection, LineSegment2, Obb2,
    Polygon, Quad2, Ray2, RayCast, Rectangle, SampleInterior, SampleSurface, SegmentIntersection,
    ShapeCast, SignedDistance, SupportMap, Transformable, Triangle2,
};
use vonk_math::{Interval, Isometry2, Point2, Scalar, UnitInterval, UnitVector2, Vector2};

/// Compares generic query dispatch with corresponding concrete methods.
#[test]
fn generic_callers_match_family_methods() {
    macro_rules! query {
        ($s:expr,$p:expr) => {{
            let s = $s;
            assert_eq!(ClosestPoint::closest_point(&s, $p), s.closest_point($p));
            assert_eq!(s.distance_to(&$p), s.distance($p));
        }};
    }
    macro_rules! posed {
        ($s:expr,$p:expr,$t:expr) => {{
            let shape = $s;
            assert_eq!(shape.try_transform(&$t), shape.transformed($t));
            query!(shape, $p);
        }};
    }
    macro_rules! cast {
        ($s:expr,$p:expr,$t:expr,$r:expr) => {{
            let object = $s;
            assert_eq!(object.ray_cast($r), object.ray_intersection($r));
            posed!(object, $p, $t);
        }};
    }
    macro_rules! solid {
        ($s:expr,$p:expr,$t:expr,$r:expr) => {{
            let body = $s;
            assert_eq!(body.contains_target(&$p), body.contains($p));
            cast!(body, $p, $t, $r);
        }};
    }
    macro_rules! dimension {
        ($p:ident,$v:ident,$u:ident,$t:ident,$line:ident,$ray:ident,$seg:ident,$tri:ident,$quad:ident,$a:ident,$ball:ident,$ell:ident,$cap:ident) => {{
            let o = $p::ORIGIN;
            let (x, y) = (o + $v::X, o + $v::Y);
            let p = x + $v::Y;
            let r = $ray::try_new(o, $v::X).unwrap();
            let t = $t::IDENTITY;
            let s = $seg::try_new(x, y).unwrap();
            posed!($line::try_new(o, $v::X).unwrap(), p, t);
            posed!(r, p, t);
            posed!(s, p, t);
            cast!($tri::try_new(o, x, y).unwrap(), p, t, r);
            cast!($quad::try_new(o, x, p, y).unwrap(), p, t, r);
            let a = $a::try_new(o, p).unwrap();
            solid!(a, p, t, r);
            let oriented = a.transformed(t).unwrap();
            solid!(oriented, p, t, r);
            assert_eq!(oriented.bounding_volume(), Some(a));
            assert_eq!(oriented.centroid(), a.centroid());
            assert_eq!(oriented.signed_distance(p), 0.);
            let ball = $ball::try_new(x, 1.).unwrap();
            solid!(ball, p, t, r);
            assert_eq!(ball.centroid(), x);
            let capsule = $cap::try_new(s, 1.).unwrap();
            solid!(capsule, p, t, r);
            assert_eq!(capsule.centroid(), s.centroid());
            assert_eq!(capsule.bounding_volume().unwrap().min(), o - $v::splat(1.));
            let e = $ell::try_new(o, $v::splat(1.)).unwrap();
            assert_eq!(e.centroid(), o);
            query!(e, p);
            assert_eq!(e.ray_cast(r), e.ray_intersection(r));
            assert_eq!(e.contains_target(&p), e.contains(p));
            let d = $u::try_new($v::X).unwrap();
            assert_eq!(a.support_point(d), Some(x));
            assert_eq!(ball.support_point(d), Some(x + $v::X));
            assert_eq!(x.support_point(d), Some(x));
            assert_eq!(x.bounding_volume().unwrap().max(), x);
            assert_eq!(x.try_transform(&t), Some(x));
            assert_eq!(x.centroid(), x);
        }};
    }
    dimension!(
        Point2,
        Vector2,
        UnitVector2,
        Isometry2,
        Line2,
        Ray2,
        LineSegment2,
        Triangle2,
        Quad2,
        Aabb2,
        Circle,
        Ellipse,
        Capsule2
    );
}

/// Checks sampling input and output types through trait bounds.
#[test]
fn sampling_dimensions() {
    type U = UnitInterval;
    /// Requires matching sample and point types for an interior-sampling call.
    fn sample<
        S: SampleSurface<Sample = A, Point = P> + SampleInterior<Sample = B, Point = P>,
        A,
        B,
        P,
    >() {
    }
    sample::<Aabb2, U, [U; 2], Point2>();
    sample::<Circle, U, [U; 2], Point2>();
}

/// Checks that casts use the right vector dimension and normalized time type.
#[test]
fn typed_sweeps() {
    /// Calls the generic sweep with a shape as its own target.
    fn cast<S: ShapeCast<S, Vector = V>, V>(s: &S, v: V) -> Option<UnitInterval> {
        s.shape_cast(s, v)
    }
    let c = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    assert_eq!(cast(&c, Vector2::ZERO), UnitInterval::try_new(0.));
    /// Requires the specified shape and displacement types to form a valid cast pair.
    fn sweep<S: ShapeCast<S, Vector = V>, V>() {}
    sweep::<Circle, Vector2>();
    sweep::<Aabb2, Vector2>();
}

/// Checks the direction of binary query capabilities using ordered type pairs.
#[test]
fn ordered_pairs() {
    /// Requires the closed-set predicates and distance operation for a shape pair.
    fn closed<S: Contains<S> + Intersects<S> + Distance<S>>() {}
    /// Requires an intersection result of the expected geometry type.
    fn geometry<A: Intersects<B> + Intersection<B, Output = O>, B, O>() {}
    closed::<Interval>();
    closed::<Aabb2>();
    closed::<Circle>();
    geometry::<Interval, Interval, Interval>();
    geometry::<Aabb2, Aabb2, Aabb2>();
    geometry::<Line2, Line2, LineIntersection>();
    geometry::<LineSegment2, LineSegment2, SegmentIntersection>();
    let b = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let r = &b;
    assert!(r.contains_target(&b) && b.contains_target(&b) && r.contains_target(&b.center()));
}

/// Collects projection and distance through a shared point-query interface.
fn query<P: Copy, S: ClosestPoint<Point = P> + Distance<P>>(s: &S, p: P) -> (P, Scalar) {
    (s.closest_point(p), s.distance_to(&p))
}

/// Exercises trait calls with borrowed shapes without obscuring their inherent methods.
#[test]
fn borrowed_and_owned_queries_preserve_inherent_calls() {
    let s = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let p = Point2::new(3., 0.);
    assert_eq!(query(&s, p), (s.closest_point(p), s.distance(p)));
    let poly = Polygon::try_new(vec![
        Point2::ORIGIN,
        Point2::new(1., 0.),
        Point2::new(0., 1.),
    ])
    .unwrap();
    let q = Point2::new(-1., 0.);
    assert_eq!(query(&poly, q), (Point2::ORIGIN, 1.));
    assert_eq!(poly.vertices().len(), 3);
    struct Region(String);
    impl Contains<str> for Region {
        /// Provides a borrowed-string containment target for the ownership dispatch check.
        fn contains_target(&self, s: &str) -> bool {
            self.0.contains(s)
        }
    }
    assert!(Region("region".into()).contains_target("reg"));
}

macro_rules! check {
    ($ty:ty: $($bound:tt)*) => {{
        /// Checks that the generated capability bounds hold at compile time.
        fn requires<S:$($bound)*>(){}
        requires::<$ty>();
    }};
}

/// Checks the supported shape-query combinations through public trait bounds.
#[test]
fn public_query_matrix() {
    macro_rules! family {
        ($p:ty,$v:ty,$r:ty,$t:ty,$line:ty,$seg:ty,$tri:ty,$quad:ty,$a:ty,$b:ty,$ball:ty,$ell:ty,$($extra:ty),*)=>{
            check!($v: Distance<$v>);
            check!($p: Distance<$p> + Transformable<$t,Output=$p>);
            check!($a: Transformable<$t,Output=$b> + Intersects<$a>);
            check!($ball: Intersects<$ball>);
            check!($line: ClosestPoint<Point=$p> + Distance<$p> + Transformable<$t,Output=$line>);
            check!($r: ClosestPoint<Point=$p> + Distance<$p> + Transformable<$t,Output=$r>);
            check!($seg: ClosestPoint<Point=$p> + Distance<$p> + Transformable<$t,Output=$seg>);
            check!($tri: ClosestPoint<Point=$p> + Distance<$p> + RayCast<Ray=$r> + Transformable<$t,Output=$tri>);
            check!($quad: ClosestPoint<Point=$p> + Distance<$p> + RayCast<Ray=$r> + Transformable<$t,Output=$quad>);
            check!($ell: Contains<$p> + ClosestPoint<Point=$p> + Distance<$p> + RayCast<Ray=$r>);
            check!($a: Contains<$p> + ClosestPoint<Point=$p> + Distance<$p> + RayCast<Ray=$r>);
            $(check!($extra: Contains<$p> + ClosestPoint<Point=$p> + Distance<$p> + RayCast<Ray=$r> + Transformable<$t,Output=$extra>);)*
        }
    }
    family!(
        Point2,
        Vector2,
        Ray2,
        Isometry2,
        Line2,
        LineSegment2,
        Triangle2,
        Quad2,
        Rectangle,
        Obb2,
        Circle,
        Ellipse,
        Obb2,
        Circle,
        Capsule2,
        Polygon,
        ConvexPolygon
    );
    check!(LineSegment2: RayCast<Ray=Ray2>);
    check!(Triangle2: Contains<Point2>);
    check!(Quad2: Contains<Point2>);
    check!(Interval: Contains<Scalar> + ClosestPoint<Point=Scalar> + Distance<Scalar> + Intersection<Interval,Output=Interval>);
}

/// Checks which geometric properties each exported shape provides.
#[test]
fn property_matrix() {
    macro_rules! space{
        ($p:ty,$u:ty,$a:ty; $($ty:ty),+) => {$(
            check!($ty: BoundingVolume<Bounds=$a> + Centroid<Point=$p> + SupportMap<Point=$p,Direction=$u>);
        )+}
    }
    space!(Point2,UnitVector2,Aabb2;Point2,LineSegment2,Triangle2,Rectangle,Obb2,Circle,Ellipse,Capsule2,ConvexPolygon);
    check!(Quad2: BoundingVolume<Bounds=Aabb2> + Centroid<Point=Point2>);
    check!(Polygon: BoundingVolume<Bounds=Aabb2> + Centroid<Point=Point2>);
    check!(Interval: Centroid<Point=Scalar>);
    macro_rules! signed{($p:ty;$($ty:ty),+) => {$(check!($ty: SignedDistance<Point=$p>);)+}}
    signed!(Point2;Aabb2,Obb2,Circle,Capsule2);
}

mod points {
    use super::*;

    /// Compares point distance with the displacement between the queried points.
    #[test]
    fn point_distances_and_motion() {
        let p = Point2::new(1., 2.);
        assert_eq!(p.centroid(), p);
        assert_eq!(p.bounding_volume().unwrap().min(), p);
        assert_eq!(
            p.support_point(UnitVector2::try_new(Vector2::X).unwrap()),
            Some(p)
        );
        assert!(Point2::new(f32::NAN, 0.).bounding_volume().is_none());
        assert_eq!(Point2::ORIGIN.distance_to(&Point2::new(3., 4.)), 5.);
        assert_eq!(
            Point2::ORIGIN
                .try_transform(&Isometry2::new(Vector2::Y, vonk_math::Rotation2::IDENTITY)),
            Some(Point2::new(0., 1.))
        );
    }
}

mod numbers {
    use super::*;

    /// Checks the closed intersection semantics of two intervals through trait dispatch.
    #[test]
    fn closed_interval_pairs() {
        let a = Interval::try_new(1., 3.).unwrap();
        let b = Interval::try_new(3., 4.).unwrap();
        assert!(a.intersects_with(&b));
        assert_eq!(a.intersection_with(&b), Interval::try_new(3., 3.));
        assert!(a.contains_target(&a));
        assert!(!b.contains_target(&a));
        assert_eq!(b.distance_to(&Interval::try_new(0., 2.).unwrap()), 1.);
    }

    /// Queries positions below, within and above a closed interval.
    #[test]
    fn interval_point_queries() {
        assert_eq!(
            Interval::try_new(-f32::MAX, f32::MAX).unwrap().centroid(),
            0.
        );
        let a = Interval::try_new(-1., 1.).unwrap();
        assert!(a.contains_target(&1.));
        assert_eq!(a.closest_point(2.), 1.);
        assert_eq!(a.distance_to(&-3.), 2.);
        assert_eq!(a.intersection_with(&a), Some(a));
    }
}

mod vectors {

    #[test]
    fn vector_distance() {
        use vonk_geometry::Distance;
        use vonk_math::Vector2;
        assert_eq!(Vector2::X.distance_to(&Vector2::ZERO), 1.);
    }
}
