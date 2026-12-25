//! Shape queries use prepared geometry. Owned constructor inputs are copied outside timing.
//!
//! A trait case uses `Type/method/Trait` with an optional operand suffix.
//! Qualified calls keep the measured operation unambiguous when a type also
//! has an inherent method with the same name.
//!
//! The vector `distance_to` cases exercise the geometry trait. Compare them
//! with inherent vector operations in the math suite using the same dimension.

use criterion::{BatchSize, Criterion};
use std::hint::black_box as bb;
use vonk_geometry::{
    Aabb2, BoundingVolume, Capsule2, Centroid, Circle, ClosestPoint, Contains, ConvexPolygon,
    Distance, Ellipse, Intersection, Intersects, Line2, LineSegment2, Obb2, Polygon, Quad2, Ray2,
    RayCast, SampleInterior, SampleSurface, ShapeCast, SignedDistance, SupportMap, Transformable,
    Triangle2,
};
use vonk_math::{Interval, Isometry2, Point2, Rotation2, UnitInterval, UnitVector2, Vector2};

macro_rules! capabilities {
    ($c:ident,$ty:ident,$value:expr,$($op:ident::$method:ident($($arg:expr),*) $([$case:literal])?),+ $(,)?) => {{
        let value:&$ty=&$value;
        let mut group=$c.benchmark_group(stringify!($ty));
        $(
            let id=concat!(stringify!($method),"/",stringify!($op) $(,"_",$case)?);
            bench!(group,id,$op::$method(bb(value),$(bb($arg)),*));
        )+
    }};
}

macro_rules! methods {
    ($group:ident, $value:expr, $($method:ident($($arg:expr),*)),+ $(,)?) => {
        $(bench!($group, stringify!($method), bb($value).$method($(bb($arg)),*));)+
    };
}

macro_rules! shape {
    ($c:ident, $ty:ident($($input:expr),+), $($method:ident($($arg:expr),*)),+ $(,)?) => {{
        let value = $ty::try_new($($input),+).unwrap();
        let mut group = $c.benchmark_group(stringify!($ty));
        bench!(group, "try_new", $ty::try_new($(bb($input)),+));
        methods!(group, value, $($method($($arg),*)),+);
    }};
}

