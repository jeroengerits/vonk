use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_recording::store::Limits;
use vonk_session::{Checkpointed, CommandTape, Rollback, Session, Simulation};

#[cfg(feature = "multiplayer")]
mod multiplayer;

#[path = "../../tests/support/score.rs"]
mod score;
use score::{BATCH, Score};

fn sessions(c: &mut Criterion) {
    let history = || {
        let mut run = Rollback::<Score>::new(7, 16);
        for _ in 0..16 {
            run.tick(&BATCH).unwrap();
        }
        run
    };
    let run = history();
    let point = run.checkpoint(8).unwrap();
    c.bench_function("Checkpointed/capture", |b| {
        b.iter(|| Score::capture(black_box(run.game())))
    });
    c.bench_function("Checkpointed/restore", |b| {
        b.iter(|| Score::restore(8, black_box(&point.image)))
    });
    c.bench_function("Rollback/new", |b| {
        b.iter(|| Rollback::<Score>::new(black_box(7), 16))
    });
    c.bench_function("Rollback/game", |b| b.iter(|| black_box(&run).game()));
    c.bench_function("Rollback/current", |b| b.iter(|| black_box(&run).current()));
    c.bench_function("Rollback/checkpoint", |b| {
        b.iter(|| run.checkpoint(black_box(8)))
    });
    c.bench_function("Rollback/tick", |b| {
        b.iter_batched_ref(history, |r| r.tick(&BATCH).unwrap(), BatchSize::SmallInput)
    });
    c.bench_function("Rollback/restore", |b| {
        b.iter_batched_ref(history, |r| r.restore(8).unwrap(), BatchSize::SmallInput)
    });
    c.bench_function("Rollback/replay", |b| {
        b.iter_batched_ref(history, |r| r.replay(8).unwrap(), BatchSize::SmallInput)
    });
    c.bench_function("Rollback/correct", |b| {
        b.iter_batched_ref(
            history,
            |r| r.correct(9, &[]).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Rollback/reconcile", |b| {
        b.iter_batched_ref(
            history,
            |r| r.reconcile(point).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Simulation/start", |b| {
        b.iter(|| Score::start(black_box(7)))
    });
    c.bench_function("Simulation/encode", |b| {
        b.iter(|| Score::encode(black_box(&BATCH[1])))
    });
    c.bench_function("Simulation/decode", |b| {
        b.iter(|| Score::decode(black_box(2)))
    });
    c.bench_function("Simulation/tick", |b| {
        b.iter_batched_ref(
            || Score::start(7),
            |game| Score::tick(game, &BATCH),
            BatchSize::SmallInput,
        )
    });
    let start = || Session::<Score>::new(7).unwrap();
    let mut run = start();
    for _ in 0..Score::TICKS / 2 {
        run.tick(&BATCH).unwrap();
        run.tick(&[]).unwrap();
    }
    let final_game = run.game();
    c.bench_function("Simulation/finished", |b| {
        b.iter(|| Score::finished(black_box(final_game)))
    });
    let playback = || run.replay().unwrap();
    let mut replay = playback();
    assert!(replay.step());
    c.bench_function("Session/new", |b| b.iter(start));
    let limits = Limits::default();
    c.bench_function("Session/with_limits", |b| {
        b.iter(|| Session::<Score>::with_limits(black_box(7), limits))
    });
    c.bench_function("Session/game", |b| b.iter(|| black_box(&run).game()));
    c.bench_function("Session/tick", |b| {
        b.iter_batched_ref(start, |s| s.tick(&BATCH).unwrap(), BatchSize::SmallInput)
    });
    c.bench_function("Session/replay", |b| b.iter(playback));
    c.bench_function("Playback/step", |b| {
        b.iter_batched_ref(playback, |p| p.step(), BatchSize::LargeInput)
    });
    c.bench_function("Playback/rewind", |b| {
        b.iter_batched_ref(
            || {
                let mut p = playback();
                assert!(p.step());
                p
            },
            |p| p.rewind(),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Playback/game", |b| b.iter(|| black_box(&replay).game()));
    c.bench_function("Playback/progress", |b| {
        b.iter(|| black_box(&replay).progress())
    });
    c.bench_function("Playback/pending", |b| {
        b.iter(|| black_box(&replay).pending())
    });
    c.bench_function("Playback/recording", |b| {
        b.iter(|| {
            black_box(&replay)
                .recording()
                .1
                .map(|batch| black_box(batch).len())
                .sum::<usize>()
        })
    });
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("save");
    run.save(&file).unwrap();
    c.bench_function("Session/load", |b| {
        b.iter(|| Session::<Score>::load(&file).unwrap())
    });
    c.bench_function("Session/save", |b| b.iter(|| run.save(&file).unwrap()));
}

fn benches(c: &mut Criterion) {
    #[cfg(feature = "multiplayer")]
    multiplayer::benches(c);
    let bytes = [1; 128];
    let tape = || CommandTape::from_bytes(black_box(&bytes));
    let mut commands = tape();
    assert_eq!(commands.step(), Some(1));
    c.bench_function("CommandTape/from_bytes", |b| b.iter(tape));
    c.bench_function("CommandTape/bytes", |b| b.iter(|| commands.bytes()));
    c.bench_function("CommandTape/len", |b| b.iter(|| commands.len()));
    c.bench_function("CommandTape/is_empty", |b| b.iter(|| commands.is_empty()));
    c.bench_function("CommandTape/remaining", |b| b.iter(|| commands.remaining()));
    c.bench_function("CommandTape/push", |b| {
        b.iter_batched_ref(tape, |t| t.push(2), BatchSize::SmallInput)
    });
    c.bench_function("CommandTape/step", |b| {
        b.iter_batched_ref(tape, CommandTape::step, BatchSize::SmallInput)
    });
    c.bench_function("CommandTape/rewind", |b| {
        b.iter_batched_ref(
            || {
                let mut t = tape();
                t.step();
                t
            },
            CommandTape::rewind,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CommandTape/restore", |b| {
        b.iter(|| {
            commands.restore(0u32, |sum, code| {
                *sum += u32::from(code);
                Ok::<_, ()>(())
            })
        })
    });
}
criterion_group!(group, benches, sessions);
criterion_main!(group);
