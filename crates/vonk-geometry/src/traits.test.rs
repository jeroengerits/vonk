//! Generic bounds check operand pairs, dimensions and associated outputs.
//! Concrete calls check that importing traits preserves inherent method behavior.
//!
//! Point, vector and interval cases ensure that importing a query trait adds
//! the advertised operations to types defined in `vonk_math`.

#[test]
fn disk_and_box_traits_distinguish_signed_distance_and_endpoint_contact() {
    use vonk_geometry::*;
    use vonk_math::*;
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let p = Point2::new(0.5, 0.25);
    let other = Circle::try_new(Point2::new(3., 0.), 1.).unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let shifted = Aabb2::try_new(Point2::new(1., -1.), Point2::new(3., 1.)).unwrap();
    let ray = Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap();
    assert_eq!(
        BoundingVolume::bounding_volume(&disk),
        Aabb2::try_new(Point2::new(-1., -1.), Point2::new(1., 1.))
    );
    assert_eq!(Centroid::centroid(&disk), Point2::ORIGIN);
    assert_eq!(Centroid::centroid(&other), Point2::new(3., 0.));
    assert_eq!(ClosestPoint::closest_point(&disk, p), p);
    assert_eq!(
        ClosestPoint::closest_point(&disk, other.center()),
        Point2::new(1., 0.)
    );
    assert!(Contains::contains_target(&disk, &p));
    assert!(!Contains::contains_target(&disk, &other.center()));
    assert_eq!(Distance::distance_to(&disk, &p), 0.);
    assert_eq!(Distance::distance_to(&disk, &other.center()), 2.);
    assert_eq!(
        Intersection::intersection_with(&bounds, &shifted),
        Aabb2::try_new(Point2::new(1., 0.), Point2::new(2., 1.))
    );
    assert!(!Intersects::intersects_with(&disk, &other));
    assert!(Intersects::intersects_with(&disk, &disk));
    assert_eq!(RayCast::ray_cast(&disk, ray), Some(1.));
    let u = UnitInterval::try_new(0.25).unwrap();
    assert_eq!(
        SampleInterior::sample_interior(&bounds, [u, UnitInterval::try_new(0.75).unwrap()]),
        Some(Point2::new(0.5, 1.5))
    );
    let edge = SampleSurface::sample_surface(&bounds, u).unwrap();
    assert!(bounds.contains(edge) && [edge.x, edge.y].iter().any(|&v| v == 0. || v == 2.));
    assert_eq!(
        ShapeCast::shape_cast(&disk, &other, Vector2::X)
            .unwrap()
            .get(),
        1.
    );
    assert_eq!(ShapeCast::shape_cast(&disk, &other, -Vector2::X), None);
    assert!(SignedDistance::signed_distance(&disk, p).approx_eq(5_f32.sqrt() / 4. - 1.));
    assert_eq!(
        SupportMap::support_point(&disk, UnitVector2::try_new(Vector2::X).unwrap()),
        Some(Point2::new(1., 0.))
    );
    assert_eq!(
        Transformable::try_transform(&disk, &Isometry2::IDENTITY),
        Some(disk)
    );
    assert_eq!(
        Transformable::try_transform(&disk, &Isometry2::new(3. * Vector2::X, Rotation2::IDENTITY)),
        Some(other)
    );
    let ball = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    assert!(SurfaceArea::surface_area(&ball).approx_eq(4. * PI));
    assert!(Volume::volume(&ball).approx_eq(4. * PI / 3.));
}

