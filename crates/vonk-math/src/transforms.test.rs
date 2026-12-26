//! Local scale, rotation and translation in 2D and 3D.
//!
//! The fixtures combine a nonuniform scale with a quarter turn so that
//! exchanging the order of those operations changes the result.
//!
//! Composing a stretch with an oblique rotation can introduce shear, so
//! the expected result includes the action of the full affine map.

const TOLERANCE: f32 = 1e-6;

macro_rules! transform_tests {
    ($transform:ident, $vector:ident, $point:ident, $direction:ident) => {
        /// Checks that default translation, rotation and scale together preserve a point.
        #[test]
        fn default_returns_identity() {
            assert_eq!($transform::default(), $transform::IDENTITY);
            assert_eq!($transform::IDENTITY.$point(INPUT), INPUT);
            assert_eq!($transform::IDENTITY.$direction(INPUT), INPUT);
        }

        /// Compares chained transformations with application in the order written.
        #[test]
        fn then_chains_mixed_maps_in_application_order() {
            let first = sample();
            let next = $transform::new($vector::X, Default::default(), SCALE);
            let expected = next.to_affine() * first.to_affine();
            assert_eq!(first.then(next), expected);
            assert_eq!(first.then(next.to_affine()), expected);
            assert_eq!(first.to_affine().then(next), expected);
            assert_eq!(first.then_scale(SCALE).then_translate($vector::X), expected);
        }

        /// Uses noncommuting operations to distinguish pre-rotation from output rotation.
        #[test]
        fn pre_and_then_rotate_on_opposite_sides_of_the_map() {
            let t = sample();
            let r = $transform::new($vector::ZERO, t.rotation, $vector::ONE).to_affine();
            let a = t.to_affine();
            assert_eq!(t.then_rotate(t.rotation), r * a);
            assert_eq!(t.pre_rotate(t.rotation), a * r);
            assert_eq!(a.then_rotate(t.rotation), r * a);
            assert_eq!(a.pre_rotate(t.rotation), a * r);
            assert_eq!(t.pre_scale(SCALE), a.pre_scale(SCALE));
            assert_eq!(t.pre_translate(INPUT), a.pre_translate(INPUT));
            assert_eq!(t.then_translate(INPUT), a.then_translate(INPUT));
        }

        /// Checks collapse in local coordinates before applying the rest of the transform.
        #[test]
        fn zero_scale_collapses_a_local_axis() {
            let mut transform = sample();
            transform.scale.x = 0.0;
            assert_eq!(transform.$point($vector::X), TRANSLATION);
            assert_eq!(transform.$direction($vector::X), $vector::ZERO);
            assert_eq!(transform.to_affine().try_inverse(), None);
        }

        // The local origin isolates translation regardless of scale or rotation.
        /// Applies the same offset to a point and a direction to distinguish their semantics.
        #[test]
        fn translation_moves_only_points() {
            let transform = sample();
            assert_eq!(transform.$point($vector::ZERO), TRANSLATION);
            assert_eq!(transform.$direction($vector::ZERO), $vector::ZERO);
        }

        /// Uses a point for which changing the order of local scale and rotation changes the result.
        #[test]
        fn points_apply_scale_then_rotation_then_translation() {
            assert!(sample().$point(INPUT).abs_diff_eq(POINT, super::TOLERANCE));
        }

        /// Checks local scaling and rotation without adding the positional offset.
        #[test]
        fn directions_apply_scale_then_rotation() {
            assert!(
                sample()
                    .$direction(INPUT)
                    .abs_diff_eq(DIRECTION, super::TOLERANCE)
            );
        }

        /// Compares the affine form on both translated and untranslated inputs.
        #[test]
        fn to_affine_preserves_points_and_directions() {
            let affine = sample().to_affine();
            assert!(affine.$point(INPUT).abs_diff_eq(POINT, super::TOLERANCE));
            assert!(
                affine
                    .$direction(INPUT)
                    .abs_diff_eq(DIRECTION, super::TOLERANCE)
            );
        }
    };
}

mod transform2 {
    use std::f32::consts::FRAC_PI_2;
    use vonk_math::{Radians, Transform2, Vector2};

