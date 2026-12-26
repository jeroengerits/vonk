use criterion::{Criterion, criterion_group, criterion_main};
fn benches(c: &mut Criterion) {
    c.bench_function("Frame/encoded_size", |b| {
        b.iter(|| vonk_serialization::encoded_size(std::hint::black_box(128)))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
