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
    use vonk_geometry::{Aabb2, Aabb3};
    use vonk_math::{Point2, Point3};
    use vonk_spatial::{Grid2, Grid3, SparseGrid, SparseVoxelOctree, SpatialHash, VoxelGrid};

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

    macro_rules! grids {
        ($c:ident, $grid:ident, $point:ident, $d:literal, $case:literal) => {{
            let origin = $point::ORIGIN;
            let point = $point::from_array([3.5; $d]);
            let size = [8; $d];
            let values = vec![1u32; 8usize.pow($d)];
            let mut dense = $grid::try_new(size, origin, 1., values.clone()).unwrap();
            let mut group = $c.benchmark_group(stringify!($grid));
            group.bench_function("try_new", |b| {
                b.iter_batched(
                    || values.clone(),
                    |input| $grid::try_new(bb(size), bb(origin), bb(1.), bb(input)),
                    BatchSize::LargeInput,
                )
            });
            bench!(group, "cell", bb(&dense).cell(bb(point)));
            bench!(group, "get", bb(&dense).get(bb([3; $d])));
            bench!(
                group,
                "get_mut",
                bb(&mut dense).get_mut(bb([3; $d])).copied()
            );
            bench!(group, "iter", bb(&dense).iter().copied().sum::<u32>());
            group.finish();

            let mut sparse = SparseGrid::<u32, $d>::try_new(origin, 1.).unwrap();
            for i in -32..32 {
                sparse.insert([i * 100_000; $d], 1);
            }
            let key = [-100_000; $d];
            let mut group = $c.benchmark_group("SparseGrid");
            bench!(
                group,
                "try_new",
                $case,
                SparseGrid::<u32, $d>::try_new(bb(origin), bb(1.))
            );
            bench!(group, "cell", $case, bb(&sparse).cell(bb(point)));
            bench!(group, "get", $case, bb(&sparse).get(bb(key)));
            bench!(
                group,
                "get_mut",
                $case,
                bb(&mut sparse).get_mut(bb(key)).copied()
            );
            mutation!(group, concat!("insert/", $case), sparse, insert([7; $d], 2));
            mutation!(group, concat!("remove/", $case), sparse, remove(key));
            bench!(
                group,
                "iter",
                $case,
                bb(&sparse).iter().map(|(_, &v)| v).sum::<u32>()
            );
            group.finish();
        }};
    }

    macro_rules! hash {
        ($c:ident, $point:ident, $aabb:ident, $d:literal, $case:literal) => {{
            let p = |x| $point::from_array([x; $d]);
            let origin = p(0.);
            let mut clustered = SpatialHash::<$d>::try_new(origin, 1.).unwrap();
            let mut sparse = SpatialHash::<$d>::try_new(origin, 1.).unwrap();
            let mut overlapping = SpatialHash::<$d>::try_new(origin, 1.).unwrap();
            let query = $aabb::try_new(p(0.), p(2.)).unwrap();
            for n in 0u16..64 {
                let id = u64::from(n);
                let start = f32::from(n % 8) * 0.125 + f32::from(n / 8) * 8.;
                let far = f32::from(n) * 1_000.;
                clustered
                    .insert(id, $aabb::try_new(p(start), p(start + 0.25)).unwrap())
                    .unwrap();
                sparse
                    .insert(id, $aabb::try_new(p(far), p(far + 0.25)).unwrap())
                    .unwrap();
                overlapping.insert(id, query).unwrap();
            }
            let mut group = $c.benchmark_group("SpatialHash");
            bench!(
                group,
                "try_new",
                $case,
                SpatialHash::<$d>::try_new(bb(origin), bb(1.))
            );
            bench!(group, "len", $case, bb(&clustered).len());
            bench!(group, "is_empty", $case, bb(&clustered).is_empty());
            bench!(group, "bounds", $case, bb(&clustered).bounds(bb(17)));
            mutation!(
                group,
                concat!("insert/", $case),
                clustered,
                insert(64, query)
            );
            mutation!(
                group,
                concat!("update/", $case),
                clustered,
                update(17, query)
            );
            mutation!(group, concat!("remove/", $case), clustered, remove(17));
            for (case, index) in [
                (concat!($case, "_clustered"), &clustered),
                (concat!($case, "_sparse"), &sparse),
                (concat!($case, "_overlapping"), &overlapping),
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
        }};
    }

    macro_rules! voxels {
        ($c:ident, $grid:ident, $size:expr) => {{
            let mut grid = $grid::try_new($size).unwrap();
            for x in 0..16 {
                grid.set([x; 3], 1u32).unwrap();
            }
            let mut group = $c.benchmark_group(stringify!($grid));
            bench!(group, "try_new", $grid::<u32>::try_new(bb($size)));
            bench!(group, "get", bb(&grid).get(bb([7; 3])));
            mutation!(group, "set", grid, set([1, 2, 3], 2));
            mutation!(group, "clear", grid, clear([7; 3]));
            bench!(group, "visit", {
                bb(&grid).visit(bb([0; 3]), bb([16; 3]), |key, value| {
                    bb((key, value));
                })
            });
            group.finish();
        }};
    }

    /// Measures coordinate lookup and cell storage across spatial grid families.
    pub(super) fn benchmarks(c: &mut Criterion) {
        grids!(c, Grid2, Point2, 2, "2d");
        grids!(c, Grid3, Point3, 3, "3d");
        hash!(c, Point2, Aabb2, 2, "2d");
        hash!(c, Point3, Aabb3, 3, "3d");
        voxels!(c, VoxelGrid, [16; 3]);
        voxels!(c, SparseVoxelOctree, 4);
    }
}
mod static_indexes {
    use criterion::Criterion;
    use std::hint::black_box as bb;
    use vonk_geometry::{Aabb2, Aabb3, Plane, Ray2, Ray3};
    use vonk_math::{Point2, Point3, Vector2, Vector3};
    use vonk_spatial::{BspNode, BspTree, Bvh, KdTree};

