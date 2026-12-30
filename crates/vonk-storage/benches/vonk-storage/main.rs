use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::io::Write;
use vonk_storage::{Temporary, replace_checked, same_file, same_name};
fn benches(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    let other = dir.path().join("SLOT");
    let original = [1; 128];
    let replacement = [2; 128];
    std::fs::write(&path, original).unwrap();
    let (meta, cloned) = {
        let file = std::fs::File::open(&path).unwrap();
        let handle = file.try_clone().unwrap();
        (file.metadata().unwrap(), handle.metadata().unwrap())
    };
    c.bench_function("Storage/read", |b| {
        b.iter(|| vonk_storage::read(&path, 128).unwrap())
    });
    vonk_storage::update(&path, || Ok(None)).unwrap();
    c.bench_function("Storage/update/unchanged", |b| {
        b.iter(|| vonk_storage::update(&path, || Ok(None)).unwrap())
    });
    let existing = dir.path().canonicalize().unwrap();
    let fallback = existing.to_str().unwrap();
    assert!(std::env::var_os("VONK_BENCH_DATA").is_none());
    c.bench_function("Storage/directory/existing", |b| {
        b.iter(|| vonk_storage::directory("VONK_BENCH_DATA", fallback).unwrap())
    });
    c.bench_function("Storage/same_name", |b| b.iter(|| same_name(&path, &other)));
    c.bench_function("Storage/same_file", |b| {
        b.iter(|| same_file(&meta, std::hint::black_box(&cloned)))
    });
    c.bench_function("Temporary/spool", |b| {
        b.iter_batched(
            || (),
            |()| Temporary::spool().unwrap(),
            BatchSize::PerIteration,
        )
    });
    std::fs::write(dir.path().join("slot.tmp.0"), b"busy").unwrap();
    c.bench_function("Storage/replace_checked", |b| {
        b.iter_batched(
            || std::fs::write(&path, original).unwrap(),
            |()| {
                replace_checked(
                    &path,
                    |_| Ok(()),
                    |file| file.write_all(&replacement),
                    |e| e,
                )
                .unwrap()
            },
            BatchSize::PerIteration,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
