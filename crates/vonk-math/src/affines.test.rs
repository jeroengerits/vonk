//! Affine composition, homogeneous embedding and inversion in 2D and 3D.
//!
//! Off-diagonal entries exercise shear, which a rotation and per-axis
//! scale alone cannot represent.
//!
//! Round trips include both points and displacements so an inverse that
//! accidentally translates a direction cannot pass a point-only check.

const TOLERANCE: f32 = 1e-6;

macro_rules! affine_tests {
    ($affine:ident, $matrix:ident, $vector:ident, $point:ident, $direction:ident, $to_matrix:ident) => {
        /// Checks that a default affine map preserves geometry without initialization.
        #[test]
        fn default_returns_identity() {
            assert_eq!($affine::default(), $affine::IDENTITY);
            assert_eq!($affine::IDENTITY.linear, $matrix::IDENTITY);
            assert_eq!($affine::IDENTITY.translation, $vector::ZERO);
        }

        /// Exercises identity as both the inner and outer map in a composition.
        #[test]
        fn identity_preserves_operands() {
            let a = $affine::new(LINEAR, TRANSLATION);
            assert_eq!($affine::IDENTITY.$point(INPUT), INPUT);
            assert_eq!($affine::IDENTITY.$direction(INPUT), INPUT);
            assert_eq!($affine::IDENTITY * a, a);
            assert_eq!(a * $affine::IDENTITY, a);
        }

        /// Uses a shear and offset to distinguish displacement from position mapping.
        #[test]
        fn shear_distinguishes_points_and_directions() {
            let a = $affine::new(LINEAR, TRANSLATION);
            assert_eq!(a.$point(INPUT), POINT);
            assert_eq!(a.$direction(INPUT), DIRECTION);
        }

        /// Compares direct evaluation with multiplication in homogeneous coordinates.
        #[test]
        fn homogeneous_matrix_preserves_the_affine_map() {
            let a = $affine::new(LINEAR, TRANSLATION);
            assert_eq!(a.$to_matrix(), HOMOGENEOUS);
        }

        // The left map must also act on the right map's offset. Simply
        // adding translations would pass for two pure translations.
        /// Uses noncommuting maps to identify which product operand acts first.
        #[test]
        fn mul_composes_right_to_left() {
            let a = $affine::new(LINEAR, TRANSLATION);
            let b = $affine::new($matrix::from_diagonal(SCALE), OFFSET);
            let product = a * b;
            assert_eq!(product.$point(INPUT), COMPOSED_POINT);
            assert_eq!(product.$direction(INPUT), COMPOSED_DIRECTION);
        }

        /// Checks method chaining against sequential application to a position.
        #[test]
        fn then_applies_the_receiver_first() {
            let a = $affine::new(LINEAR, TRANSLATION);
            let b = $affine::new($matrix::from_diagonal(SCALE), OFFSET);
            assert_eq!(b.then(a).$point(INPUT), COMPOSED_POINT);
            assert_eq!(b.then(a).transform_vector(INPUT), COMPOSED_DIRECTION);
        }

        /// Distinguishes operations in local coordinates from operations on the transformed result.
        #[test]
        fn pre_and_then_distinguish_input_and_output_axes() {
            let a = $affine::new(LINEAR, TRANSLATION);
            let shift = $affine::new($matrix::IDENTITY, OFFSET);
            let scale = $affine::new($matrix::from_diagonal(SCALE), $vector::ZERO);
            assert_eq!(a.pre_translate(OFFSET), a * shift);
            assert_eq!(a.then_translate(OFFSET), shift * a);
            assert_eq!(a.pre_scale(SCALE), a * scale);
            assert_eq!(a.then_scale(SCALE), scale * a);
        }

        /// Checks inverse translation and linear inversion with separate point and vector witnesses.
        #[test]
        fn inverse_restores_points_and_directions() {
            let a = $affine::new(LINEAR, TRANSLATION);
            let inverse = a.try_inverse().unwrap();
            assert!(inverse.$point(POINT).abs_diff_eq(INPUT, super::TOLERANCE));
            assert!(
                inverse
                    .$direction(DIRECTION)
                    .abs_diff_eq(INPUT, super::TOLERANCE)
            );
            assert!(
                inverse
                    .$point(TRANSLATION)
                    .abs_diff_eq($vector::ZERO, super::TOLERANCE)
            );
        }

        /// Exercises a collapsed dimension for which no inverse map exists.
        #[test]
        fn inverse_rejects_singular_linear_parts() {
            let linear = $matrix::from_diagonal($vector::ONE - $vector::Y);
            let a = $affine::new(linear, TRANSLATION);
            assert_eq!(a.try_inverse(), None);
        }

        /// Checks rejection at both the input-validation and inverse-representation boundaries.
        #[test]
        fn inverse_rejects_non_finite_inputs_and_results() {
            let invalid = $affine::new($matrix::splat(f32::NAN), TRANSLATION);
            let offset = $affine::new(LINEAR, $vector::splat(f32::INFINITY));
            let half = $matrix::from_diagonal($vector::splat(0.5));
            let overflow = $affine::new(half, $vector::splat(f32::MAX));
            assert_eq!(invalid.try_inverse(), None);
            assert_eq!(offset.try_inverse(), None);
            assert_eq!(overflow.try_inverse(), None);
        }
    };
}