    macro_rules! point_cases {
        ($group:ident,$d:literal,$point:ident,$case:literal) => {{
            let points: Vec<_> = (0..256_u64)
                .map(|id| {
                    let p = std::array::from_fn(|i| ((id * (5 + i as u64)) % 17) as f32 - 8.);
                    (id, $point::from_array(p))
                })
                .collect();
            let tree = KdTree::<$d>::try_new(&points).unwrap();
            let q = $point::ORIGIN;
            bench!($group, "try_new", $case, KdTree::<$d>::try_new(bb(&points)));
            bench!($group, "len", $case, bb(&tree).len());
            bench!($group, "is_empty", $case, bb(&tree).is_empty());
            bench!($group, "point", $case, bb(&tree).point(bb(129)));
            bench!($group, "nearest", $case, bb(&tree).nearest(bb(q)));
            bench!(
                $group,
                "k_nearest",
                $case,
                bb(&tree).k_nearest(bb(q), bb(8))
            );
            bench!(
                $group,
                "within_radius",
                $case,
                bb(&tree).within_radius(bb(q), bb(6.))
            );
        }};
    }

    macro_rules! box_cases {
        ($group:ident,$d:literal,$point:ident,$vector:ident,$ray:ident,$bounds:ident,$case:literal) => {{
            let boxes: Vec<_> = (0..256_u64)
                .map(|id| {
                    let p = $point::from_array(std::array::from_fn(|i| {
                        ((id * (5 + i as u64)) % 257) as f32 * 128.
                    }));
                    (id, $bounds::try_new(p, p + $vector::ONE).unwrap())
                })
                .collect();
            let tree = Bvh::<$d>::try_new(&boxes).unwrap();
            let q = boxes[129].1;
            let ray = $ray::try_new(q.min() - $vector::X, $vector::X).unwrap();
            bench!($group, "try_new", $case, Bvh::<$d>::try_new(bb(&boxes)));
            bench!($group, "len", $case, bb(&tree).len());
            bench!($group, "is_empty", $case, bb(&tree).is_empty());
            bench!($group, "bounds", $case, bb(&tree).bounds(bb(129)));
            bench!($group, "query_aabb", $case, bb(&tree).query_aabb(bb(q)));
            bench!(
                $group,
                "ray_candidates",
                $case,
                bb(&tree).ray_candidates(bb(ray))
            );
        }};
    }

