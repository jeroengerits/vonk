use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_id::{Handle, HandlePool, Id, IdGenerator};

#[path = "../../tests/support/pool.rs"]
mod pool;

fn benches(c: &mut Criterion) {
    let prepared = || HandlePool::<u8>::from_snapshot(pool::image()).unwrap();
    let pool = prepared();
    let handle = Handle::<u8>::from_parts(1, 7).unwrap();
    let raw = (1_u64 << 40) + 7;
    let id = Id::<u8>::new(raw).unwrap();
    let resume = || IdGenerator::<u8>::from_snapshot(Some(raw)).unwrap();
    let mut ids = resume();
    ids.issue().unwrap();
    c.bench_function("Id/new", |b| b.iter(|| Id::<u8>::new(black_box(raw))));
    c.bench_function("Id/get", |b| b.iter(|| black_box(id).get()));
    c.bench_function("IdGenerator/issue", |b| {
        b.iter_batched(
            resume,
            |mut ids| {
                let issued = ids.issue();
                (ids, issued)
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("IdGenerator/snapshot", |b| {
        b.iter(|| black_box(&ids).snapshot())
    });
    c.bench_function("IdGenerator/from_snapshot", |b| {
        b.iter(|| IdGenerator::<u8>::from_snapshot(black_box(Some(raw))))
    });
    c.bench_function("Handle/from_parts", |b| {
        b.iter(|| Handle::<u8>::from_parts(black_box(1), black_box(7)))
    });
    c.bench_function("Handle/slot", |b| b.iter(|| black_box(handle).slot()));
    c.bench_function("Handle/generation", |b| {
        b.iter(|| black_box(handle).generation())
    });
    c.bench_function("HandlePool/allocate", |b| {
        b.iter_batched_ref(
            HandlePool::<u8>::default,
            |pool| pool.allocate(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("HandlePool/allocate/reuse", |b| {
        b.iter_batched_ref(
            prepared,
            |pool| pool.allocate(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("HandlePool/release", |b| {
        b.iter_batched_ref(
            prepared,
            |p| p.release(handle),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("HandlePool/contains", |b| {
        b.iter(|| pool.contains(black_box(handle)))
    });
    c.bench_function("HandlePool/snapshot", |b| {
        b.iter(|| black_box(&pool).snapshot())
    });
    c.bench_function("HandlePool/from_snapshot", |b| {
        b.iter_batched(
            pool::image,
            HandlePool::<u8>::from_snapshot,
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("HandlePool/restore", |b| {
        b.iter_batched(
            || {
                let mut destination = HandlePool::<u8>::default();
                destination.allocate().unwrap();
                (destination, pool::image())
            },
            |(mut p, s)| {
                p.restore(s).unwrap();
                p
            },
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
