use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::Aabb2;
use vonk_math::{Point2, Vector2};
use vonk_spatial::*;

pub fn bench(c: &mut Criterion) {
    dynamic_aabb_tree(c);
    spatial_hash(c);
    aabb_query(c);
    mutable_spatial_index(c);
}

fn dynamic_aabb_tree(c: &mut Criterion) {
    let moved = Aabb2::try_new(
        Point2::from_vector(Vector2::splat(3.)),
        Point2::from_vector(Vector2::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let index = {
        let mut index = DynamicAabbTree::<2>::try_new(0.25).unwrap();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("DynamicAabbTree/try_new", |b| {
        b.iter(|| DynamicAabbTree::<2>::try_new(black_box(0.25)).unwrap())
    });
    c.bench_function("DynamicAabbTree/len", |b| {
        b.iter(|| black_box(&index).len())
    });
    c.bench_function("DynamicAabbTree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("DynamicAabbTree/bounds", |b| {
        b.iter(|| black_box(&index).bounds(7))
    });
    c.bench_function("DynamicAabbTree/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = DynamicAabbTree::<2>::try_new(0.25).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.insert(8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("DynamicAabbTree/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = DynamicAabbTree::<2>::try_new(0.25).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.update(7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("DynamicAabbTree/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = DynamicAabbTree::<2>::try_new(0.25).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.remove(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("DynamicAabbTree/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
    let mut pairs = DynamicAabbTree::<2>::try_new(0.25).unwrap();
    for (id, x) in [(7, 0.), (8, 1.), (9, 2.125)] {
        pairs.insert(id, super::scenes::square(x)).unwrap();
    }
    c.bench_function("DynamicAabbTree/overlapping_pairs", |b| {
        b.iter(|| black_box(&pairs).overlapping_pairs())
    });
}

fn spatial_hash(c: &mut Criterion) {
    let moved = Aabb2::try_new(
        Point2::from_vector(Vector2::splat(3.)),
        Point2::from_vector(Vector2::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let index = {
        let mut index = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("SpatialHash/try_new", |b| {
        b.iter(|| SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap())
    });
    c.bench_function("SpatialHash/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("SpatialHash/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("SpatialHash/bounds", |b| {
        b.iter(|| black_box(&index).bounds(7))
    });
    c.bench_function("SpatialHash/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.insert(8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SpatialHash/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.update(7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SpatialHash/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = SpatialHash::<2>::try_new(Point2::ORIGIN, 1.).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.remove(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("SpatialHash/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
    c.bench_function("SpatialHash/within_radius", |b| {
        b.iter(|| black_box(&index).within_radius(Point2::ORIGIN, 2.))
    });
}

fn aabb_query(c: &mut Criterion) {
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let index = {
        let mut index = RTree::<2>::new();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("AabbQuery/query_aabb", |b| {
        b.iter(|| AabbQuery::query_aabb(black_box(&index), bounds))
    });
}

fn mutable_spatial_index(c: &mut Criterion) {
    let moved = Aabb2::try_new(
        Point2::from_vector(Vector2::splat(3.)),
        Point2::from_vector(Vector2::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    c.bench_function("MutableSpatialIndex/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| MutableSpatialIndex::insert(index, 8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("MutableSpatialIndex/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| MutableSpatialIndex::update(index, 7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("MutableSpatialIndex/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| MutableSpatialIndex::remove(index, 7),
            criterion::BatchSize::SmallInput,
        )
    });
}
