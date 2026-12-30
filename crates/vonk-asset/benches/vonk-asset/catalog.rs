use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use std::time::{Duration, Instant};
use vonk_asset::{Catalog, Dependencies, Handle, read_async};

fn time_dependency_reads(
    count: u64,
    read: fn(&mut Dependencies<'_>, &Handle<usize>) -> usize,
) -> Duration {
    let key = Handle::<usize>::new("size");
    let elapsed = Handle::<Duration>::new("elapsed");
    let mut catalog = Catalog::new(32);
    catalog
        .install(&key, vec![1], |bytes, _| Ok(bytes.len()))
        .unwrap();
    catalog
        .install(&elapsed, Vec::new(), move |_, deps| {
            let start = Instant::now();
            for _ in 0..count {
                black_box(read(deps, black_box(&key)));
            }
            Ok(start.elapsed())
        })
        .unwrap();
    *catalog.get(&elapsed).unwrap()
}

pub fn benches(c: &mut Criterion) {
    let key = Handle::<usize>::new("size");
    let setup = || {
        let mut catalog = Catalog::new(32);
        catalog
            .install(&key, vec![1], |data, _| Ok(data.len()))
            .unwrap();
        catalog
    };
    let catalog = setup();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let new_watch = || vonk_asset::FileWatch::new(std::time::Duration::ZERO, 8192);
    c.bench_function("FileWatch/new", |b| b.iter(new_watch));
    let mut watch = new_watch();
    c.bench_function("FileWatch/poll", |b| {
        b.iter(|| watch.poll(std::time::Duration::ZERO, [path.as_path()]))
    });
    c.bench_function("Catalog/reload_files", |b| {
        b.iter_batched_ref(
            || {
                let mut c = Catalog::new(8192);
                c.install(&key, vec![], |data, _| Ok(data.len())).unwrap();
                c
            },
            |c| c.reload_files(&[("size", &path)]).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Handle/new", |b| b.iter(|| Handle::<usize>::new("size")));
    c.bench_function("Handle/name", |b| b.iter(|| key.name()));
    c.bench_function("Catalog/new", |b| b.iter(|| Catalog::new(32)));
    c.bench_function("Catalog/get", |b| b.iter(|| catalog.get(&key)));
    c.bench_function("Catalog/install", |b| {
        b.iter_batched(
            || (Catalog::new(32), vec![1]),
            |(mut catalog, data)| {
                catalog
                    .install(&key, data, |bytes, _| Ok(bytes.len()))
                    .unwrap();
                catalog
            },
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Catalog/reload", |b| {
        b.iter_batched(
            || (setup(), vec![2, 3]),
            |(mut catalog, data)| {
                let changed = catalog.reload(&key, data).unwrap();
                (catalog, changed)
            },
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Dependencies/get", |b| {
        b.iter_custom(|count| time_dependency_reads(count, |deps, key| *deps.get(key).unwrap()))
    });
    c.bench_function("read_async", |b| {
        b.iter(|| read_async(&b"abc"[..], 3).unwrap().join().unwrap())
    });
}
