use criterion::Criterion;
use std::hint::black_box;
use vonk_recording::{
    replay::{portable::*, *},
    snapshot::{portable::*, *},
    store::*,
    stream::*,
};
#[path = "../../tests/support/damage.rs"]
mod damage;
use damage::*;

pub fn bench(c: &mut Criterion) {
    records(c);
    journal(c);
    images(c);
    playback(c);
    portable(c);
}

fn records(c: &mut Criterion) {
    let limits = Limits::default();
    let h = header();
    let data = h.encode();
    let tick = batch();
    let bytes = tick.encode();
    let prefix = h.prefix();
    c.bench_function("Revision/advance", |b| {
        b.iter(|| Revision(0).advance(None, black_box(&tick)))
    });
    c.bench_function("Revision/page", |b| {
        b.iter(|| Revision(8).page(Revision(0), Revision(8), black_box(4)))
    });
    c.bench_function("StreamHeader/validate", |b| {
        b.iter(|| black_box(&h).validate(&limits))
    });
    c.bench_function("StreamHeader/encode", |b| b.iter(|| black_box(&h).encode()));
    c.bench_function("StreamHeader/decode", |b| {
        b.iter(|| StreamHeader::decode(black_box(&data), &limits))
    });
    c.bench_function("StreamHeader/prefix", |b| b.iter(|| black_box(&h).prefix()));
    c.bench_function("TickBatch/validate", |b| {
        b.iter(|| black_box(&tick).validate(&limits))
    });
    c.bench_function("TickBatch/encode", |b| b.iter(|| black_box(&tick).encode()));
    c.bench_function("TickBatch/decode", |b| {
        b.iter(|| TickBatch::decode(black_box(&bytes), &limits))
    });
    c.bench_function("TickBatch/prefix", |b| {
        b.iter(|| black_box(&tick).prefix(prefix))
    });
}

