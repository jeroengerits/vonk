use criterion::Criterion;
use std::hint::black_box;
use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3, Vector2, Vector3};
use vonk_spatial::*;

pub fn bench(c: &mut Criterion) {
    bsp_tree(c);
    bvh(c);
    kd_tree(c);
    octree(c);
    quad_tree(c);
    rtree(c);
}

fn bsp_tree(c: &mut Criterion) {
    let (entries, nodes) = super::scenes::partition();
    let bounds = super::scenes::strip(0.);
    let index = BspTree::try_new(&entries, &nodes).unwrap();
    c.bench_function("BspTree/try_new", |b| {
        b.iter(|| BspTree::try_new(&entries, &nodes).unwrap())
    });
    c.bench_function("BspTree/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("BspTree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("BspTree/bounds", |b| b.iter(|| black_box(&index).bounds(7)));
    c.bench_function("BspTree/locate", |b| {
        b.iter(|| black_box(&index).locate(Point3::ORIGIN))
    });
    c.bench_function("BspTree/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
}

fn bvh(c: &mut Criterion) {
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let index = Bvh::<2>::try_new(&[(7, bounds)]).unwrap();
    c.bench_function("Bvh/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("Bvh/is_empty", |b| b.iter(|| black_box(&index).is_empty()));
    c.bench_function("Bvh/bounds", |b| b.iter(|| black_box(&index).bounds(7)));
}

fn kd_tree(c: &mut Criterion) {
    let index = KdTree::<2>::try_new(&[(7, Point2::ORIGIN)]).unwrap();
    c.bench_function("KdTree/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("KdTree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
}

fn octree(c: &mut Criterion) {
    let moved = Aabb3::try_new(
        Point3::from_vector(Vector3::splat(3.)),
        Point3::from_vector(Vector3::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb3::try_new(Point3::ORIGIN, Point3::from_vector(Vector3::ONE)).unwrap();
    let root = Aabb3::try_new(Point3::ORIGIN, Point3::from_vector(Vector3::splat(8.))).unwrap();
    let index = {
        let mut index = Octree::try_new(root, 4, 5).unwrap();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("Octree/try_new", |b| {
        b.iter(|| Octree::try_new(root, 4, 5).unwrap())
    });
    c.bench_function("Octree/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("Octree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("Octree/bounds", |b| b.iter(|| black_box(&index).bounds(7)));
    c.bench_function("Octree/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = Octree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.insert(8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Octree/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = Octree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.update(7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Octree/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = Octree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.remove(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Octree/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
}

fn quad_tree(c: &mut Criterion) {
    let moved = Aabb2::try_new(
        Point2::from_vector(Vector2::splat(3.)),
        Point2::from_vector(Vector2::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let root = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::splat(8.))).unwrap();
    let index = {
        let mut index = QuadTree::try_new(root, 4, 5).unwrap();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("QuadTree/try_new", |b| {
        b.iter(|| QuadTree::try_new(root, 4, 5).unwrap())
    });
    c.bench_function("QuadTree/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("QuadTree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("QuadTree/bounds", |b| {
        b.iter(|| black_box(&index).bounds(7))
    });
    c.bench_function("QuadTree/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = QuadTree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.insert(8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("QuadTree/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = QuadTree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.update(7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("QuadTree/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = QuadTree::try_new(root, 4, 5).unwrap();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.remove(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("QuadTree/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
}

fn rtree(c: &mut Criterion) {
    let moved = Aabb2::try_new(
        Point2::from_vector(Vector2::splat(3.)),
        Point2::from_vector(Vector2::splat(4.)),
    )
    .unwrap();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::from_vector(Vector2::ONE)).unwrap();
    let index = {
        let mut index = RTree::<2>::new();
        index.insert(7, bounds).unwrap();
        index
    };
    c.bench_function("RTree/new", |b| b.iter(RTree::<2>::new));
    c.bench_function("RTree/len", |b| b.iter(|| black_box(&index).len()));
    c.bench_function("RTree/is_empty", |b| {
        b.iter(|| black_box(&index).is_empty())
    });
    c.bench_function("RTree/bounds", |b| b.iter(|| black_box(&index).bounds(7)));
    c.bench_function("RTree/insert", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.insert(8, bounds),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("RTree/update", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.update(7, moved),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("RTree/remove", |b| {
        b.iter_batched_ref(
            || {
                let mut index = RTree::<2>::new();
                index.insert(7, bounds).unwrap();
                index
            },
            |index| index.remove(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("RTree/query_aabb", |b| {
        b.iter(|| black_box(&index).query_aabb(bounds))
    });
}
