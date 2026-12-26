use criterion::{Criterion, criterion_group, criterion_main};
use std::io::Write;
use vonk_storage::{Temporary, replace_checked, same_file, same_name};
fn benches(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    let other = dir.path().join("SLOT");
    let meta = dir.path().metadata().unwrap();
    c.bench_function("Storage/same_name", |b| b.iter(|| same_name(&path, &other)));
    c.bench_function("Storage/same_file", |b| {
        b.iter(|| same_file(&meta, std::hint::black_box(&meta)))
    });
    c.bench_function("Temporary/spool", |b| {
        b.iter(|| Temporary::spool().unwrap())
    });
    c.bench_function("Storage/replace_checked", |b| {
        b.iter(|| {
            replace_checked(&path, |_| Ok(()), |file| file.write_all(&[1; 128]), |e| e).unwrap()
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