fn journal(c: &mut Criterion) {
    let s = recorded();
    let r = s.load_replay(1).unwrap();
    let limits = Limits::default();
    let input = batch();
    c.bench_function("InMemoryEventStore/new", |b| {
        b.iter(|| InMemoryEventStore::new(black_box(limits)))
    });
    c.bench_function("StreamReader/limits", |b| b.iter(|| black_box(&s).limits()));
    c.bench_function("StreamReader/header", |b| {
        b.iter(|| s.header(black_box(ID)))
    });
    c.bench_function("StreamReader/read_range", |b| {
        b.iter(|| s.read_range(black_box(ID), ZERO, END))
    });
    c.bench_function("StreamReader/prefix", |b| {
        b.iter(|| s.prefix(black_box(ID), END))
    });
    c.bench_function("StreamAppender/append", |b| {
        b.iter_batched(
            || (empty(), batch()),
            |(mut s, input)| {
                let revision = s.append(ID, ZERO, input).unwrap();
                (s, revision)
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ReplayReader/load_replay", |b| {
        b.iter(|| s.load_replay(black_box(1)))
    });
    c.bench_function("ReplayStore/save_replay", |b| {
        b.iter_batched_ref(
            recorded,
            |s| s.save_replay(2, ID, END),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Replay/read_range", |b| {
        b.iter(|| r.read_range(black_box(&s), ZERO, END))
    });
    c.bench_function("Replay/reconcile_append", |b| {
        b.iter(|| reconcile_append(&s, ID, ZERO, black_box(&input)))
    });
    c.bench_function("RecordingStore/database_path", |b| {
        b.iter(|| black_box(&s).database_path())
    });
    c.bench_function("RecordingStore/import_replay", |b| {
        b.iter_batched_ref(
            || InMemoryEventStore::new(limits),
            |target| target.import_replay(&s, &r, None),
            criterion::BatchSize::SmallInput,
        )
    });
    #[cfg(feature = "sqlite")]
    c.bench_function("SqliteEventStore/open", |b| {
        b.iter_batched_ref(
            || {
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("store.db");
                (dir, path)
            },
            |(_, path)| SqliteEventStore::open(&*path, OpenMode::CreateNew, limits).unwrap(),
            criterion::BatchSize::PerIteration,
        )
    });
}

fn images(c: &mut Criterion) {
    let s = recorded();
    let image = s.load_snapshot(ID, END).unwrap();
    let data = image.encode();
    let limits = Limits::default();
    c.bench_function("Snapshot/capture", |b| {
        b.iter_batched(
            || vec![1],
            |state| Snapshot::capture(&s, ID, END, 1, state),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Snapshot/encode", |b| b.iter(|| black_box(&image).encode()));
    c.bench_function("Snapshot/decode", |b| {
        b.iter(|| Snapshot::decode(black_box(&data), &limits))
    });
    c.bench_function("Snapshot/validate", |b| {
        b.iter(|| black_box(&image).validate(&s))
    });
    c.bench_function("Snapshot/branch", |b| b.iter(|| black_box(&image).branch()));
    c.bench_function("SnapshotReader/load_snapshot", |b| {
        b.iter(|| s.load_snapshot(ID, black_box(END)))
    });
    c.bench_function("SnapshotReader/latest_at_or_before", |b| {
        b.iter(|| s.latest_at_or_before(ID, black_box(END)))
    });
    c.bench_function("SnapshotStore/save_snapshot", |b| {
        b.iter_batched(
            || (written(), image.clone()),
            |(mut target, image)| {
                target.save_snapshot(image).unwrap();
                target
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("RecordingStore/import_snapshot", |b| {
        b.iter_batched(
            || (written(), image.clone()),
            |(mut target, image)| {
                target.import_snapshot(image).unwrap();
                target
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn playback(c: &mut Criterion) {
    let s = recorded();
    let r = s.load_replay(1).unwrap();
    let h = header();
    let input = batch();
    let effects = || {
        let mut buf = EffectBuffer::new(10);
        buf.push(1, 1, 1u8).unwrap();
        buf
    };
    c.bench_function("ReplayRunner/from_start", |b| {
        b.iter(|| ReplayRunner::from_start::<Counter>(&s, black_box(&r)))
    });
    c.bench_function("ReplayRunner/play", |b| {
        b.iter(|| ReplayRunner::play::<Counter>(&s, black_box(&r), Some(END)))
    });
    c.bench_function("ReplayRunner/seek", |b| {
        b.iter(|| ReplayRunner::seek::<Counter>(&s, ID, black_box(END)))
    });
    c.bench_function("GameDriver/supports", |b| {
        b.iter(|| Counter::supports(black_box(1)))
    });
    c.bench_function("GameDriver/restore", |b| {
        b.iter(|| Counter::restore(black_box(&h), None))
    });
    c.bench_function("GameDriver/tick", |b| {
        b.iter_batched_ref(
            || Counter::restore(&h, None).unwrap(),
            |g| g.tick(&input, ExecutionMode::Replay),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EffectBuffer/new", |b| {
        b.iter(|| EffectBuffer::<u8>::new(black_box(10)))
    });
    c.bench_function("EffectBuffer/push", |b| {
        b.iter_batched_ref(
            || EffectBuffer::new(10),
            |buf| buf.push(1, 1, 1u8),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EffectBuffer/confirm", |b| {
        b.iter_batched_ref(
            effects,
            |buf| buf.confirm(1),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EffectBuffer/rewind", |b| {
        b.iter_batched_ref(
            effects,
            |buf| buf.rewind(0),
            criterion::BatchSize::SmallInput,
        )
    });
}

fn portable(c: &mut Criterion) {
    let s = recorded();
    let r = s.load_replay(1).unwrap();
    let image = s.load_snapshot(ID, END).unwrap();
    let limits = Limits::default();
    let mut bytes = Vec::new();
    let mut snapshot = Vec::new();
    save_replay_to(&s, &r, Some(&image), &mut bytes).unwrap();
    save_snapshot_to(&s, &image, &mut snapshot).unwrap();
    let loaded = load_replay_from(bytes.as_slice(), limits, |_| true).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("replay");
    let save = dir.path().join("snapshot");
    std::fs::write(&file, &bytes).unwrap();
    std::fs::write(&save, &snapshot).unwrap();
    c.bench_function("Portable/save_replay_to", |b| {
        b.iter_batched_ref(
            || Vec::with_capacity(bytes.len()),
            |output| save_replay_to(&s, &r, Some(&image), output),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Portable/save_snapshot_to", |b| {
        b.iter_batched_ref(
            || Vec::with_capacity(snapshot.len()),
            |output| save_snapshot_to(&s, &image, output),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Portable/load_replay_from", |b| {
        b.iter(|| load_replay_from(black_box(bytes.as_slice()), limits, |_| true))
    });
    c.bench_function("Portable/load_snapshot_from", |b| {
        b.iter(|| load_snapshot_from(black_box(snapshot.as_slice()), limits, |_| true))
    });
    c.bench_function("Portable/save_replay_path", |b| {
        b.iter(|| save_replay_path(&s, &r, Some(&image), black_box(&file)))
    });
    c.bench_function("Portable/save_snapshot_path", |b| {
        b.iter(|| save_snapshot_path(&s, &image, black_box(&save)))
    });
    c.bench_function("Portable/load_replay_path", |b| {
        b.iter(|| load_replay_path(black_box(&file), limits, |_| true))
    });
    c.bench_function("Portable/load_snapshot_path", |b| {
        b.iter(|| load_snapshot_path(black_box(&save), limits, |_| true))
    });
    c.bench_function("LoadedReplay/descriptor", |b| {
        b.iter(|| black_box(&loaded).descriptor())
    });
    c.bench_function("LoadedReplay/embedded_snapshot", |b| {
        b.iter(|| black_box(&loaded).embedded_snapshot())
    });
}
