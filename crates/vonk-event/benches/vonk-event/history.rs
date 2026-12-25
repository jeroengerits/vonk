use crate::{
    game::{self, Game, ID, SAVE},
    live::p95,
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use vonk_event::{replay::*, snapshot::*, store::*, stream::*};

pub(super) fn measure<T>(samples: usize, mut op: impl FnMut() -> T) -> u128 {
    drop(black_box(op()));
    let start = Instant::now();
    for _ in 0..samples {
        drop(black_box(op()));
    }
    start.elapsed().as_nanos() / samples as u128
}
pub fn run() {
    for count in [16, 2048] {
        let limits = Limits {
            page: 32,
            ..Limits::default()
        };
        session(
            "memory",
            open_store(StoreConfig::Memory, limits).unwrap(),
            count,
        );
        #[cfg(feature = "sqlite")]
        {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("game.db");
            let config = |mode| StoreConfig::Sqlite {
                path: path.clone(),
                mode,
            };
            let db = open_store(config(OpenMode::CreateNew), limits).unwrap();
            let before = std::fs::metadata(&path).unwrap().len();
            session("sqlite", db, count);
            let reopen = measure(5, || {
                open_store(config(OpenMode::OpenExisting), limits).unwrap()
            });
            let mut store = open_store(config(OpenMode::OpenExisting), limits).unwrap();
            let blocker = rusqlite::Connection::open(&path).unwrap();
            blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
            let next = game::hit(120 + count, 1);
            let start = Instant::now();
            let result = store.append(ID, Revision(count), next);
            let wait = start.elapsed();
            assert_eq!(result.unwrap_err().reason, StoreError::Busy);
            blocker.execute_batch("ROLLBACK").unwrap();
            println!(
                "sqlite ticks={count} reopen_ns={reopen} busy_wait_us={} db_growth_bytes={}",
                wait.as_micros(),
                std::fs::metadata(path).unwrap().len() - before
            );
        }
    }
}

fn session(label: &str, mut store: Box<dyn RecordingStore>, count: u64) {
    let s = store.as_mut();
    s.create_stream(ID, game::header()).unwrap();
    let mut game = Game::restore(&game::header(), None).unwrap();
    let mut samples = Vec::with_capacity(count as usize);
    let mut snapshot_ns = 0;
    for i in 0..count {
        let batch = if i < 4 {
            game::inputs()[i as usize].clone()
        } else {
            TickBatch {
                tick: 120 + i,
                events: vec![],
            }
        };
        game.tick(&batch, ExecutionMode::Live).unwrap();
        let start = Instant::now();
        let revision = s.append(ID, Revision(i), batch).unwrap();
        samples.push(start.elapsed());
        if i == count - 5 {
            let checkpoint = Snapshot::capture(s, ID, revision, 1, game.image()).unwrap();
            let start = Instant::now();
            s.save_snapshot(checkpoint).unwrap();
            snapshot_ns = start.elapsed().as_nanos();
        }
    }
    let target = Revision(count);
    s.save_replay(SAVE, ID, target).unwrap();
    let r = s.load_replay(SAVE).unwrap();
    let append = samples.iter().sum::<Duration>().as_nanos() / u128::from(count);
    let tail = p95(&mut samples).as_nanos();
    let read = measure(5, || {
        let mut from = Revision(0);
        loop {
            let p = s.read_range(ID, from, target).unwrap();
            black_box(p.batches);
            let Some(next) = p.next else { break };
            from = next;
        }
    });
    let lookup = measure(20, || s.latest_at_or_before(ID, target).unwrap().unwrap());
    let full = measure(5, || ReplayRunner::from_start::<Game>(s, &r).unwrap());
    let seek = measure(10, || ReplayRunner::play::<Game>(s, &r, None).unwrap());
    let image = s.latest_at_or_before(ID, target).unwrap().unwrap();
    super::portable::run(label, s, &r, &image);
    assert_eq!(
        game.image(),
        ReplayRunner::play::<Game>(s, &r, None)
            .unwrap()
            .game
            .image()
    );
    println!(
        "{label} ticks={count} append_ns={append} p95_ns={tail} read_ns={read} snapshot_ns={snapshot_ns} bytes={} nearest_ns={lookup} full_ns={full} seek_ns={seek}",
        image.encode().len()
    );
    if let Some(path) = s.database_path() {
        let mut wal = path.as_os_str().to_owned();
        wal.push("-wal");
        println!(
            "sqlite ticks={count} wal_bytes={}",
            std::fs::metadata(wal).unwrap().len()
        );
    }
}
