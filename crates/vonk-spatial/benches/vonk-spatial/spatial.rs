//! Static cases separate construction from repeated queries. A BVH ray query
//! ends at candidate IDs, so the time excludes intersections with the
//! underlying shapes.

use criterion::Criterion;
/// Registers grid, static index and mutable index workloads.
pub(super) fn benchmarks(c: &mut Criterion) {
    cells::benchmarks(c);
    static_indexes::benchmarks(c);
    dynamic::benchmarks(c);
}
mod cells {
    use criterion::{BatchSize, Criterion};
    use std::hint::black_box as bb;
    use vonk_geometry::Aabb2;
    use vonk_math::Point2;
    use vonk_spatial::{Grid2, SparseGrid, SpatialHash};

    macro_rules! mutation {
    ($group:ident, $name:expr, $fixture:ident, $method:ident($($arg:expr),*)) => {
        $group.bench_function($name, |b| {
            b.iter_batched_ref(
                || $fixture.clone(),
                |index| bb(index).$method($(bb($arg)),*),
                BatchSize::LargeInput,
            )
        });
    };
}

    /// Measures coordinate lookup and cell storage across spatial grid families.
    pub(super) fn benchmarks(c: &mut Criterion) {
        let origin = Point2::ORIGIN;
        let point = Point2::from_array([3.5; 2]);
        let size = [8; 2];
        let values = vec![1u32; 8usize.pow(2)];
        let mut dense = Grid2::try_new(size, origin, 1., values.clone()).unwrap();
        let mut group = c.benchmark_group("Grid2");
        group.bench_function("try_new", |b| {
            b.iter_batched(
                || values.clone(),
                |input| Grid2::try_new(bb(size), bb(origin), bb(1.), bb(input)),
                BatchSize::LargeInput,
            )
        });
        bench!(group, "cell", bb(&dense).cell(bb(point)));
        bench!(group, "get", bb(&dense).get(bb([3; 2])));
        bench!(
            group,
            "get_mut",
            bb(&mut dense).get_mut(bb([3; 2])).copied()
        );
        bench!(group, "iter", bb(&dense).iter().copied().sum::<u32>());
        group.finish();

        let mut sparse = SparseGrid::<u32, 2>::try_new(origin, 1.).unwrap();
        for i in -32..32 {
            sparse.insert([i * 100_000; 2], 1);
        }
        let key = [-100_000; 2];
        let mut group = c.benchmark_group("SparseGrid");
        bench!(
            group,
            "try_new",
            "2d",
            SparseGrid::<u32, 2>::try_new(bb(origin), bb(1.))
        );
        bench!(group, "cell", "2d", bb(&sparse).cell(bb(point)));
        bench!(group, "get", "2d", bb(&sparse).get(bb(key)));
        bench!(
            group,
            "get_mut",
            "2d",
            bb(&mut sparse).get_mut(bb(key)).copied()
        );
        mutation!(group, "insert/2d", sparse, insert([7; 2], 2));
        mutation!(group, "remove/2d", sparse, remove(key));
        bench!(
            group,
            "iter",
            "2d",
            bb(&sparse).iter().map(|(_, &v)| v).sum::<u32>()
        );
        group.finish();
        let p = |x| Point2::from_array([x; 2]);
        let origin = p(0.);
        let mut clustered = SpatialHash::<2>::try_new(origin, 1.).unwrap();
        let mut sparse = SpatialHash::<2>::try_new(origin, 1.).unwrap();
        let mut overlapping = SpatialHash::<2>::try_new(origin, 1.).unwrap();
        let query = Aabb2::try_new(p(0.), p(2.)).unwrap();
        for n in 0u16..64 {
            let id = u64::from(n);
            let start = f32::from(n % 8) * 0.125 + f32::from(n / 8) * 8.;
            let far = f32::from(n) * 1_000.;
            clustered
                .insert(id, Aabb2::try_new(p(start), p(start + 0.25)).unwrap())
                .unwrap();
            sparse
                .insert(id, Aabb2::try_new(p(far), p(far + 0.25)).unwrap())
                .unwrap();
            overlapping.insert(id, query).unwrap();
        }
        let mut group = c.benchmark_group("SpatialHash");
        bench!(
            group,
            "try_new",
            "2d",
            SpatialHash::<2>::try_new(bb(origin), bb(1.))
        );
        bench!(group, "len", "2d", bb(&clustered).len());
        bench!(group, "is_empty", "2d", bb(&clustered).is_empty());
        bench!(group, "bounds", "2d", bb(&clustered).bounds(bb(17)));
        mutation!(group, "insert/2d", clustered, insert(64, query));
        mutation!(group, "update/2d", clustered, update(17, query));
        mutation!(group, "remove/2d", clustered, remove(17));
        for (case, index) in [
            ("2d_clustered", &clustered),
            ("2d_sparse", &sparse),
            ("2d_overlapping", &overlapping),
        ] {
            bench!(
                group,
                format!("query_aabb/{case}"),
                bb(index).query_aabb(bb(query))
            );
            bench!(
                group,
                format!("within_radius/{case}"),
                bb(index).within_radius(bb(origin), bb(2.))
            );
        }
        group.finish();
    }
}
mod static_indexes {
    use criterion::Criterion;
    use std::hint::black_box as bb;
    use vonk_geometry::{Aabb2, Ray2};
    use vonk_math::{Point2, Vector2};
    use vonk_spatial::{Bvh, KdTree};

