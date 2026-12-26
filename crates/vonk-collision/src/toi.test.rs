use vonk_collision::SpatialQuery as Query;

#[test]
fn common_translation_preserves_box_normal_and_finite_witnesses() {
    use vonk_geometry::Aabb2;
    use vonk_math::Point2;
    let a = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let b = Aabb2::try_new(Point2::new(0., 4.), Point2::new(2., 6.)).unwrap();
    for drift in [0., 1e30, f64::MAX] {
        let hit = Query::default()
            .time_of_impact(&a, [drift, 2.], &b, [drift, 0.])
            .unwrap()
            .unwrap();
        assert_eq!(hit.time, 1.);
        let contact = hit.contact.unwrap();
        assert_eq!(contact.normal, [0., 1.]);
        assert_eq!(contact.a, [drift + 1., 4.]);
        assert_eq!(contact.a, contact.b);
    }
}

/// Checks the common face witness in world coordinates after both boxes move.
#[test]
fn moving_boxes_meet_at_the_center_of_the_shared_face() {
    use vonk_geometry::Aabb3;
    use vonk_math::Point3;
    let q = Query {
        absolute: 0.,
        relative: 0.,
        ..Query::default()
    };
    let a = Aabb3::try_new(Point3::ORIGIN, Point3::from_array([2.; 3])).unwrap();
    let b = Aabb3::try_new(Point3::new(4., 0., 0.), Point3::new(6., 2., 2.)).unwrap();
    let d = [2., 0., 0.];
    let swept = q.swept_bounds3(&a, d).unwrap();
    assert_eq!(q.time_of_impact(&a, d, &a, d).unwrap().unwrap().time, 0.);
    assert_eq!(q.time_of_impact(&a, d, &b, d), Ok(None));
    assert_eq!(
        q.time_of_impact(&a, [f64::INFINITY; 3], &b, d),
        Err(vonk_collision::CollisionError::InvalidInput)
    );
    assert_eq!(swept.min(), Point3::ORIGIN);
    assert_eq!(swept.max(), Point3::new(4., 2., 2.));
    assert_eq!(
        q.swept_bounds3(&a, [f64::NAN; 3]),
        Err(vonk_collision::CollisionError::InvalidInput)
    );
    let hit = q.time_of_impact(&a, d, &b, [-2., 0., 0.]).unwrap().unwrap();
    assert_eq!(hit.time, 0.5);
    let contact = hit.contact.unwrap();
    assert_eq!(contact.a, [3., 1., 1.]);
    assert_eq!(contact.a, contact.b);
    assert_eq!(contact.normal, [1., 0., 0.]);
    assert_eq!(contact.depth, 0.);
}

/// Checks the fallback contact normal when zero-radius centers meet exactly.
#[test]
fn point_balls_use_the_motion_direction_at_coincidence() {
    use vonk_geometry::Aabb2;
    let left = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    let right = Aabb2::try_new(Point2::new(2., 0.), Point2::new(3., 1.)).unwrap();
    let q = Query::default();
    assert_eq!(
        q.swept_bounds2(&left, [0., f64::NAN]),
        Err(vonk_collision::CollisionError::InvalidInput)
    );
    assert_eq!(
        q.shape_cast(&left, [2., 0.], &right)
            .unwrap()
            .unwrap()
            .fraction,
        0.5
    );
    let a = Circle::try_new(Point2::ORIGIN, 0.).unwrap();
    let b = Circle::try_new(Point2::new(0., 1.), 0.).unwrap();
    let hit = Query::default()
        .shape_cast(&a, [0., 2.], &b)
        .unwrap()
        .unwrap();
    assert_eq!(hit.contact.unwrap().normal, [0., 1.]);
}

