use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_session::{Session, Simulation};
struct Counter;
impl Simulation for Counter {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 1;
    const SCHEMA: u64 = 2;
    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(command: &u8) -> u8 {
        *command
    }
    fn decode(code: u8) -> Option<u8> {
        Some(code)
    }
    fn tick(game: &mut u64, commands: &[u8]) {
        *game += commands.len() as u64;
    }
}
type Run = Session<Counter>;
fn measure(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run");
    let mut run = Run::new(1).unwrap();
    for _ in 0..60 {
        run.tick(&[1, 2]).unwrap();
    }
    run.save(&path).unwrap();
    let playback = run.replay().unwrap();
    c.bench_function("Playback/recording", |b| {
        b.iter(|| black_box(&playback).recording())
    });
    c.bench_function("Playback/pending", |b| {
        b.iter(|| black_box(&playback).pending())
    });
    c.bench_function("Playback/rewind", |b| {
        b.iter_batched_ref(
            || {
                let mut p = run.replay().unwrap();
                let _ = p.step();
                p
            },
            |p| p.rewind(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Session/new", |b| {
        b.iter(|| Run::new(black_box(1)).unwrap())
    });
    c.bench_function("Session/with_limits", |b| {
        b.iter(|| Run::with_limits(black_box(1), Default::default()).unwrap())
    });
    c.bench_function("Session/game", |b| b.iter(|| black_box(&run).game()));
    c.bench_function("Session/tick", |b| {
        b.iter_batched_ref(
            || Run::new(1).unwrap(),
            |r| r.tick(&[1, 2]).unwrap(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Session/replay", |b| b.iter(|| run.replay().unwrap()));
    c.bench_function("Session/save", |b| b.iter(|| run.save(&path).unwrap()));
    c.bench_function("Session/load", |b| b.iter(|| Run::load(&path).unwrap()));
    c.bench_function("Playback/game", |b| b.iter(|| black_box(&playback).game()));
    c.bench_function("Playback/progress", |b| {
        b.iter(|| black_box(&playback).progress())
    });
    c.bench_function("Playback/step", |b| {
        b.iter_batched_ref(
            || run.replay().unwrap(),
            |p| p.step(),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
