use criterion::{Criterion, criterion_group, criterion_main};
use vonk_storage::{directory, read, update};
fn measure(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    update(&path, || Ok(Some(vec![1; 24]))).unwrap();
    c.bench_function("Storage/directory", |b| {
        b.iter(|| directory("CARGO_MANIFEST_DIR", ".").unwrap())
    });
    c.bench_function("Storage/read", |b| b.iter(|| read(&path, 24).unwrap()));
    c.bench_function("Storage/update", |b| {
        b.iter(|| update(&path, || Ok(Some(vec![1; 24]))).unwrap())
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
