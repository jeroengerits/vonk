use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_resource::ResourceStore;

#[path = "../../tests/support/stock.rs"]
mod stock;

fn resources(c: &mut Criterion) {
    let store = stock::store();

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
    let inputs = stock::INPUTS;
    for (case, outputs) in stock::OUTPUTS {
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