/// Exercises the geometry-vector adapters on success, miss and invalid input.
#[test]
fn vector_casts_keep_hits_misses_and_failures_distinct() {
    use vonk_math::{Point3, Vector2, Vector3};
    let q = Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    assert_eq!(
        q.shape_cast_vector(&a, Vector2::new(4., 0.), &b)
            .unwrap()
            .unwrap()
            .fraction,
        0.5
    );
    assert_eq!(q.shape_cast_vector(&a, Vector2::Y, &b), Ok(None));
    assert_eq!(
        q.shape_cast_vector(&a, Vector2::new(f32::NAN, 0.), &b),
        Err(vonk_collision::CollisionError::InvalidInput)
    );
    let a = vonk_geometry::Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let b = vonk_geometry::Sphere::try_new(Point3::new(0., 0., 3.), 1.).unwrap();
    assert_eq!(
        q.shape_cast_vector(&a, Vector3::Z, &b)
            .unwrap()
            .unwrap()
            .fraction,
        1.
    );
}
use vonk_geometry::Circle;
use vonk_math::Point2;

/// Checks the contact position as well as time on a high-speed analytic cast.
#[test]
fn finite_fast_circle_cast_reports_the_contact_point() {
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::new(3., 0.), 1.).unwrap();
    let hit = Query::default()
        .shape_cast(&a, [1e200, 0.], &b)
        .unwrap()
        .unwrap();
    assert!((hit.fraction * 1e200 - 1.).abs() <= f64::EPSILON);
    let contact = hit.contact.unwrap();
    assert_eq!(contact.a, [2., 0.]);
    assert_eq!(contact.b, contact.a);
}

/// Uses finite displacement components whose squared length cannot be represented.
#[test]
fn iterative_cast_rejects_an_unrepresentable_squared_speed() {
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let wall = vonk_geometry::Aabb2::try_new(Point2::new(3., -1.), Point2::new(4., 1.)).unwrap();
    assert_eq!(
        Query::default().shape_cast(&a, [1e200, 0.], &wall),
        Err(vonk_collision::CollisionError::InvalidInput)
    );
}

/// Compares broad-phase sweep candidates against exhaustive narrow-phase hits.
#[test]
fn swept_candidates_include_every_exhaustive_hit() {
    for origin in [0., 16777216.] {
        let q = Query::default();
        let mut sweep = vonk_spatial::SweepAndPrune::<2>::default();
        let mut objects = vec![];
        for i in 0..32_u64 {
            let a =
                Circle::try_new(Point2::new(origin + 4. * i as f32, (i % 3) as f32), 1.).unwrap();
            let d = [(i * 17 % 19) as f64 - 9., 0.];
            sweep.insert(i, q.swept_bounds2(&a, d).unwrap()).unwrap();
            objects.push((a, d));
        }
        let pairs = sweep.overlapping_pairs();
        for (i, (a, da)) in objects.iter().enumerate() {
            for (j, (b, db)) in objects.iter().enumerate().skip(i + 1) {
                if q.time_of_impact(a, *da, b, *db).unwrap().is_some() {
                    assert!(pairs.contains(&(i as u64, j as u64)));
                }
            }
        }
    }
}

/// Permutes near-simultaneous candidates to detect order-dependent tie selection.
#[test]
fn ties_are_measured_from_the_first_time_in_every_order() {
    use vonk_collision::{CollisionError, CollisionPair, TimeOfImpact};
    let q = Query {
        time_tolerance: 0.125,
        ..Query::default()
    };
    let hit = |a, time| {
        (
            CollisionPair { a, b: 9 },
            TimeOfImpact::<2> {
                time,
                contact: None,
            },
        )
    };
    let a = hit(3, 0.25);
    let b = hit(2, 0.375);
    let c = hit(1, 0.5);
    for order in [
        [a, b, c],
        [a, c, b],
        [b, a, c],
        [b, c, a],
        [c, a, b],
        [c, b, a],
    ] {
        assert_eq!(q.earliest_hit(order), Ok(Some(b)));
        assert_eq!(
            q.first_impact(order.map(|(p, h)| (p, Ok(Some(h))))),
            Ok(Some(b))
        );
    }
    assert_eq!(q.earliest_hit::<2>([]), Ok(None));
    assert_eq!(q.first_impact::<2>([(a.0, Ok(None))]), Ok(None));
    for bad in [
        hit(9, 0.),
        hit(10, 0.),
        hit(1, -1.),
        hit(1, 1.1),
        hit(1, f64::NAN),
    ] {
        assert_eq!(q.earliest_hit([a, bad]), Err(CollisionError::InvalidInput));
        assert_eq!(
            q.first_impact([
                (bad.0, Ok(Some(bad.1))),
                (a.0, Err(CollisionError::Stalled))
            ]),
            Err(CollisionError::Stalled)
        );
    }
}