macro_rules! dimension {
    ($c:ident,$o:ident,$a:ident,$b:ident,$d:ident,$h:ident,$pose:ident,
     $line:ident,$ray:ident,$segment:ident,$tri:ident,$quad:ident,$aabb:ident,$obb:ident,
     $ball:ident,$ell:ident,$cap:ident,$measure:ident,$face_query:ident($query:expr),
     $point:ident,$unit:ident,$surface:expr,$interior:expr) => {{
        let p = $a + $h;
        let r = $ray::try_new($a, -$d).unwrap();
        let s = $segment::try_new($o, $a).unwrap();
        let corner = $a + ($b - $o);
        let bounds = $aabb::try_new($o, corner).unwrap();
        let ball = $ball::try_new($a, 1.).unwrap();
        let rotation = $pose.rotation;
        let dir = $unit::try_new($h).unwrap();
        let (surface, interior) = ($surface, $interior);
        let source = $aabb::try_new($o, $o + $h).unwrap();
        let target = $aabb::try_new($o + $h * 2., $o + $h * 3.).unwrap();
        let travel = $h * 2.;
        let moving = $ball::try_new($o, 0.5).unwrap();
        let fixed = $ball::try_new($o + travel, 0.5).unwrap();
        let wide = travel.to_array().map(f64::from);
        {
            let mut boxes = $c.benchmark_group(stringify!($aabb));
            bench!(
                boxes,
                "shape_cast_f64",
                bb(source).shape_cast_f64(bb(&target), bb(wide))
            );
        }
        {
            let mut balls = $c.benchmark_group(stringify!($ball));
            bench!(
                balls,
                "shape_cast_f64",
                bb(moving).shape_cast_f64(bb(&fixed), bb(wide))
            );
        }
        capabilities!(
            $c,
            $point,
            $o,
            Distance::distance_to(&p),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $line,
            $line::try_new($o, $d).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $ray,
            r,
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $segment,
            s,
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $tri,
            $tri::try_new($o, $a, $b).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $quad,
            $quad::try_new($o, $a, corner, $b).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            Transformable::try_transform(&$pose)
        );
        capabilities!(
            $c,
            $aabb,
            source,
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Contains::contains_target(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose),
            SignedDistance::signed_distance(p),
            Contains::contains_target(&target)["box"],
            Distance::distance_to(&target)["box"],
            Intersects::intersects_with(&target),
            Intersection::intersection_with(&target),
            ShapeCast::shape_cast(&target, travel),
            SampleSurface::sample_surface(surface),
            SampleInterior::sample_interior(interior)
        );
        capabilities!(
            $c,
            $obb,
            $obb::try_new($o, $h, rotation).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Contains::contains_target(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose),
            SignedDistance::signed_distance(p)
        );
        capabilities!(
            $c,
            $ball,
            moving,
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Contains::contains_target(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose),
            SignedDistance::signed_distance(p),
            Contains::contains_target(&fixed)["ball"],
            Distance::distance_to(&fixed)["ball"],
            Intersects::intersects_with(&fixed),
            ShapeCast::shape_cast(&fixed, travel),
            SampleSurface::sample_surface(surface),
            SampleInterior::sample_interior(interior)
        );
        capabilities!(
            $c,
            $ell,
            $ell::try_new($o, $h).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Contains::contains_target(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir)
        );
        capabilities!(
            $c,
            $cap,
            $cap::try_new(s, 1.).unwrap(),
            ClosestPoint::closest_point(p),
            Distance::distance_to(&p),
            Contains::contains_target(&p),
            RayCast::ray_cast(r),
            Centroid::centroid(),
            BoundingVolume::bounding_volume(),
            SupportMap::support_point(dir),
            Transformable::try_transform(&$pose),
            SignedDistance::signed_distance(p)
        );
        shape!(
            $c,
            $line($o, $d),
            origin(),
            direction(),
            at(2.),
            closest_point(p),
            distance(p),
            transformed($pose)
        );
        shape!(
            $c,
            $ray($o, $d),
            origin(),
            direction(),
            at(2.),
            closest_point(p),
            distance(p),
            transformed($pose)
        );
        shape!(
            $c,
            $segment($o, $a),
            start(),
            end(),
            at(0.5),
            length(),
            closest_point(p),
            distance(p),
            transformed($pose)
        );
        shape!(
            $c,
            $tri($o, $a, $b),
            vertices(),
            area(),
            closest_point(p),
            distance(p),
            transformed($pose),
            $face_query($query)
        );
        shape!(
            $c,
            $quad($o, $a, corner, $b),
            triangles(),
            area(),
            closest_point(p),
            distance(p),
            transformed($pose),
            $face_query($query)
        );
        shape!(
            $c,
            $aabb($o, corner),
            try_expanded(0.25),
            intersects_ray(r),
            min(),
            max(),
            center(),
            half_extents(),
            contains(p),
            intersects(bounds),
            closest_point(p),
            distance(p),
            ray_intersection(r),
            transformed($pose)
        );
        let points = [$o, $a, $b, corner];
        let mut group = $c.benchmark_group(stringify!($aabb));
        bench!(group, "from_points", $aabb::from_points(bb(&points)));
        group.finish();
        shape!(
            $c,
            $obb($o, $h, rotation),
            center(),
            half_extents(),
            rotation(),
            contains(p),
            closest_point(p),
            distance(p),
            ray_intersection(r),
            transformed($pose)
        );
        shape!(
            $c,
            $ball($o, 1.),
            center(),
            radius(),
            contains(p),
            intersects(ball),
            closest_point(p),
            distance(p),
            ray_intersection(r),
            transformed($pose),
            $measure()
        );
        shape!(
            $c,
            $ell($o, $h),
            center(),
            radii(),
            contains(p),
            closest_point(p),
            distance(p),
            ray_intersection(r),
            $measure()
        );
        shape!(
            $c,
            $cap(s, 1.),
            axis(),
            radius(),
            contains(p),
            closest_point(p),
            distance(p),
            ray_intersection(r),
            transformed($pose)
        );
    }};
}

