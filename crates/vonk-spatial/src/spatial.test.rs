//! The same sequence drives each index and an independent list of live boxes.
//!
//! Sorting the returned IDs preserves duplicates, so repeated visits to the
//! same entry remain visible in the comparison.

use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};
use vonk_spatial::{
    AabbQuery, BspNode, BspTree, Bvh, DynamicAabbTree, KdTree, MutableSpatialIndex, Octree,
    QuadTree, RTree, SpatialError, SpatialHash,
};

/// Distinguishes user-facing failure descriptions across spatial index operations.
#[test]
fn spatial_failures_have_distinct_error_messages() {
    use SpatialError::*;
    let errors: [&dyn std::error::Error; 5] = [
        &InvalidInput,
        &OutOfDomain,
        &SizeOverflow,
        &DuplicateId,
        &MissingId,
    ];
    let mut messages = std::collections::HashSet::new();
    for error in errors {
        assert!(!error.to_string().is_empty());
        assert!(messages.insert(error.to_string()));
    }
}

/// Compares IDs independent of traversal order and rejects duplicate candidates.
fn compare(mut found: Vec<u64>, expected: &[u64]) {
    found.sort_unstable();
    assert!(
        found.windows(2).all(|p| p[0] != p[1]),
        "duplicate matches: {found:?}"
    );
    assert_eq!(found, expected);
}

/// Checks the same expected query through the object-safe bounds interface.
fn compare_query<B>(index: &dyn AabbQuery<B>, bounds: B, expected: &[u64]) {
    compare(index.query_aabb(bounds), expected);
}

#[test]
fn flat_bounds_cross_split_planes_without_stale_or_duplicate_candidates() -> Result<(), SpatialError>
{
    let rect = |x, y, u, v| Aabb2::try_new(Point2::new(x, y), Point2::new(u, v)).unwrap();
    let root = rect(-8., -8., 8., 8.);
    let mut region = QuadTree::try_new(root, 1, 6)?;
    let mut hash = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.)?;
    let mut dynamic = DynamicAabbTree::<2>::try_new(1.)?;
    let mut tree = RTree::<2>::new();
    let indexes: [&mut dyn MutableSpatialIndex<Aabb2>; 4] =
        [&mut region, &mut hash, &mut dynamic, &mut tree];
    let origin = rect(0., 0., 0., 0.);
    let edge = rect(-8., -0., 8., 0.);
    for index in indexes {
        index.insert(u64::MAX, edge)?;
        index.insert(0, rect(0., -8., 0., 8.))?;
        index.insert(7, rect(-2., -2., 0., 0.))?;
        compare(index.query_aabb(origin), &[0, 7, u64::MAX]);
        index.update(7, rect(f32::from_bits(1), 0., 2., 2.))?;
        compare(index.query_aabb(origin), &[0, u64::MAX]);
        assert_eq!(index.remove(u64::MAX)?, edge);
        index.insert(u64::MAX, rect(8., 8., 8., 8.))?;
        compare(index.query_aabb(edge), &[0, 7]);
        compare(index.query_aabb(root), &[0, 7, u64::MAX]);
    }
    Ok(())
}

/// Exercises failed mutations through the shared mutable-index contract.
fn check_rejections<B: Copy + PartialEq + std::fmt::Debug>(
    index: &mut dyn MutableSpatialIndex<B>,
    id: u64,
    next: B,
    occupied: bool,
) {
    assert_eq!(index.update(999, next), Err(SpatialError::MissingId));
    assert_eq!(index.remove(999), Err(SpatialError::MissingId));
    if occupied {
        assert_eq!(index.insert(id, next), Err(SpatialError::DuplicateId));
    }
}

/// Applies a mutation to each index and the live-object reference table.
fn apply_step<B: Copy + PartialEq + std::fmt::Debug>(
    indexes: [&mut dyn MutableSpatialIndex<B>; 4],
    live: &mut std::collections::BTreeMap<u64, B>,
    step: u64,
    id: u64,
    next: B,
) -> Result<(), SpatialError> {
    match step {
        0..64 => {
            for index in indexes {
                index.insert(id, next)?;
            }
            assert_eq!(live.insert(id, next), None);
        }
        64..128 => {
            for index in indexes {
                index.update(id, next)?;
            }
            assert!(live.insert(id, next).is_some());
        }
        128..192 => {
            let old = live.remove(&id).unwrap();
            for index in indexes {
                assert_eq!(index.remove(id)?, old);
            }
        }
        _ => assert!(live.is_empty()),
    }
    Ok(())
}

