use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_checksum::crc32c;

fn benches(c: &mut Criterion) {
    let block = [0xa5; 4096];
    c.bench_function("Checksum/crc32c/4KiB", |b| {
        b.iter(|| crc32c(0, black_box(&block)))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