/// Registers geometric property, sampling and query measurements by shape family.
pub(super) fn benchmarks(c: &mut Criterion) {
    let a = Vector2::new(3.25, -4.5);
    let b = Vector2::new(-1.0, 2.0);
    let mut group = c.benchmark_group("Vector2");
    bench!(group, "distance_to", Distance::distance_to(&bb(a), &bb(b)));
    group.finish();

    let u = UnitInterval::try_new(0.375).unwrap();
    let interval = Interval::try_new(0., 2.).unwrap();
    let rhs = Interval::try_new(1., 3.).unwrap();
    capabilities!(
        c,
        Interval,
        interval,
        Contains::contains_target(&1.),
        ClosestPoint::closest_point(3.),
        Distance::distance_to(&3.),
        Centroid::centroid(),
        Contains::contains_target(&rhs)["interval"],
        Distance::distance_to(&rhs)["interval"],
        Intersects::intersects_with(&rhs),
        Intersection::intersection_with(&rhs)
    );
    let o = Point2::ORIGIN;
    let a = Point2::new(2., 0.);
    let b = Point2::new(0., 2.);
    let d = Vector2::X;
    let h = Vector2::new(1., 2.);
    let pose = Isometry2::new(h, Rotation2::IDENTITY);
    dimension!(
        c,
        o,
        a,
        b,
        d,
        h,
        pose,
        Line2,
        Ray2,
        LineSegment2,
        Triangle2,
        Quad2,
        Aabb2,
        Obb2,
        Circle,
        Ellipse,
        Capsule2,
        area,
        contains(o),
        Point2,
        UnitVector2,
        u,
        [u; 2]
    );

    let line = Line2::try_new(o, d).unwrap();
    let vertical = Line2::try_new(a, Vector2::Y).unwrap();
    capabilities!(
        c,
        Line2,
        line,
        Intersects::intersects_with(&vertical),
        Intersection::intersection_with(&vertical)
    );
    let mut group = c.benchmark_group("Line2");
    methods!(group, line, intersection(vertical));
    group.finish();
    let diagonal = LineSegment2::try_new(a, b).unwrap();
    let other = LineSegment2::try_new(o, Point2::new(2., 2.)).unwrap();
    let ray = Ray2::try_new(o, h).unwrap();
    capabilities!(
        c,
        LineSegment2,
        diagonal,
        Intersects::intersects_with(&other),
        Intersection::intersection_with(&other),
        RayCast::ray_cast(ray)
    );
    let mut group = c.benchmark_group("LineSegment2");
    methods!(group, diagonal, intersection(other), ray_intersection(ray));
    group.finish();
    let ray = Ray2::try_new(Point2::new(-1., 1.), d).unwrap();
    let tri = Triangle2::try_new(o, a, b).unwrap();
    let quad = Quad2::try_new(o, a, other.end(), b).unwrap();
    capabilities!(c, Triangle2, tri, Contains::contains_target(&o));
    capabilities!(c, Quad2, quad, Contains::contains_target(&o));
    let mut group = c.benchmark_group("Triangle2");
    methods!(group, tri, ray_intersection(ray));
    group.finish();
    let mut group = c.benchmark_group("Quad2");
    methods!(group, quad, ray_intersection(ray));
    group.finish();
    collections(c);
}

macro_rules! owned {
    ($c:ident,$ty:ident,$setup:expr,$build:expr,$($method:ident($($arg:expr),*)),+ $(,)?) => {{
        let mut group=$c.benchmark_group(stringify!($ty));
        let build=$build;
        let value=build($setup).unwrap();
        group.bench_function("try_new",|b|{
            b.iter_batched_ref(|| Some($setup), |input|build(bb(input.take().unwrap())),BatchSize::SmallInput)
        });
        methods!(group,&value,$($method($($arg),*)),+);
    }};
}

/// Measures queries on geometry containing multiple faces or vertices.
fn collections(c: &mut Criterion) {
    let ring = vec![
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 1.),
        Point2::new(0., 1.),
    ];
    let p = Point2::new(3., 2.);
    let motion = Isometry2::new(Vector2::X, Rotation2::IDENTITY);
    let planar_ray = Ray2::try_new(p, Vector2::new(-1., -1.)).unwrap();
    let dir = UnitVector2::try_new(Vector2::X).unwrap();
    capabilities!(
        c,
        Polygon,
        Polygon::try_new(ring.clone()).unwrap(),
        ClosestPoint::closest_point(p),
        Distance::distance_to(&p),
        Contains::contains_target(&p),
        RayCast::ray_cast(planar_ray),
        Centroid::centroid(),
        BoundingVolume::bounding_volume(),
        Transformable::try_transform(&motion)
    );
    capabilities!(
        c,
        ConvexPolygon,
        ConvexPolygon::try_new(ring.clone()).unwrap(),
        ClosestPoint::closest_point(p),
        Distance::distance_to(&p),
        Contains::contains_target(&p),
        RayCast::ray_cast(planar_ray),
        Centroid::centroid(),
        BoundingVolume::bounding_volume(),
        Transformable::try_transform(&motion),
        SupportMap::support_point(dir)
    );
    let window = ConvexPolygon::try_new(ring.clone()).unwrap();
    c.bench_function("ConvexPolygon/try_from_points", |b| {
        b.iter(|| ConvexPolygon::try_from_points(bb(&ring)))
    });
    owned!(
        c,
        Polygon,
        ring.clone(),
        Polygon::try_new,
        triangulate(),
        clip_by(&window),
        vertices(),
        area(),
        contains(p),
        closest_point(p),
        distance(p),
        ray_intersection(planar_ray),
        transformed(motion)
    );
    owned!(
        c,
        ConvexPolygon,
        ring.clone(),
        ConvexPolygon::try_new,
        minimum_area_rectangle(),
        vertices(),
        area(),
        contains(p),
        closest_point(p),
        distance(p),
        ray_intersection(planar_ray),
        transformed(motion)
    );
}