macro_rules! replay {
    ($name:ident, $d:literal, $p:ident, $b:ident, $region:ident, $bsp:expr) => {
        /// Runs the same sequence of mutation and query checks for the selected dimension.
        #[test]
        fn $name() -> Result<(), SpatialError> {
            let point = |x| $p::from_array([x; $d]);
            let bounds = |x, y| $b::try_new(point(x), point(y)).unwrap();
            let root = bounds(-1e35, 1e35);
            let mut region = $region::try_new(root, 3, 7)?;
            let mut hash = SpatialHash::<$d>::try_new(point(-1.), 1.)?;
            let mut dynamic = DynamicAabbTree::<$d>::try_new(0.75)?;
            let mut rtree = RTree::<$d>::new();
            let mut live = std::collections::BTreeMap::new();
            for step in 0..=192_u64 {
                let id = (step * 29) % 64;
                let x = ((step * 17) % 47) as f32 - 23.;
                let next = match step % 17 {
                    0 => bounds(1e30, 1e30),
                    1 => bounds(-1e20, 1e20),
                    2 => bounds(-2_f32.powi(-60), 0.),
                    _ => bounds(x, x + (step % 5) as f32),
                };
                let expected_state = (live.len(), live.is_empty(), live.get(&id).copied());
                for state in [
                    (region.len(), region.is_empty(), region.bounds(id)),
                    (hash.len(), hash.is_empty(), hash.bounds(id)),
                    (dynamic.len(), dynamic.is_empty(), dynamic.bounds(id)),
                    (rtree.len(), rtree.is_empty(), rtree.bounds(id)),
                ] {
                    assert_eq!(state, expected_state);
                }
                let indexes: [&mut dyn MutableSpatialIndex<$b>; 4] =
                    [&mut region, &mut hash, &mut dynamic, &mut rtree];
                for index in indexes {
                    check_rejections(index, id, next, live.contains_key(&id));
                }
                for actual in [
                    region.bounds(id),
                    hash.bounds(id),
                    dynamic.bounds(id),
                    rtree.bounds(id),
                ] {
                    assert_eq!(actual, expected_state.2);
                }
                if step % 8 == 0 || step == 63 || step == 127 {
                    let entries: Vec<_> = live.iter().map(|(&id, &b)| (id, b)).collect();
                    let bvh = Bvh::<$d>::try_new(&entries)?;
                    let centers: Vec<_> = entries.iter().map(|&(id, b)| (id, b.min())).collect();
                    let kd = KdTree::<$d>::try_new(&centers)?;
                    let mut pairs = Vec::new();
                    for (i, &(u, a)) in entries.iter().enumerate() {
                        for &(v, b) in &entries[i + 1..] {
                            if a.intersects(b) {
                                pairs.push((u, v));
                            }
                        }
                    }
                    let mut found = dynamic.overlapping_pairs();
                    found.sort_unstable();
                    assert_eq!(found, pairs);
                    for query in [
                        root,
                        next,
                        bounds(0., 0.),
                        bounds(-1., 1.),
                        bounds(1e30, 1e30),
                        bounds(2., 2.),
                    ] {
                        let expected: Vec<_> = entries
                            .iter()
                            .filter(|(_, b)| b.intersects(query))
                            .map(|&(id, _)| id)
                            .collect();
                        let indexes: [&dyn AabbQuery<$b>; 5] =
                            [&region, &hash, &dynamic, &rtree, &bvh];
                        for index in indexes {
                            compare_query(index, query, &expected);
                        }
                        ($bsp)(&entries, query, &expected)?;
                        let center = query.min();
                        let distance = |p: $p| {
                            center
                                .to_array()
                                .into_iter()
                                .zip(p.to_array())
                                .map(|(x, y)| (f64::from(x) - f64::from(y)).powi(2))
                                .sum::<f64>()
                        };
                        let mut nearest: Vec<_> =
                            centers.iter().map(|&(id, p)| (distance(p), id)).collect();
                        nearest.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                        assert_eq!(kd.nearest(center)?, nearest.first().map(|p| p.1));
                        assert!(
                            kd.k_nearest(center, 7)?
                                .into_iter()
                                .eq(nearest.iter().take(7).map(|p| p.1))
                        );
                        for radius in [0_f32, 2., 1e31] {
                            let r2 = f64::from(radius).powi(2);
                            let boxes: Vec<_> = entries
                                .iter()
                                .filter(|(_, b)| distance(b.closest_point(center)) <= r2)
                                .map(|p| p.0)
                                .collect();
                            compare(hash.within_radius(center, radius)?, &boxes);
                            let points: Vec<_> = centers
                                .iter()
                                .filter(|(_, p)| distance(*p) <= r2)
                                .map(|p| p.0)
                                .collect();
                            compare(kd.within_radius(center, radius)?, &points);
                        }
                    }
                }
                if (64..128).contains(&step) {
                    assert_eq!(
                        region.update(id, bounds(f32::MAX, f32::MAX)),
                        Err(SpatialError::OutOfDomain)
                    );
                    assert_eq!(region.bounds(id), Some(live[&id]));
                }
                apply_step(
                    [&mut region, &mut hash, &mut dynamic, &mut rtree],
                    &mut live,
                    step,
                    id,
                    next,
                )?;
            }
            Ok(())
        }
    };
}

replay!(
    compare_planar_indexes,
    2,
    Point2,
    Aabb2,
    QuadTree,
    |_: &[(u64, Aabb2)], _: Aabb2, _: &[u64]| Ok::<_, SpatialError>(())
);
replay!(
    compare_spatial_indexes,
    3,
    Point3,
    Aabb3,
    Octree,
    |entries: &[(u64, Aabb3)], query: Aabb3, expected: &[u64]| {
        let bsp = BspTree::try_new(entries, &[BspNode::Leaf(10)])?;
        compare(vonk_spatial::AabbQuery::query_aabb(&bsp, query), expected);
        Ok::<_, SpatialError>(())
    }
);