    /// Measures construction and queries on fixed sets of index entries.
    pub(super) fn benchmarks(c: &mut Criterion) {
        {
            let mut group = c.benchmark_group("KdTree");
            let points: Vec<_> = (0..256_u64)
                .map(|id| {
                    let p = std::array::from_fn(|i| ((id * (5 + i as u64)) % 17) as f32 - 8.);
                    (id, Point2::from_array(p))
                })
                .collect();
            let tree = KdTree::<2>::try_new(&points).unwrap();
            let q = Point2::ORIGIN;
            bench!(
                group,
                "try_new",
                "2d_clustered",
                KdTree::<2>::try_new(bb(&points))
            );
            bench!(group, "len", "2d_clustered", bb(&tree).len());
            bench!(group, "is_empty", "2d_clustered", bb(&tree).is_empty());
            bench!(group, "point", "2d_clustered", bb(&tree).point(bb(129)));
            bench!(group, "nearest", "2d_clustered", bb(&tree).nearest(bb(q)));
            bench!(
                group,
                "k_nearest",
                "2d_clustered",
                bb(&tree).k_nearest(bb(q), bb(8))
            );
            bench!(
                group,
                "within_radius",
                "2d_clustered",
                bb(&tree).within_radius(bb(q), bb(6.))
            );
        }
        {
            let mut group = c.benchmark_group("Bvh");
            let boxes: Vec<_> = (0..256_u64)
                .map(|id| {
                    let p = Point2::from_array(std::array::from_fn(|i| {
                        ((id * (5 + i as u64)) % 257) as f32 * 128.
                    }));
                    (id, Aabb2::try_new(p, p + Vector2::ONE).unwrap())
                })
                .collect();
            let tree = Bvh::<2>::try_new(&boxes).unwrap();
            let q = boxes[129].1;
            let ray = Ray2::try_new(q.min() - Vector2::X, Vector2::X).unwrap();
            bench!(group, "try_new", "2d_sparse", Bvh::<2>::try_new(bb(&boxes)));
            bench!(group, "len", "2d_sparse", bb(&tree).len());
            bench!(group, "is_empty", "2d_sparse", bb(&tree).is_empty());
            bench!(group, "bounds", "2d_sparse", bb(&tree).bounds(bb(129)));
            bench!(
                group,
                "query_aabb",
                "2d_sparse",
                bb(&tree).query_aabb(bb(q))
            );
            bench!(
                group,
                "ray_candidates",
                "2d_sparse",
                bb(&tree).ray_candidates(bb(ray))
            );
        }
    }
}
mod dynamic {
    use criterion::{BatchSize, Criterion};
    use std::hint::black_box;
    use vonk_geometry::Aabb2;
    use vonk_math::Point2;
    use vonk_spatial::{AabbQuery, DynamicAabbTree, MutableSpatialIndex, QuadTree, RTree};

    macro_rules! mutation {
    ($group:ident, $initial:ident, $op:ident, $($arg:expr),+) => {
        $group.bench_function(stringify!($op), |b| {
            b.iter_batched_ref(
                || $initial.clone(),
                |tree| {
                    let result = MutableSpatialIndex::$op(tree, $(black_box($arg)),+);
                    black_box(tree);
                    result
                },
                BatchSize::PerIteration,
            );
        });
    };
}

    macro_rules! tree_cases {
    ($c:ident, $name:literal, $square:ident, $build:expr, {$($constructor:literal => $make:expr),+} $(, $extra:ident)?) => {{
        let mut group = $c.benchmark_group($name);
        $(bench!(group, $constructor, $make);)+
        let query = $square(-4., 4.);
        let moved = $square(-20., -18.);
        for case in ["clustered", "sparse", "overlapping"] {
            let mut initial = $build;
            for id in 0..128 {
                let x = id as f32 - 64.;
                let bounds = match case {
                    "clustered" => $square(x * 0.125, x * 0.125 + 0.5),
                    "sparse" => $square(x * 8., x * 8. + 1.),
                    _ => $square(x - 64., x + 64.),
                };
                initial.insert(id, bounds).unwrap();
            }
            if case == "clustered" {
                bench!(group, "len", black_box(&initial).len());
                bench!(group, "is_empty", black_box(&initial).is_empty());
                bench!(group, "bounds", initial.bounds(black_box(64)));
                mutation!(group, initial, insert, 128, moved);
                mutation!(group, initial, update, 64, moved);
                mutation!(group, initial, remove, 64);
            }
            bench!(group, criterion::BenchmarkId::new("query_aabb", case), AabbQuery::query_aabb(&initial, black_box(query)));
            $(bench!(group, criterion::BenchmarkId::new(stringify!($extra), case), black_box(&initial).$extra());)?
        }
    }};
}

    /// Measures queries and updates on mutable spatial indexes.
    pub(super) fn benchmarks(c: &mut Criterion) {
        let square = |lo, hi| {
            Aabb2::try_new(Point2::from_array([lo; 2]), Point2::from_array([hi; 2])).unwrap()
        };
        let root = square(-1024., 1024.);
        let region = || QuadTree::try_new(black_box(root), black_box(8), black_box(8));
        let dynamic = || DynamicAabbTree::<2>::try_new(black_box(1.));
        tree_cases!(c, "QuadTree", square, region().unwrap(), {"try_new" => region()});
        tree_cases!(c, "DynamicAabbTree<2>", square, dynamic().unwrap(), {"try_new" => dynamic()}, overlapping_pairs);
        tree_cases!(c, "RTree<2>", square, RTree::<2>::new(), {"new" => RTree::<2>::new(), "default" => RTree::<2>::default()});
    }
}