/// Exercises candidate ordering at double precision and checks propagation of candidate errors.
#[test]
fn ordering_preserves_sub_ulp_differences_and_propagates_errors() {
    use vonk_collision::{CollisionError, CollisionPair};
    let q = Query::default();
    let a = Circle::try_new(Point2::new(0., 0.), 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let early = q
        .time_of_impact(&a, [4.00000001, 0.], &b, [0.; 2])
        .unwrap()
        .unwrap();
    let late = q
        .time_of_impact(&a, [4., 0.], &b, [0.; 2])
        .unwrap()
        .unwrap();
    assert_eq!(early.time as f32, late.time as f32);
    let x = CollisionPair { a: 1, b: 2 };
    let y = CollisionPair { a: 1, b: 3 };
    for candidates in [[(x, late), (y, early)], [(y, early), (x, late)]] {
        assert_eq!(q.earliest_hit(candidates).unwrap(), Some((y, early)));
    }
    assert_eq!(
        q.earliest_hit([(y, late), (x, late)]).unwrap(),
        Some((x, late))
    );
    assert_eq!(
        q.first_impact([(x, Ok(Some(late))), (y, Err(CollisionError::Stalled))]),
        Err(CollisionError::Stalled)
    );
}

/// Checks that narrowing a swept extent cannot discard a large-coordinate candidate.
#[test]
fn swept_bounds_round_outward_at_large_world_coordinates() {
    let a = Circle::try_new(Point2::new(16777216., 0.), 1.).unwrap();
    let bounds = Query::default().swept_bounds2(&a, [2., 0.]).unwrap();
    assert!(f64::from(bounds.max().to_array()[0]) >= 16777219.);
    assert!(f64::from(bounds.min().to_array()[0]) <= 16777215.);
}

/// Adds shared velocity to analytic and iterative cases and checks the resulting witness translation.
#[test]
fn common_motion_translates_witnesses_in_both_paths() {
    let q = Query::default();
    let a = Circle::try_new(Point2::new(0., 0.), 1.).unwrap();
    let ball = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let wall = vonk_geometry::Aabb2::try_new(Point2::new(3., -1.), Point2::new(4., 1.)).unwrap();
    for b in [&ball as &dyn vonk_collision::Shape<2>, &wall] {
        let x = q
            .time_of_impact(&a, [5., 0.], b, [1., 0.])
            .unwrap()
            .unwrap();
        let y = q
            .time_of_impact(&a, [7., 4.], b, [3., 4.])
            .unwrap()
            .unwrap();
        assert_eq!(x.time, y.time);
        let p = x.contact.unwrap();
        let r = y.contact.unwrap();
        assert_eq!(p.normal, r.normal);
        for (i, d) in [2., 4.].into_iter().enumerate() {
            assert!((r.a[i] - p.a[i] - d * x.time).abs() < 1e-8);
            assert!((r.b[i] - p.b[i] - d * x.time).abs() < 1e-8);
        }
    }
}

/// Distinguishes a hit at the closed sweep endpoint from one beyond the endpoint.
#[test]
fn analytic_fraction_includes_end_and_excludes_later_hits() {
    let q = Query::default();
    let a = Circle::try_new(Point2::new(0., 0.), 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    for (speed, t) in [
        (2., Some(1.)),
        (1.999999999, None),
        (0., None),
        (4., Some(0.5)),
    ] {
        assert_eq!(
            q.time_of_impact(&a, [speed, 0.], &b, [0.; 2])
                .unwrap()
                .map(|h| h.time),
            t
        );
    }
    assert_eq!(
        q.time_of_impact(&a, [0.; 2], &a, [0.; 2])
            .unwrap()
            .unwrap()
            .time,
        0.
    );
    assert!(q.time_of_impact(&a, [f64::NAN, 0.], &b, [0.; 2]).is_err());
}
