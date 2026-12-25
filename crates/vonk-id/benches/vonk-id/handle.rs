use crate::{Body, value_operations};
use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_id::{Handle, HandlePool, HandlePoolSnapshot, SlotState};

type Pool = HandlePool<Body>;

fn occupied() -> (Pool, Handle<Body>) {
    let mut pool = Pool::default();
    let handle = pool.allocate().unwrap();
    (pool, handle)
}

fn reusable() -> Pool {
    let (mut pool, handle) = occupied();
    assert!(pool.release(handle));
    pool
}

pub fn bench(c: &mut Criterion) {
    let (pool, live) = occupied();
    let other = Handle::from_parts(live.slot(), 2).unwrap();
    value_operations(c, "Handle", live, other);
    c.bench_function("Handle/from_parts", |b| {
        b.iter(|| Handle::<Body>::from_parts(black_box(0), black_box(1)))
    });
    c.bench_function("Handle/slot", |b| b.iter(|| black_box(live).slot()));
    c.bench_function("Handle/generation", |b| {
        b.iter(|| black_box(live).generation())
    });
    c.bench_function("HandlePool/default", |b| b.iter(Pool::default));
    c.bench_function("HandlePool/allocate/fresh", |b| {
        b.iter_batched_ref(Pool::default, Pool::allocate, BatchSize::SmallInput)
    });
    c.bench_function("HandlePool/allocate/reuse", |b| {
        b.iter_batched_ref(reusable, Pool::allocate, BatchSize::SmallInput)
    });
    for (case, handle) in [("live", live), ("mismatch", other)] {
        c.bench_function(&format!("HandlePool/contains/{case}"), |b| {
            b.iter(|| black_box(&pool).contains(black_box(handle)))
        });
        c.bench_function(&format!("HandlePool/release/{case}"), |b| {
            b.iter_batched_ref(
                || occupied().0,
                |pool| pool.release(black_box(handle)),
                BatchSize::SmallInput,
            )
        });
    }
    snapshots(c);
}

fn snapshots(c: &mut Criterion) {
    let image = HandlePoolSnapshot {
        slots: [SlotState::Occupied(1), SlotState::Free(2)].repeat(128),
        free: (1..256).step_by(2).collect(),
    };
    let pool = Pool::from_snapshot(image.clone()).unwrap();
    c.bench_function("HandlePoolSnapshot/default", |b| {
        b.iter(HandlePoolSnapshot::default)
    });
    c.bench_function("HandlePool/snapshot", |b| {
        b.iter_with_large_drop(|| black_box(&pool).snapshot())
    });
    c.bench_function("HandlePool/from_snapshot", |b| {
        b.iter_batched(|| image.clone(), Pool::from_snapshot, BatchSize::LargeInput)
    });
    c.bench_function("HandlePool/restore", |b| {
        b.iter_batched(
            || (occupied().0, image.clone()),
            |(mut pool, image)| (pool.restore(image), pool),
            BatchSize::LargeInput,
        )
    });
}
