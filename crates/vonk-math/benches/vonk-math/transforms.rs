//! Transform and affine operations on the same input geometry.
//!
//! Timing conversion separately from application lets callers estimate
//! the cost of converting once and reusing a map for many points.
//!
//! The point cases include translation. The direction cases isolate the linear
//! part of the same map.

use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{
    Affine2, Affine3, Matrix2, Matrix3, Normal2, Normal3, Radians, Transform2, Transform3,
    UnitQuaternion, Vector2, Vector3,
};

macro_rules! composition_cases {
    ($group:ident, $a:ident, $other:ident, $input:ident, $normal:ident, $rotation:ident, $scale:ident) => {
        bench!(
            $group,
            "transform_vector",
            $a().transform_vector(black_box($input))
        );
        bench!(
            $group,
            "transform_normal",
            $a().transform_normal(black_box($normal))
        );
        bench!($group, "then", $a().then(black_box($other)));
        bench!(
            $group,
            "then_translate",
            $a().then_translate(black_box($input))
        );
        bench!(
            $group,
            "pre_translate",
            $a().pre_translate(black_box($input))
        );
        bench!(
            $group,
            "then_rotate",
            $a().then_rotate(black_box($rotation))
        );
        bench!($group, "pre_rotate", $a().pre_rotate(black_box($rotation)));
        bench!($group, "then_scale", $a().then_scale(black_box($scale)));
        bench!($group, "pre_scale", $a().pre_scale(black_box($scale)));
    };
}

macro_rules! transform_cases {
    ($c:ident, $transform:ident, $affine:ident, $matrix:ident, $convert:ident,
     $point:ident, $direction:ident, $normal:ident, $input:expr, $rotation:expr, $scale:expr) => {{
        let input = $input;
        let normal = $normal::try_new(input).expect("finite nonzero normal");
        let translation = -input;
        let rotation = $rotation;
        let scale = $scale;
        let transform = $transform::new(translation, rotation, scale);
        let next = $transform::new(input, rotation, -scale);
        let a = || black_box(transform);
        let mut group = $c.benchmark_group(stringify!($transform));
        value_cases!(group, $transform, a);
        bench!(
            group,
            "new",
            $transform::new(
                black_box(translation),
                black_box(rotation),
                black_box(scale)
            )
        );
        bench!(group, "to_affine", a().to_affine());
        composition_cases!(group, a, next, input, normal, rotation, scale);
        bench!(group, stringify!($point), a().$point(black_box(input)));
        bench!(
            group,
            stringify!($direction),
            a().$direction(black_box(input))
        );
        group.finish();

        let affine = transform.to_affine();
        let other = $affine::new(affine.linear.transpose(), input);
        let singular = $affine::new($matrix::ZERO, translation);
        assert!(affine.try_inverse().is_some());
        assert!(singular.try_inverse().is_none());
        let a = || black_box(affine);
        let mut group = $c.benchmark_group(stringify!($affine));
        value_cases!(group, $affine, a);
        bench!(group, "from_transform", $affine::from(black_box(transform)));
        composition_cases!(group, a, other, input, normal, rotation, scale);
        bench!(
            group,
            "new",
            $affine::new(black_box(affine.linear), black_box(translation))
        );
        bench!(group, stringify!($convert), a().$convert());
        bench!(group, stringify!($point), a().$point(black_box(input)));
        bench!(
            group,
            stringify!($direction),
            a().$direction(black_box(input))
        );
        bench!(group, "mul_affine", a() * black_box(other));
        bench!(group, "try_inverse", a().try_inverse());
        bench!(
            group,
            "try_inverse",
            "singular",
            black_box(singular).try_inverse()
        );
        group.finish();
    }};
}

/// Registers transformation cases for planar and spatial inputs.
pub(super) fn benchmarks(c: &mut Criterion) {
    let angle = Radians::new(0.5);
    let point = Vector2::new(3.25, -4.5);
    let scale = Vector2::new(2.0, 0.75);
    transform_cases!(
        c,
        Transform2,
        Affine2,
        Matrix2,
        to_matrix3,
        transform_point2,
        transform_vector2,
        Normal2,
        point,
        angle,
        scale
    );
    let rotation = UnitQuaternion::try_from_axis_angle(Vector3::new(1.0, 2.0, -3.0), angle)
        .expect("finite nonzero axis");
    transform_cases!(
        c,
        Transform3,
        Affine3,
        Matrix3,
        to_matrix4,
        transform_point3,
        transform_vector3,
        Normal3,
        point.extend(7.0),
        rotation,
        scale.extend(-1.5)
    );
}