mod affine2 {
    //! The shear adds twice Y to X. Reversing the Y scale before the shear
    //! makes the order of composition visible in X.

    use vonk_math::{Affine2, Matrix2, Matrix3, Vector2};

    #[test]
    fn deep_scene_hierarchy_tracks_a_double_precision_point() {
        let mut world = Affine2::IDENTITY;
        let mut reference = [f64::from(INPUT.x), f64::from(INPUT.y)];
        for depth in 1..=256 {
            let angle = depth as f32 / 128.;
            let offset = Vector2::new(0.125, -0.25);
            let parent = Affine2::new(Matrix2::from_angle(vonk_math::Radians::new(angle)), offset);
            world = parent * world;
            let (s, c) = f64::from(angle).sin_cos();
            let [x, y] = reference;
            reference = [c * x - s * y + 0.125, s * x + c * y - 0.25];
            let expected = Vector2::from_array(reference.map(|x| x as f32));
            let p = world.transform_point2(INPUT);
            // Budget for rounding a composed linear part and translation at each level.
            let budget = super::TOLERANCE * depth as f32;
            assert!(
                p.abs_diff_eq(expected, budget),
                "depth {depth}: {p:?} vs {expected:?}"
            );
            assert!(
                world
                    .try_inverse()
                    .unwrap()
                    .transform_point2(p)
                    .abs_diff_eq(INPUT, budget)
            );
        }
    }

    const LINEAR: Matrix2 = Matrix2::from_array([[1.0, 2.0], [0.0, 1.0]]);
    const TRANSLATION: Vector2 = Vector2::new(3.0, -2.0);
    const HOMOGENEOUS: Matrix3 =
        Matrix3::from_array([[1.0, 2.0, 3.0], [0.0, 1.0, -2.0], [0.0, 0.0, 1.0]]);
    const INPUT: Vector2 = Vector2::new(-2.0, 3.0);
    const DIRECTION: Vector2 = Vector2::new(4.0, 3.0);
    const POINT: Vector2 = Vector2::new(7.0, 1.0);

    const SCALE: Vector2 = Vector2::new(2.0, -1.0);
    const OFFSET: Vector2 = Vector2::new(-1.0, 4.0);
    const COMPOSED_DIRECTION: Vector2 = Vector2::new(-10.0, -3.0);
    const COMPOSED_POINT: Vector2 = Vector2::new(0.0, -1.0);

    affine_tests!(
        Affine2,
        Matrix2,
        Vector2,
        transform_point2,
        transform_vector2,
        to_matrix3
    );
}

mod affine3 {
    //! Each output mixes two input axes, so a misplaced row or translation
    //! changes the expected point even when the remaining axes agree.

    use vonk_math::{Affine3, Matrix3, Matrix4, Vector3};

    const LINEAR: Matrix3 =
        Matrix3::from_array([[1.0, 2.0, 0.0], [0.0, 1.0, -1.0], [1.0, 0.0, 1.0]]);
    const TRANSLATION: Vector3 = Vector3::new(3.0, -2.0, 5.0);
    const HOMOGENEOUS: Matrix4 = Matrix4::from_array([
        [1.0, 2.0, 0.0, 3.0],
        [0.0, 1.0, -1.0, -2.0],
        [1.0, 0.0, 1.0, 5.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    const INPUT: Vector3 = Vector3::new(-2.0, 3.0, 1.0);
    const DIRECTION: Vector3 = Vector3::new(4.0, 2.0, -1.0);
    const POINT: Vector3 = Vector3::new(7.0, 0.0, 4.0);

    const SCALE: Vector3 = Vector3::new(2.0, -1.0, 3.0);
    const OFFSET: Vector3 = Vector3::new(-1.0, 4.0, -2.0);
    const COMPOSED_DIRECTION: Vector3 = Vector3::new(-10.0, -6.0, -1.0);
    const COMPOSED_POINT: Vector3 = Vector3::new(0.0, -2.0, 1.0);

    affine_tests!(
        Affine3,
        Matrix3,
        Vector3,
        transform_point3,
        transform_vector3,
        to_matrix4
    );
}
