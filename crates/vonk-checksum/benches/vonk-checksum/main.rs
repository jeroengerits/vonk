use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_checksum::crc32c;

fn checksum(c: &mut Criterion) {
    let bytes = [42; 1024];
    c.bench_function("Frame/crc32c/1k", |b| {
        b.iter(|| crc32c(0, black_box(&bytes)))
    });
}

criterion_group!(benches, checksum);
criterion_main!(benches);
