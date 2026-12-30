use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Point2, Point3};
use vonk_spatial::*;

pub fn bench(c: &mut Criterion) {
    grid3(c);
    sparse_grid(c);
    sparse_voxel_octree(c);
    voxel_grid(c);
}

fn grid3(c: &mut Criterion) {
    let index = Grid3::<u8>::try_new([8; 3], Point3::ORIGIN, 1., vec![1; 512]).unwrap();
    c.bench_function("Grid3/try_new", |b| {
        b.iter_batched(
            || vec![1u8; 512],
            |data| Grid3::try_new([8; 3], Point3::ORIGIN, 1., data),
            criterion::BatchSize::SmallInput,
        )
    });
    let point = Point3::new(1.5, 2.25, 3.);
    c.bench_function("Grid3/cell", |b| b.iter(|| black_box(&index).cell(point)));
    c.bench_function("Grid3/get", |b| b.iter(|| black_box(&index).get([1; 3])));
    c.bench_function("Grid3/get_mut", |b| {
        b.iter_batched_ref(
            || Grid3::<u8>::try_new([8; 3], Point3::ORIGIN, 1., vec![1; 512]).unwrap(),
            |index| index.get_mut([1; 3]).copied(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Grid3/iter", |b| {
        b.iter(|| black_box(&index).iter().map(|&v| u32::from(v)).sum::<u32>())
    });
}

fn sparse_grid(c: &mut Criterion) {
    let index = {
        let mut index = SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap();
        index.insert([1, 1], 1);
        index
    };
    c.bench_function("SparseGrid/try_new", |b| {
        b.iter(|| SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap())
    });
    let point = Point2::new(-0.25, 2.);
    c.bench_function("SparseGrid/cell", |b| {
        b.iter(|| black_box(&index).cell(point))
    });
    c.bench_function("SparseGrid/get", |b| {
        b.iter(|| black_box(&index).get([1; 2]))
    });
    c.bench_function("SparseGrid/get_mut", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert([1, 1], 1);
                index
            },
            |index| index.get_mut([1; 2]).copied(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SparseGrid/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert([1, 1], 1);
                index
            },
            |index| index.insert([2; 2], 2),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SparseGrid/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SparseGrid::<u8, 2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert([1, 1], 1);
                index
            },
            |index| index.remove([1; 2]),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SparseGrid/iter", |b| {
        b.iter(|| {
            black_box(&index).iter().for_each(|entry| {
                black_box(entry);
            })
        })
    });
}

fn sparse_voxel_octree(c: &mut Criterion) {
    let index = {
        let mut index = SparseVoxelOctree::<u8>::try_new(3).unwrap();
        index.set([1; 3], 1).unwrap();
        index
    };
    c.bench_function("SparseVoxelOctree/try_new", |b| {
        b.iter(|| SparseVoxelOctree::<u8>::try_new(black_box(3)).unwrap())
    });
    c.bench_function("SparseVoxelOctree/get", |b| {
        b.iter(|| black_box(&index).get([1; 3]))
    });
    c.bench_function("SparseVoxelOctree/set", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SparseVoxelOctree::<u8>::try_new(3).unwrap();
                index.set([1; 3], 1).unwrap();
                index
            },
            |index| index.set([1; 3], 2),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SparseVoxelOctree/clear", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SparseVoxelOctree::<u8>::try_new(3).unwrap();
                index.set([1; 3], 1).unwrap();
                index
            },
            |index| index.clear([1; 3]),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SparseVoxelOctree/visit", |b| {
        b.iter(|| {
            black_box(&index).visit([0; 3], [8; 3], |key, v| {
                black_box((key, v));
            })
        })
    });
}

fn voxel_grid(c: &mut Criterion) {
    let index = {
        let mut index = VoxelGrid::<u8>::try_new([8; 3]).unwrap();
        index.set([1; 3], 1).unwrap();
        index
    };
    c.bench_function("VoxelGrid/try_new", |b| {
        b.iter(|| VoxelGrid::<u8>::try_new([8; 3]).unwrap())
    });
    c.bench_function("VoxelGrid/get", |b| {
        b.iter(|| black_box(&index).get([1; 3]))
    });
    c.bench_function("VoxelGrid/set", |b| {
        b.iter_batched_ref(
            || {
                let mut index = VoxelGrid::<u8>::try_new([8; 3]).unwrap();
                index.set([1; 3], 1).unwrap();
                index
            },
            |index| index.set([1; 3], 2),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("VoxelGrid/clear", |b| {
        b.iter_batched_ref(
            || {
                let mut index = VoxelGrid::<u8>::try_new([8; 3]).unwrap();
                index.set([1; 3], 1).unwrap();
                index
            },
            |index| index.clear([1; 3]),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("VoxelGrid/visit", |b| {
        b.iter(|| {
            black_box(&index).visit([0; 3], [8; 3], |key, v| {
                black_box((key, v));
            })
        })
    });
}