    /// Measures construction and queries on fixed sets of index entries.
    pub(super) fn benchmarks(c: &mut Criterion) {
        {
            let mut group = c.benchmark_group("KdTree");
            point_cases!(group, 2, Point2, "2d_clustered");
            point_cases!(group, 3, Point3, "3d_clustered");
        }
        {
            let mut group = c.benchmark_group("Bvh");
            box_cases!(group, 2, Point2, Vector2, Ray2, Aabb2, "2d_sparse");
            box_cases!(group, 3, Point3, Vector3, Ray3, Aabb3, "3d_sparse");
        }
        let mut group = c.benchmark_group("BspTree");
        let nodes = [
            BspNode::Branch {
                plane: Plane::try_new(Point3::ORIGIN, Vector3::X).unwrap(),
                front: 1,
                back: 2,
            },
            BspNode::Leaf(0),
            BspNode::Leaf(1),
        ];
        let boxes: Vec<_> = (0..256_u64)
            .map(|id| {
                let p = Point3::new((id % 17) as f32 - 8., 0., 0.);
                let h = Vector3::splat(4.);
                (id, Aabb3::try_new(p - h, p + h).unwrap())
            })
            .collect();
        let tree = BspTree::try_new(&boxes, &nodes).unwrap();
        let q = boxes[129].1;
        bench!(
            group,
            "try_new",
            "overlapping",
            BspTree::try_new(bb(&boxes), bb(&nodes))
        );
        bench!(group, "len", bb(&tree).len());
        bench!(group, "is_empty", bb(&tree).is_empty());
        bench!(group, "bounds", bb(&tree).bounds(bb(129)));
        bench!(
            group,
            "query_aabb",
            "overlapping",
            bb(&tree).query_aabb(bb(q))
        );
        bench!(group, "locate", bb(&tree).locate(bb(q.min())));
    }
}
mod dynamic {
    use criterion::{BatchSize, Criterion};
    use std::hint::black_box;
    use vonk_geometry::{Aabb2, Aabb3};
    use vonk_math::{Point2, Point3};
    use vonk_spatial::{AabbQuery, DynamicAabbTree, MutableSpatialIndex, Octree, QuadTree, RTree};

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
    ($c:ident, $name:literal, $cube:ident, $build:expr, {$($constructor:literal => $make:expr),+} $(, $extra:ident)?) => {{
        let mut group = $c.benchmark_group($name);
        $(bench!(group, $constructor, $make);)+
        let query = $cube(-4., 4.);
        let moved = $cube(-20., -18.);
        for case in ["clustered", "sparse", "overlapping"] {
            let mut initial = $build;
            for id in 0..128 {
                let x = id as f32 - 64.;
                let bounds = match case {
                    "clustered" => $cube(x * 0.125, x * 0.125 + 0.5),
                    "sparse" => $cube(x * 8., x * 8. + 1.),
                    _ => $cube(x - 64., x + 64.),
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

    macro_rules! dimension {
    ($c:ident, $d:literal, $point:ident, $aabb:ident, $region:ident, $region_name:literal, $dynamic_name:literal, $r_name:literal) => {{
        let cube = |lo, hi| {
            $aabb::try_new($point::from_array([lo; $d]), $point::from_array([hi; $d])).unwrap()
        };
        let root = cube(-1024., 1024.);
        let region = || $region::try_new(black_box(root), black_box(8), black_box(8));
        let dynamic = || DynamicAabbTree::<$d>::try_new(black_box(1.));
        tree_cases!($c, $region_name, cube, region().unwrap(), {"try_new" => region()});
        tree_cases!($c, $dynamic_name, cube, dynamic().unwrap(), {"try_new" => dynamic()}, overlapping_pairs);
        tree_cases!($c, $r_name, cube, RTree::<$d>::new(), {"new" => RTree::<$d>::new(), "default" => RTree::<$d>::default()});
    }};
}

    /// Measures queries and updates on mutable spatial indexes.
    pub(super) fn benchmarks(c: &mut Criterion) {
        dimension!(
            c,
            2,
            Point2,
            Aabb2,
            QuadTree,
            "QuadTree",
            "DynamicAabbTree<2>",
            "RTree<2>"
        );
        dimension!(
            c,
            3,
            Point3,
            Aabb3,
            Octree,
            "Octree",
            "DynamicAabbTree<3>",
            "RTree<3>"
        );
    }
}
