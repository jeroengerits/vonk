//! Independent cell intervals distinguish positive-length visits from corner
//! touches. Reversing raster endpoints must reverse the pixel sequence in every
//! octant.

use vonk_geometry::{Ray2, Ray3, bresenham, dda2, dda3};

#[test]
fn shallow_raster_and_axis_rays_visit_every_expected_cell() {
    let pixels: Vec<_> = bresenham([0, 0], [23, 9]).collect();
    assert_eq!(
        pixels,
        (0..=23).map(|x| [x, (9 * x + 11) / 23]).collect::<Vec<_>>()
    );
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    let ray3 = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    assert_eq!(
        dda2(ray2, [8; 2]).unwrap().collect::<Vec<_>>(),
        (0..8).map(|x| [x, 0]).collect::<Vec<_>>()
    );
    assert_eq!(
        dda3(ray3, [8; 3]).unwrap().collect::<Vec<_>>(),
        (0..8).map(|x| [x, 0, 0]).collect::<Vec<_>>()
    );
}

#[test]
fn tolerance_discards_only_the_small_excursion() {
    use vonk_geometry::{simplify_polyline2, simplify_polyline3};
    let p = Point2::new;
    let a = [p(0., 0.), p(1., 0.01), p(2., 0.), p(2., 2.), p(0., 2.)];
    let p = Point3::new;
    let b = [
        p(0., 0., 0.),
        p(1., 0., 0.01),
        p(2., 0., 0.),
        p(0., 2., 0.),
        p(0., 0., 2.),
    ];
    assert_eq!(simplify_polyline2(&a, 0.05).unwrap(), [0, 2, 3, 4]);
    assert_eq!(simplify_polyline3(&b, 0.05).unwrap(), [0, 2, 3, 4]);
    assert_eq!(simplify_polyline2(&a, 0.).unwrap(), [0, 1, 2, 3, 4]);
    assert_eq!(simplify_polyline3(&b, 0.).unwrap(), [0, 1, 2, 3, 4]);
}
use vonk_math::{Point2, Point3, Vector2, Vector3};

/// Checks grid dimensions against index overflow and exact plane-coordinate representation.
#[test]
#[cfg(target_pointer_width = "64")]
fn traversal_rejects_dimensions_beyond_exact_plane_coordinates() {
    let ray = Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap();
    let spatial = Ray3::try_new(Point3::ORIGIN, Vector3::Z).unwrap();
    for (size, error) in [
        ([1, 0, 1], vonk_geometry::GeometryError::InvalidInput),
        (
            [1, 1, (1 << 53) + 1],
            vonk_geometry::GeometryError::SizeOverflow,
        ),
        (
            [usize::MAX, 1, 1],
            vonk_geometry::GeometryError::SizeOverflow,
        ),
    ] {
        assert_eq!(dda3(spatial, size).err(), Some(error));
    }
    assert!(matches!(
        dda2(ray, [(1 << 53) + 1, 1]),
        Err(vonk_geometry::GeometryError::SizeOverflow)
    ));
}

/// Distinguishes a positive-duration cell crossing from a corner touch.
#[test]
fn clipping_assigns_only_positive_length_visits() {
    let grazing = Ray2::try_new(Point2::new(-1., -f32::MIN_POSITIVE), Vector2::ONE).unwrap();
    assert_eq!(dda2(grazing, [3, 3]).unwrap().next(), Some([0, 0]));
    let path = |p, d| {
        dda2(Ray2::try_new(p, d).unwrap(), [3, 3])
            .unwrap()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        path(Point2::new(3., 1.), -Vector2::X),
        [[2, 1], [1, 1], [0, 1]]
    );
    assert_eq!(
        path(Point2::new(2., 2.), -Vector2::X - Vector2::Y),
        [[1, 1], [0, 0]]
    );
    assert!(path(Point2::new(0., 3.), Vector2::X).is_empty());
    assert!(path(Point2::new(-1., 1.), Vector2::X - Vector2::Y).is_empty());
    assert!(path(Point2::new(-1., 1.), -Vector2::X).is_empty());
    assert_eq!(
        path(Point2::new(-1., -1.), Vector2::X + Vector2::Y),
        [[0, 0], [1, 1], [2, 2]]
    );
    assert_eq!(
        path(Point2::ORIGIN, Vector2::new(1., 1_f32.next_up())),
        [[0, 0], [0, 1], [1, 1], [1, 2], [2, 2]]
    );
    assert_eq!(
        path(Point2::new(-1e30, 0.), Vector2::X),
        [[0, 0], [1, 0], [2, 0]]
    );
    assert_eq!(
        path(Point2::new(0.5, 0.5), Vector2::new(2., 1.)).len(),
        bresenham([0, 0], [2, 1]).count() + 1
    );
    let r = Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap();
    assert!(dda2(r, [0, 1]).is_err());
    assert!(dda2(r, [usize::MAX, 1]).is_err());
}

