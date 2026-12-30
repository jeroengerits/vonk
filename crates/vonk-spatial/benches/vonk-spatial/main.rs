mod grids_and_voxels;
mod indexes;
#[path = "../../tests/support/scenes.rs"]
mod scenes;
mod three_dimensional;
mod trees;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_geometry::Ray2;
use vonk_math::{Point2, Vector2};
use vonk_spatial::{Bvh, Grid2, KdTree, SweepAndPrune};

fn benches(c: &mut Criterion) {
    let boxes: Vec<_> = (0..128).map(|i| (i, scenes::square(i as f32))).collect();
    let tree = Bvh::<2>::try_new(&boxes).unwrap();
    let ray = Ray2::try_new(Point2::new(1.5, -1.), Vector2::Y).unwrap();
    c.bench_function("Bvh/try_new/128", |b| {
        b.iter(|| Bvh::<2>::try_new(black_box(&boxes)))
    });
    c.bench_function("Bvh/query_aabb", |b| {
        b.iter(|| tree.query_aabb(black_box(boxes[64].1)))
    });
    c.bench_function("Bvh/ray_candidates", |b| {
        b.iter(|| tree.ray_candidates(black_box(ray)))
    });
}
fn grids(c: &mut Criterion) {
    let grid = || Grid2::try_new([16, 16], Point2::ORIGIN, 1., vec![1u8; 256]).unwrap();
    let cells = grid();
    c.bench_function("Grid2/try_new", |b| {
        b.iter_batched(
            || vec![1u8; 256],
            |values| Grid2::try_new([16, 16], Point2::ORIGIN, 1., values),
            BatchSize::SmallInput,
        )
    });
    let query = Point2::new(8.5, 2.25);
    c.bench_function("Grid2/cell", |b| b.iter(|| cells.cell(black_box(query))));
    c.bench_function("Grid2/get", |b| b.iter(|| cells.get(black_box([8, 2]))));
    c.bench_function("Grid2/get_mut", |b| {
        b.iter_batched_ref(grid, |g| g.get_mut([8, 2]).copied(), BatchSize::SmallInput)
    });
    c.bench_function("Grid2/iter", |b| {
        b.iter(|| black_box(&cells).iter().map(|&x| u32::from(x)).sum::<u32>())
    });
    let points: Vec<_> = (0..256)
        .map(|i| (i, Point2::new((i % 16) as f32, (i / 16) as f32)))
        .collect();
    let tree = KdTree::<2>::try_new(&points).unwrap();
    let q = query;
    c.bench_function("KdTree/try_new", |b| {
        b.iter(|| KdTree::<2>::try_new(black_box(&points)))
    });
    c.bench_function("KdTree/point", |b| b.iter(|| tree.point(black_box(42))));
    c.bench_function("KdTree/nearest", |b| b.iter(|| tree.nearest(black_box(q))));
    c.bench_function("KdTree/k_nearest", |b| {
        b.iter(|| tree.k_nearest(black_box(q), 8))
    });
    c.bench_function("KdTree/within_radius", |b| {
        b.iter(|| tree.within_radius(black_box(q), 3.))
    });
}

fn sweep(c: &mut Criterion) {
    let bounds = scenes::square;
    let scene = || {
        let mut sweep = SweepAndPrune::<2>::default();
        for id in 0..64 {
            sweep.insert(id, bounds(id as f32)).unwrap();
        }
        sweep
    };
    let next = bounds(64.);
    c.bench_function("SweepAndPrune/insert", |b| {
        b.iter_batched_ref(scene, |s| s.insert(64, next), BatchSize::SmallInput)
    });
    c.bench_function("SweepAndPrune/update", |b| {
        b.iter_batched_ref(scene, |s| s.update(32, next), BatchSize::SmallInput)
    });
    c.bench_function("SweepAndPrune/remove", |b| {
        b.iter_batched_ref(scene, |s| s.remove(32), BatchSize::SmallInput)
    });
    let sweep = scene();
    c.bench_function("SweepAndPrune/overlapping_pairs", |b| {
        b.iter(|| black_box(&sweep).overlapping_pairs())
    });
}
criterion_group!(
    group,
    grids_and_voxels::bench,
    trees::bench,
    three_dimensional::bench,
    indexes::bench,
    benches,
    grids,
    sweep
);
criterion_main!(group);