use vonk_geometry::{
    Aabb2, Aabb3, BoundingVolume, Capsule2, Capsule3, Centroid, Circle, ClosestPoint, Cone,
    Contains, ConvexPolygon, ConvexPolyhedron, Cylinder, Distance, Ellipse, Ellipsoid, Frustum,
    HeightField, Intersection, Intersects, Line2, Line3, LineIntersection, LineSegment2,
    LineSegment3, Obb2, Obb3, Plane, PlaneIntersection, Polygon, Quad2, Quad3, Ray2, Ray3, RayCast,
    RayPlaneIntersection, Rectangle, SampleInterior, SampleSurface, SegmentIntersection, ShapeCast,
    SignedDistance, Sphere, SupportMap, SurfaceArea, Transformable, Triangle2, Triangle3,
    TriangleMesh, Volume,
};
use vonk_math::{
    Interval, Isometry2, Isometry3, Matrix4, Point2, Point3, Rotation3, Scalar, UnitInterval,
    UnitVector2, UnitVector3, Vector2, Vector3, Vector4,
};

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
    dimension!(
        Point3,
        Vector3,
        UnitVector3,
        Isometry3,
        Line3,
        Ray3,
        LineSegment3,
        Triangle3,
        Quad3,
        Aabb3,
        Sphere,
        Ellipsoid,
        Capsule3
    );
    let axis = LineSegment3::try_new(Point3::ORIGIN, Point3::new(0., 0., 1.)).unwrap();
    let p = Point3::new(0., 0., 3.);
    let r = Ray3::try_new(p, -Vector3::Z).unwrap();
    solid!(
        Cylinder::try_new(axis, 1.).unwrap(),
        p,
        Isometry3::IDENTITY,
        r
    );
    solid!(Cone::try_new(axis, 1.).unwrap(), p, Isometry3::IDENTITY, r);
    let frustum = Frustum::try_new(Matrix4::IDENTITY).unwrap();
    assert_eq!(frustum.contains_target(&p), frustum.contains(p));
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
    sample::<Aabb3, [U; 2], [U; 3], Point3>();
    sample::<Sphere, [U; 2], [U; 3], Point3>();
    /// Requires the spatial surface sampler to accept two normalized coordinates.
    fn surface<S: SampleSurface<Sample = [U; 2], Point = Point3>>() {}
    surface::<Triangle3>();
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
    sweep::<Sphere, Vector3>();
    sweep::<Aabb3, Vector3>();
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
    closed::<Aabb3>();
    closed::<Circle>();
    closed::<Sphere>();
    geometry::<Interval, Interval, Interval>();
    geometry::<Aabb2, Aabb2, Aabb2>();
    geometry::<Aabb3, Aabb3, Aabb3>();
    geometry::<Line2, Line2, LineIntersection>();
    geometry::<LineSegment2, LineSegment2, SegmentIntersection>();
    geometry::<Plane, Ray3, RayPlaneIntersection>();
    geometry::<Ray3, Plane, RayPlaneIntersection>();
    geometry::<Plane, Plane, PlaneIntersection>();
    let b = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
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
    let s = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let p = Point3::new(3., 0., 0.);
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
    family!(
        Point3,
        Vector3,
        Ray3,
        Isometry3,
        Line3,
        LineSegment3,
        Triangle3,
        Quad3,
        Aabb3,
        Obb3,
        Sphere,
        Ellipsoid,
        Obb3,
        Sphere,
        Capsule3,
        Cylinder,
        Cone,
        ConvexPolyhedron
    );
    check!(Plane: ClosestPoint<Point=Point3> + Distance<Point3> + SignedDistance<Point=Point3> + RayCast<Ray=Ray3> + Transformable<Isometry3,Output=Plane>);
    check!(TriangleMesh: ClosestPoint<Point=Point3> + Distance<Point3> + RayCast<Ray=Ray3> + SurfaceArea + Transformable<Isometry3,Output=TriangleMesh>);
    check!(LineSegment2: RayCast<Ray=Ray2>);
    check!(Triangle2: Contains<Point2>);
    check!(Quad2: Contains<Point2>);
    check!(Frustum: Contains<Point3>);
    check!(Vector4: Distance<Vector4>);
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
    space!(Point3,UnitVector3,Aabb3;Point3,LineSegment3,Triangle3,Aabb3,Obb3,Sphere,Ellipsoid,Capsule3,Cylinder,Cone,ConvexPolyhedron);
    check!(Quad2: BoundingVolume<Bounds=Aabb2> + Centroid<Point=Point2>);
    check!(Quad3: BoundingVolume<Bounds=Aabb3> + Centroid<Point=Point3> + SurfaceArea);
    check!(Polygon: BoundingVolume<Bounds=Aabb2> + Centroid<Point=Point2>);
    check!(TriangleMesh: BoundingVolume<Bounds=Aabb3> + Centroid<Point=Point3>);
    check!(HeightField: BoundingVolume<Bounds=Aabb3>);
    check!(Interval: Centroid<Point=Scalar>);
    check!(Triangle3: SurfaceArea);
    check!(Ellipsoid: Volume);
    macro_rules! body{($($ty:ty),+) => {$(check!($ty: Volume + SurfaceArea);)+}}
    body!(
        Aabb3,
        Obb3,
        Sphere,
        Capsule3,
        Cylinder,
        Cone,
        ConvexPolyhedron
    );
    macro_rules! signed{($p:ty;$($ty:ty),+) => {$(check!($ty: SignedDistance<Point=$p>);)+}}
    signed!(Point2;Aabb2,Obb2,Circle,Capsule2);
    signed!(Point3;Aabb3,Obb3,Sphere,Capsule3);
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
        assert!(Point3::new(f32::NAN, 0., 0.).bounding_volume().is_none());
        assert_eq!(Point2::ORIGIN.distance_to(&Point2::new(3., 4.)), 5.);
        assert_eq!(Point3::ORIGIN.distance_to(&Point3::new(0., 0., 3.)), 3.);
        assert_eq!(
            Point3::ORIGIN.try_transform(&Isometry3::new(Vector3::Z, Rotation3::IDENTITY)),
            Some(Point3::new(0., 0., 1.))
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

    /// Uses one distance contract across planar and spatial inputs.
    #[test]
    fn generic_distance_across_dimensions() {
        use vonk_geometry::Distance;
        use vonk_math::{Vector2, Vector3, Vector4};
        assert_eq!(Vector2::X.distance_to(&Vector2::ZERO), 1.);
        assert_eq!(Vector3::Y.distance_to(&Vector3::ZERO), 1.);
        assert_eq!(Vector4::W.distance_to(&Vector4::ZERO), 1.);
    }
}