/// Enumerates cell intervals independently for comparison with incremental traversal.
fn scan<const D: usize>(o: [f32; D], d: [f32; D], size: [usize; D]) -> Vec<[usize; D]> {
    let mut hits = Vec::new();
    for mut flat in 0..size.iter().product::<usize>() {
        let cell = std::array::from_fn(|i| {
            let v = flat % size[i];
            flat /= size[i];
            v
        });
        let (mut lo, mut hi) = (0_f64, f64::INFINITY);
        for i in 0..D {
            let a = cell[i] as f64 - f64::from(o[i]);
            let v = f64::from(d[i]);
            if v == 0. {
                if a > 0. || a <= -1. {
                    hi = 0.;
                }
            } else {
                let (s, t) = (a / v, (a + 1.) / v);
                lo = lo.max(s.min(t));
                hi = hi.min(s.max(t));
            }
        }
        if lo < hi {
            hits.push((lo, cell));
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    hits.into_iter().map(|(_, c)| c).collect()
}

/// Compares visited cells with a reference scan at boundary and rounding cases.
#[test]
fn traversal_matches_independent_cell_intervals() {
    for x in [-1., 0., 0.5, 2., 3., 4.] {
        for y in [0., 1., 1.5, 4.] {
            for dx in [-2., -1., 0., 1., 2.] {
                for dy in [-1., -0., 1., 1_f32.next_up()] {
                    if let Some(r) = Ray2::try_new(Point2::new(x, y), Vector2::new(dx, dy)) {
                        assert!(
                            dda2(r, [3, 2]).unwrap().eq(scan(
                                r.origin().to_array(),
                                r.direction().to_array(),
                                [3, 2]
                            )),
                            "{r:?}"
                        );
                    }
                    for dz in [-1., 0., 1.] {
                        if let Some(r) =
                            Ray3::try_new(Point3::new(x, y, 1.), Vector3::new(dx, dy, dz))
                        {
                            assert!(
                                dda3(r, [3, 2, 4]).unwrap().eq(scan(
                                    r.origin().to_array(),
                                    r.direction().to_array(),
                                    [3, 2, 4]
                                )),
                                "{r:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Reverses raster endpoints to check the midpoint tie rule across octants.
#[test]
fn all_octants_use_the_same_midpoint_rule_in_reverse() {
    for x in -9_i32..=9 {
        for y in -9_i32..=9 {
            let a = [-1, 2];
            let b = [x - 1, y + 2];
            let cells: Vec<_> = bresenham(a, b).collect();
            assert_eq!(
                cells.len(),
                x.unsigned_abs().max(y.unsigned_abs()) as usize + 1
            );
            assert_eq!(cells[0], a);
            assert_eq!(cells.last(), Some(&b));
            assert!(
                cells
                    .windows(2)
                    .all(|p| p[0] != p[1] && (0..2).all(|i| p[0][i].abs_diff(p[1][i]) <= 1))
            );
            assert!(bresenham(b, a).eq(cells.into_iter().rev()));
        }
    }
    assert!(bresenham([0, 0], [4, 2]).eq([[0, 0], [1, 1], [2, 1], [3, 2], [4, 2]]));
    assert!(bresenham([0, 0], [2, -5]).eq([[0, 0], [0, -1], [1, -2], [1, -3], [2, -4], [2, -5]]));
    let (a, b) = (i32::MIN, i32::MAX);
    assert!(
        bresenham([a, b], [b, a])
            .take(3)
            .eq([[a, b], [a + 1, b - 1], [a + 2, b - 2]])
    );
}
