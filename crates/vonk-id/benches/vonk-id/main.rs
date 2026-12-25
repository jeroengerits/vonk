mod handle;
mod id;

use criterion::{Criterion, criterion_group, criterion_main};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::hint::black_box;

struct Body;

fn value_operations<T: Copy + Ord + Hash>(c: &mut Criterion, name: &str, a: T, b: T) {
    c.bench_function(&format!("{name}/eq"), |bench| {
        bench.iter(|| black_box(a) == black_box(b))
    });
    c.bench_function(&format!("{name}/cmp"), |bench| {
        bench.iter(|| black_box(a).cmp(&black_box(b)))
    });
    c.bench_function(&format!("{name}/hash"), |bench| {
        bench.iter_batched_ref(
            DefaultHasher::new,
            |hasher| {
                black_box(a).hash(hasher);
                hasher.finish()
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

criterion_group!(operations, id::bench, handle::bench);
criterion_main!(operations);
