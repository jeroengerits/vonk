use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_resource::ResourceStore;

fn resources(c: &mut Criterion) {
    let mut store = ResourceStore::new();
    store.declare(0, "g", 100).unwrap();
    store.declare(1, "bar", 10).unwrap();
    store.produce(0, 50).unwrap();

    let mut group = c.benchmark_group("ResourceStore");
    group.bench_function("new", |b| b.iter(ResourceStore::<i32>::new));
    group.bench_function("declare", |b| {
        b.iter_batched_ref(
            || store.clone(),
            |s| s.declare(black_box(2), "ml", 100),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("unit", |b| b.iter(|| store.unit(black_box(0))));
    group.bench_function("capacity", |b| b.iter(|| store.capacity(black_box(0))));
    group.bench_function("available", |b| b.iter(|| store.available(black_box(0))));
    group.bench_function("produce", |b| {
        b.iter_batched_ref(
            || store.clone(),
            |s| s.produce(0, black_box(5)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("consume", |b| {
        b.iter_batched_ref(
            || store.clone(),
            |s| s.consume(0, black_box(5)),
            BatchSize::SmallInput,
        )
    });
    let inputs = [(0, 10), (0, 20)];
    for (case, last) in [("success", 3), ("rollback", 10)] {
        let outputs = [(1, 2), (0, 5), (1, last)];
        group.bench_function(format!("convert/{case}"), |b| {
            b.iter_batched_ref(
                || store.clone(),
                |s| s.convert(black_box(&inputs), black_box(&outputs)),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

criterion_group!(benches, resources);
criterion_main!(benches);