    #[test]
    fn translation_order_moves_points_but_preserves_directions() {
        let turn = Transform2::new(Vector2::ZERO, Radians::new(FRAC_PI_2), Vector2::ONE);
        let offset = Transform2::new(Vector2::X, Radians::ZERO, Vector2::ONE);
        for (map, expected) in [
            (turn.then(offset), Vector2::new(3., 1.)),
            (offset.then(turn), Vector2::new(2., 2.)),
        ] {
            assert!(
                map.transform_point2(INPUT)
                    .abs_diff_eq(expected, super::TOLERANCE)
            );
            assert!(
                map.transform_vector2(INPUT)
                    .abs_diff_eq(Vector2::new(2., 1.), super::TOLERANCE)
            );
        }
    }

    #[test]
    fn signed_nonuniform_scales_round_trip_through_composed_affines() {
        let parent = Transform2::new(Vector2::Y, Radians::new(0.75), Vector2::new(-1., 1.5));
        for i in 0..10_000 {
            let p = Vector2::new((i % 100) as f32 / 100., (i / 100) as f32 / 100.);
            let child = Transform2::new(
                p,
                Radians::new(i as f32 / 512.),
                Vector2::new(0.5 + p.x, -1. - p.y),
            );
            let world = child.then(parent);
            let expected = parent.transform_point2(child.transform_point2(INPUT));
            let actual = world.transform_point2(INPUT);
            let restored = world.try_inverse().unwrap().transform_point2(actual);
            assert!(actual.abs_diff_eq(expected, super::TOLERANCE * 8.), "{i}");
            assert!(restored.abs_diff_eq(INPUT, super::TOLERANCE * 8.), "{i}");
        }
    }

    const TRANSLATION: Vector2 = Vector2::new(-3.0, 4.0);
    const SCALE: Vector2 = Vector2::new(2.0, 3.0);
    const INPUT: Vector2 = Vector2::new(1.0, -2.0);
    const DIRECTION: Vector2 = Vector2::new(6.0, 2.0);
    const POINT: Vector2 = Vector2::new(3.0, 6.0);

    /// Supplies a planar transform with distinguishable scale, rotation and translation.
    fn sample() -> Transform2 {
        Transform2::new(TRANSLATION, Radians::new(FRAC_PI_2), SCALE)
    }

    transform_tests!(Transform2, Vector2, transform_point2, transform_vector2);

    /// Checks the affine result when composition cannot be represented without shear.
    #[test]
    fn scaling_after_rotation_retains_shear() {
        let turn = Transform2::new(Vector2::ZERO, Radians::from_degrees(45.), Vector2::ONE);
        let map = turn.then_scale(Vector2::new(2., 1.));
        let x = map.transform_vector(Vector2::X);
        let y = map.transform_vector(Vector2::Y);
        assert!((x.dot(y) + 1.5).abs() < super::TOLERANCE);
    }

    // Unit scale and zero translation isolate the sign convention for rotation.
    /// Uses a negative planar angle to identify the clockwise direction.
    #[test]
    fn negative_rotation_turns_clockwise() {
        let transform = Transform2::new(Vector2::ZERO, Radians::new(-FRAC_PI_2), Vector2::ONE);
        let direction = transform.transform_vector2(Vector2::X);
        assert!(direction.abs_diff_eq(-Vector2::Y, super::TOLERANCE));
    }
}

mod transform3 {
    use std::f32::consts::FRAC_PI_2;
    use vonk_math::{Radians, Transform3, UnitQuaternion, Vector3};

    const TRANSLATION: Vector3 = Vector3::new(-3.0, 4.0, 5.0);
    const SCALE: Vector3 = Vector3::new(2.0, 3.0, -1.0);
    const INPUT: Vector3 = Vector3::new(1.0, -2.0, 2.0);
    const DIRECTION: Vector3 = Vector3::new(-2.0, -6.0, -2.0);
    const POINT: Vector3 = Vector3::new(-5.0, -2.0, 3.0);

    /// Supplies a spatial transform with nontrivial local and world components.
    fn sample() -> Transform3 {
        let rotation = UnitQuaternion::from_rotation_y(Radians::new(FRAC_PI_2));
        Transform3::new(TRANSLATION, rotation, SCALE)
    }

    transform_tests!(Transform3, Vector3, transform_point3, transform_vector3);

    // Reflecting local Z before the quarter turn changes the sign of world X.
    /// Checks that a negative scale reflects along the intended local axis.
    #[test]
    fn negative_scale_reflects_the_local_axis() {
        let direction = sample().transform_vector3(Vector3::Z);
        assert!(direction.abs_diff_eq(-Vector3::X, super::TOLERANCE));
    }
}
