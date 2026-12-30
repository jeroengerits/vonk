use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_geometry::Ray3;
use vonk_math::{Point3, Vector3};
use vonk_spatial::{Bvh, DynamicAabbTree, KdTree, RTree, SparseGrid, SpatialHash, SweepAndPrune};

pub fn bench(c: &mut Criterion) {
    let entries = super::scenes::row();
    let query = super::scenes::strip(4.);
    let moved = super::scenes::strip(40.);
    let ray = Ray3::try_new(Point3::new(-1., 0.5, 0.5), Vector3::X).unwrap();
    let points: Vec<_> = entries
        .iter()
        .map(|&(id, aabb)| (id, aabb.center()))
        .collect();
    let point = query.center();
    let bvh = Bvh::<3>::try_new(black_box(&entries)).unwrap();
    c.bench_function("Bvh/try_new/3d", |b| {
        b.iter(|| Bvh::<3>::try_new(black_box(&entries)))
    });
    c.bench_function("Bvh/len/3d", |b| b.iter(|| black_box(&bvh).len()));
    c.bench_function("Bvh/is_empty/3d", |b| b.iter(|| black_box(&bvh).is_empty()));
    c.bench_function("Bvh/bounds/3d", |b| b.iter(|| black_box(&bvh).bounds(7)));
    c.bench_function("Bvh/query_aabb/3d", |b| {
        b.iter(|| black_box(&bvh).query_aabb(query))
    });
    c.bench_function("Bvh/ray_candidates/3d", |b| {
        b.iter(|| black_box(&bvh).ray_candidates(ray))
    });
    let kd_tree = KdTree::<3>::try_new(black_box(&points)).unwrap();
    c.bench_function("KdTree/try_new/3d", |b| {
        b.iter(|| KdTree::<3>::try_new(black_box(&points)))
    });
    c.bench_function("KdTree/len/3d", |b| b.iter(|| black_box(&kd_tree).len()));
    c.bench_function("KdTree/is_empty/3d", |b| {
        b.iter(|| black_box(&kd_tree).is_empty())
    });
    c.bench_function("KdTree/point/3d", |b| {
        b.iter(|| black_box(&kd_tree).point(7))
    });
    c.bench_function("KdTree/nearest/3d", |b| {
        b.iter(|| black_box(&kd_tree).nearest(point))
    });
    c.bench_function("KdTree/k_nearest/3d", |b| {
        b.iter(|| black_box(&kd_tree).k_nearest(point, 8))
    });
    c.bench_function("KdTree/within_radius/3d", |b| {
        b.iter(|| black_box(&kd_tree).within_radius(point, 2.))
    });
    let make_dynamic_aabb_tree = || {
        let mut index = DynamicAabbTree::<3>::try_new(black_box(0.25)).unwrap();
        for &(id, bounds) in &entries {
            index.insert(id, bounds).unwrap();
        }
        index
    };
    let dynamic_aabb_tree = make_dynamic_aabb_tree();
    c.bench_function("DynamicAabbTree/try_new/3d", |b| {
        b.iter(|| DynamicAabbTree::<3>::try_new(black_box(0.25)))
    });
    c.bench_function("DynamicAabbTree/len/3d", |b| {
        b.iter(|| black_box(&dynamic_aabb_tree).len())
    });
    c.bench_function("DynamicAabbTree/is_empty/3d", |b| {
        b.iter(|| black_box(&dynamic_aabb_tree).is_empty())
    });
    c.bench_function("DynamicAabbTree/bounds/3d", |b| {
        b.iter(|| black_box(&dynamic_aabb_tree).bounds(7))
    });
    c.bench_function("DynamicAabbTree/insert/3d", |b| {
        b.iter_batched_ref(
            make_dynamic_aabb_tree,
            |index| index.insert(32, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("DynamicAabbTree/update/3d", |b| {
        b.iter_batched_ref(
            make_dynamic_aabb_tree,
            |index| index.update(7, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("DynamicAabbTree/remove/3d", |b| {
        b.iter_batched_ref(
            make_dynamic_aabb_tree,
            |index| index.remove(7),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("DynamicAabbTree/query_aabb/3d", |b| {
        b.iter(|| black_box(&dynamic_aabb_tree).query_aabb(query))
    });
    c.bench_function("DynamicAabbTree/overlapping_pairs/3d", |b| {
        b.iter(|| black_box(&dynamic_aabb_tree).overlapping_pairs())
    });
    let make_rtree = || {
        let mut index = RTree::<3>::new();
        for &(id, bounds) in &entries {
            index.insert(id, bounds).unwrap();
        }
        index
    };
    let rtree = make_rtree();
    c.bench_function("RTree/new/3d", |b| b.iter(RTree::<3>::new));
    c.bench_function("RTree/len/3d", |b| b.iter(|| black_box(&rtree).len()));
    c.bench_function("RTree/is_empty/3d", |b| {
        b.iter(|| black_box(&rtree).is_empty())
    });
    c.bench_function("RTree/bounds/3d", |b| {
        b.iter(|| black_box(&rtree).bounds(7))
    });
    c.bench_function("RTree/insert/3d", |b| {
        b.iter_batched_ref(
            make_rtree,
            |index| index.insert(32, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("RTree/update/3d", |b| {
        b.iter_batched_ref(
            make_rtree,
            |index| index.update(7, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("RTree/remove/3d", |b| {
        b.iter_batched_ref(make_rtree, |index| index.remove(7), BatchSize::LargeInput)
    });
    c.bench_function("RTree/query_aabb/3d", |b| {
        b.iter(|| black_box(&rtree).query_aabb(query))
    });
    let make_spatial_hash = || {
        let mut index = SpatialHash::<3>::try_new(Point3::ORIGIN, black_box(1.)).unwrap();
        for &(id, bounds) in &entries {
            index.insert(id, bounds).unwrap();
        }
        index
    };
    let spatial_hash = make_spatial_hash();
    c.bench_function("SpatialHash/try_new/3d", |b| {
        b.iter(|| SpatialHash::<3>::try_new(Point3::ORIGIN, black_box(1.)))
    });
    c.bench_function("SpatialHash/len/3d", |b| {
        b.iter(|| black_box(&spatial_hash).len())
    });
    c.bench_function("SpatialHash/is_empty/3d", |b| {
        b.iter(|| black_box(&spatial_hash).is_empty())
    });
    c.bench_function("SpatialHash/bounds/3d", |b| {
        b.iter(|| black_box(&spatial_hash).bounds(7))
    });
    c.bench_function("SpatialHash/insert/3d", |b| {
        b.iter_batched_ref(
            make_spatial_hash,
            |index| index.insert(32, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SpatialHash/update/3d", |b| {
        b.iter_batched_ref(
            make_spatial_hash,
            |index| index.update(7, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SpatialHash/remove/3d", |b| {
        b.iter_batched_ref(
            make_spatial_hash,
            |index| index.remove(7),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SpatialHash/query_aabb/3d", |b| {
        b.iter(|| black_box(&spatial_hash).query_aabb(query))
    });
    c.bench_function("SpatialHash/within_radius/3d", |b| {
        b.iter(|| black_box(&spatial_hash).within_radius(point, 2.))
    });
    let make_sweep_and_prune = || {
        let mut index = SweepAndPrune::<3>::default();
        for &(id, bounds) in &entries {
            index.insert(id, bounds).unwrap();
        }
        index
    };
    let sweep_and_prune = make_sweep_and_prune();
    c.bench_function("SweepAndPrune/insert/3d", |b| {
        b.iter_batched_ref(
            make_sweep_and_prune,
            |index| index.insert(32, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SweepAndPrune/update/3d", |b| {
        b.iter_batched_ref(
            make_sweep_and_prune,
            |index| index.update(7, moved),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SweepAndPrune/remove/3d", |b| {
        b.iter_batched_ref(
            make_sweep_and_prune,
            |index| index.remove(7),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SweepAndPrune/overlapping_pairs/3d", |b| {
        b.iter(|| black_box(&sweep_and_prune).overlapping_pairs())
    });
    let make_sparse_grid = || {
        let mut index = SparseGrid::<u8, 3>::try_new(Point3::ORIGIN, black_box(1.)).unwrap();
        index.insert([1; 3], 7);
        index
    };
    let sparse_grid = make_sparse_grid();
    c.bench_function("SparseGrid/try_new/3d", |b| {
        b.iter(|| SparseGrid::<u8, 3>::try_new(Point3::ORIGIN, black_box(1.)))
    });
    c.bench_function("SparseGrid/cell/3d", |b| {
        b.iter(|| black_box(&sparse_grid).cell(point))
    });
    c.bench_function("SparseGrid/get/3d", |b| {
        b.iter(|| black_box(&sparse_grid).get([1; 3]))
    });
    c.bench_function("SparseGrid/get_mut/3d", |b| {
        b.iter_batched_ref(
            make_sparse_grid,
            |index| index.get_mut([1; 3]).copied(),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SparseGrid/insert/3d", |b| {
        b.iter_batched_ref(
            make_sparse_grid,
            |index| index.insert([2; 3], 9),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SparseGrid/remove/3d", |b| {
        b.iter_batched_ref(
            make_sparse_grid,
            |index| index.remove([1; 3]),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("SparseGrid/iter/3d", |b| {
        b.iter(|| {
            black_box(&sparse_grid).iter().for_each(|entry| {
                black_box(entry);
            })
        })
    });
}
