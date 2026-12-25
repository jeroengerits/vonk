use crate::{Body, value_operations};
use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_id::{Id, IdGenerator};

pub fn bench(c: &mut Criterion) {
    let id = Id::<Body>::new(42).unwrap();
    value_operations(c, "Id", id, Id::new(43).unwrap());
    c.bench_function("Id/new", |b| b.iter(|| Id::<Body>::new(black_box(42))));
    c.bench_function("Id/get", |b| b.iter(|| black_box(id).get()));
    c.bench_function("IdGenerator/default", |b| {
        b.iter(IdGenerator::<Body>::default)
    });
    for (case, cursor) in [
        ("next", Some(42)),
        ("last", Some(u64::MAX)),
        ("exhausted", None),
    ] {
        c.bench_function(&format!("IdGenerator/issue/{case}"), |b| {
            b.iter_batched_ref(
                || IdGenerator::<Body>::from_snapshot(cursor).unwrap(),
                IdGenerator::issue,
                BatchSize::SmallInput,
            )
        });
    }
    let ids = IdGenerator::<Body>::default();
    c.bench_function("IdGenerator/snapshot", |b| {
        b.iter(|| black_box(&ids).snapshot())
    });
    c.bench_function("IdGenerator/from_snapshot", |b| {
        b.iter(|| IdGenerator::<Body>::from_snapshot(black_box(Some(42))))
    });
}
