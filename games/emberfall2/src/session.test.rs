#[path = "session.rs"]
mod session;

use emberfall2::{Command, Game};

#[test]
fn all_three_forges_can_be_completed_saved_and_replayed() {
    use Command::{Drop, Frost, Left, Right, Rotate, SoftDrop};
    let mut live = session::Session::new(1).unwrap();
    live.tick(&[Frost]).unwrap();
    let mut visited = [false; 3];
    for _ in 0..120 {
        let g = live.game();
        if g.is_over() {
            break;
        }
        visited[g.stage()] = true;
        let mut moves = Vec::new();
        for turns in 0..4 {
            for col in 0_usize..9 {
                let mut actions = vec![SoftDrop; 2];
                actions.extend(std::iter::repeat_n(Rotate, turns));
                actions.extend(std::iter::repeat_n(
                    if col < 4 { Left } else { Right },
                    col.abs_diff(4),
                ));
                actions.push(Drop);
                let mut next = g.clone();
                let out = next.tick(&actions);
                let mut penalty = 0;
                let mut last = None;
                for x in 0..9 {
                    let mut height = 0_i32;
                    for (i, row) in next.board().iter().enumerate() {
                        if row[x] != 0 {
                            height = height.max(16 - i as i32)
                        } else if height > 0 {
                            penalty += 55
                        }
                    }
                    penalty += height * 4 + (height - last.unwrap_or(height)).abs() * 3;
                    last = Some(height);
                }
                moves.push((penalty - 40 * out.cleared as i32, actions));
            }
        }
        live.tick(&moves.into_iter().min().unwrap().1).unwrap();
    }
    assert_eq!(visited, [true; 3]);
    assert!(live.game().won());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign");
    live.save(&path).unwrap();
    let restored = session::Session::load(&path).unwrap();
    let mut replay = restored.replay().unwrap();
    while replay.step() {}
    assert_eq!(live.game(), replay.game());
}
use session::{Session, load_best, save_best};
use std::{fs, path::Path};
use tempfile::tempdir;
use vonk_core::{
    recording::{
        replay::{Replay, portable},
        store::{InMemoryEventStore, Limits, StoreError},
        stream::{Revision, StreamAppender, StreamReader, TickBatch},
    },
    serialization,
};

#[test]
fn continue_and_replay_preserve_every_tick() {
    use Command::{Drop, Left, Right, Rotate, SoftDrop};
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    let mut live = Session::new(u64::MAX).unwrap();
    let mut expected = Game::new(u64::MAX);
    let mut states = vec![expected.clone()];
    let mut inputs: Vec<&[Command]> = vec![&[Left, Rotate], &[], &[SoftDrop, Right], &[Drop]];
    inputs.extend([&[][..]; 77]);
    for batch in inputs {
        expected.tick(batch);
        live.tick(batch).unwrap();
        assert_eq!(live.game(), &expected);
        states.push(expected.clone());
    }
    live.save(&path).unwrap();
    let mut resumed = Session::load(&path).unwrap();
    assert_eq!(resumed.game(), &expected);
    for batch in [&[Rotate, Right][..], &[], &[Drop, Left], &[]] {
        expected.tick(batch);
        live.tick(batch).unwrap();
        resumed.tick(batch).unwrap();
        assert_eq!(resumed.game(), live.game());
        assert_eq!(resumed.game(), &expected);
        states.push(expected.clone());
    }

    let mut playback = resumed.replay().unwrap();
    assert_eq!(playback.game(), &states[0]);
    for (index, state) in states.iter().enumerate().skip(1) {
        assert!(playback.step());
        assert_eq!(playback.progress(), (index, states.len() - 1));
        assert_eq!(playback.game(), state);
    }
    assert!(!playback.step());
    assert!(!playback.step());
    assert_eq!(resumed.game(), &expected);
}

#[test]
fn loading_an_earlier_save_replaces_the_abandoned_suffix_through_reshuffle() {
    use Command::{Drop, Left, Right};
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    let mut session = Session::new(73).unwrap();
    let mut expected = Game::new(73);
    session.tick(&[Drop]).unwrap();
    expected.tick(&[Drop]);
    session.save(&path).unwrap();
    session.tick(&[Right, Drop]).unwrap();
    session.tick(&[Drop]).unwrap();
    session = Session::load(&path).unwrap();
    assert_eq!(session.game(), &expected);
    let mut states = vec![expected.clone()];
    for commands in [
        &[Left, Left, Left, Left, Drop][..],
        &[Right, Right, Right, Right, Drop],
        &[Drop],
    ]
    .into_iter()
    .cycle()
    .take(9)
    {
        assert!(session.tick(commands).unwrap().locked);
        expected.tick(commands);
        assert_eq!(session.game(), &expected);
        states.push(expected.clone());
    }
    session.save(&path).unwrap();
    let restored = Session::load(&path).unwrap();
    assert_eq!(restored.game(), &expected);
    let mut replay = restored.replay().unwrap();
    for state in states {
        assert!(replay.step());
        assert_eq!(replay.game(), &state);
    }
    assert!(!replay.step());
}

#[test]
fn failed_append_and_failed_replacement_preserve_the_old_state() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    let old = Session::new(0).unwrap();
    old.save(&path).unwrap();
    let bytes = fs::read(&path).unwrap();
    let mut session = Session::with_limits(
        9,
        Limits {
            batches: 1,
            archive: 1,
            ..Limits::default()
        },
    )
    .unwrap();
    session.tick(&[]).unwrap();
    let before = session.game().clone();
    assert!(matches!(
        session.tick(&[Command::Drop]),
        Err(StoreError::Capacity)
    ));
    assert_eq!(session.game(), &before);
    let mut playback = session.replay().unwrap();
    assert!(playback.step());
    assert_eq!(playback.game(), &before);
    assert!(!playback.step());
    assert!(matches!(session.save(&path), Err(StoreError::Capacity)));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let prior = Session::load(&path).unwrap();
    assert_eq!(prior.game(), old.game());
    assert!(!prior.replay().unwrap().step());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn missing_corrupt_truncated_and_extended_saves_fail() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    assert!(Session::load(&path).is_err());
    let mut session = Session::new(1).unwrap();
    session.tick(&[Command::Rotate]).unwrap();
    session.save(&path).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..bytes.len() - 1]).unwrap();
    assert!(Session::load(&path).is_err());
    bytes.push(0);
    fs::write(&path, &bytes).unwrap();
    assert!(Session::load(&path).is_err());
    bytes.pop();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    fs::write(&path, bytes).unwrap();
    assert!(Session::load(&path).is_err());
}

#[test]
fn rejected_inputs_cannot_extend_the_replay() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    let mut session = Session::new(1).unwrap();
    assert!(session.tick(&[Command::Rotate; 65]).is_err());
    assert_eq!(session.game(), &Game::new(1));
    assert!(!session.replay().unwrap().step());
    let mut ticks = 0;
    for _ in 0..32 {
        ticks += 1;
        if session.tick(&[Command::Drop]).unwrap().game_over {
            break;
        }
    }
    assert!(session.game().is_over());
    assert!(session.tick(&[]).is_err());
    session.save(&path).unwrap();
    let restored = Session::load(&path).unwrap();
    assert_eq!(restored.game(), session.game());
    let mut replay = restored.replay().unwrap();
    for _ in 0..ticks {
        assert!(replay.step());
    }
    assert!(!replay.step());
    assert_eq!(replay.game(), session.game());
}

fn rewrite(path: &Path, mut replay: Replay, batch: TickBatch) {
    let mut store = InMemoryEventStore::new(Limits::default());
    let id = replay.stream_id;
    store.create_stream(id, replay.header.clone()).unwrap();
    replay.target = store.append(id, Revision(0), batch).unwrap();
    replay.prefix = store.prefix(id, replay.target).unwrap();
    portable::save_replay_path(&store, &replay, None, path).unwrap();
}

#[test]
fn valid_checksums_do_not_admit_foreign_headers_or_invalid_commands() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("run");
    let mut session = Session::new(5).unwrap();
    session.tick(&[Command::Drop, Command::Right]).unwrap();
    session.save(&path).unwrap();
    let file = portable::load_replay_path(&path, Limits::default(), |_| true).unwrap();
    let replay = file.descriptor();
    assert_eq!(replay.header.tick_rate, 60);
    assert_eq!(replay.header.seed, 5);
    let batch = file
        .read_range(replay.stream_id, Revision(0), replay.target)
        .unwrap()
        .batches
        .remove(0);
    for change in [
        |r: &mut Replay| r.stream_id.0 ^= 1,
        |r: &mut Replay| r.replay_id ^= 1,
        |r: &mut Replay| r.header.game ^= 1,
        |r: &mut Replay| r.header.rules += 1,
        |r: &mut Replay| r.header.state_version += 1,
        |r: &mut Replay| r.header.tick_rate += 1,
        |r: &mut Replay| r.header.config.push(0),
        |r: &mut Replay| r.header.initial.push(0),
    ] {
        let mut bad = replay.clone();
        change(&mut bad);
        rewrite(&path, bad, batch.clone());
        assert!(Session::load(&path).is_err());
    }
    for change in [
        |b: &mut TickBatch| b.tick += 1,
        |b: &mut TickBatch| b.events[0].phase += 1,
        |b: &mut TickBatch| b.events[0].schema ^= 1,
        |b: &mut TickBatch| b.events[0].version += 1,
        |b: &mut TickBatch| b.events[0].payload.clear(),
        |b: &mut TickBatch| b.events[0].payload.push(255),
        |b: &mut TickBatch| b.events[0].payload.resize(4096, 1),
        |b: &mut TickBatch| b.events.push(b.events[0].clone()),
    ] {
        let mut bad = batch.clone();
        change(&mut bad);
        rewrite(&path, replay.clone(), bad);
        assert!(Session::load(&path).is_err());
    }
}

#[test]
fn best_score_is_monotonic_and_independent_of_loading_a_run() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("best");
    assert_eq!(load_best(&path).unwrap(), 0);
    save_best(&path, 24).unwrap();
    save_best(&path, u64::MAX).unwrap();
    save_best(&path, 0).unwrap();
    assert_eq!(load_best(&path).unwrap(), u64::MAX);
    assert!(Session::load(&path).is_err());
    let save = dir.path().join("run");
    Session::new(0).unwrap().save(&save).unwrap();
    let loaded = Session::load(&save).unwrap();
    save_best(&path, loaded.game().score()).unwrap();
    assert_eq!(load_best(&path).unwrap(), u64::MAX);
    assert!(load_best(&save).is_err());
}

#[test]
fn damaged_or_incompatible_best_is_never_overwritten() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("best");
    save_best(&path, 10).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    let tag = bytes[..4].try_into().unwrap();
    let mut extended = bytes.clone();
    extended.push(0);
    bytes[12] ^= 1;
    for invalid in [
        bytes,
        extended,
        serialization::encode(tag, 2, &[0; 8], 8).unwrap(),
        serialization::encode(tag, 1, &[0; 7], 8).unwrap(),
        serialization::encode(*b"FAKE", 1, &[0; 8], 8).unwrap(),
        vec![0; 1024],
        vec![],
    ] {
        fs::write(&path, &invalid).unwrap();
        assert!(load_best(&path).is_err());
        assert!(save_best(&path, 99).is_err());
        assert_eq!(fs::read(&path).unwrap(), invalid);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert!(dir.path().join("best.lock").is_file());
    }
}

#[test]
fn a_busy_staging_file_keeps_both_writers_data_intact() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("best");
    let stage = dir.path().join("best.tmp.0");
    save_best(&path, 45).unwrap();
    fs::write(&stage, b"busy").unwrap();
    let lock = fs::File::create(dir.path().join("best.lock")).unwrap();
    lock.try_lock().unwrap();
    assert!(save_best(&path, 90).is_err());
    assert_eq!(load_best(&path).unwrap(), 45);
    drop(lock);
    save_best(&path, 90).unwrap();
    assert_eq!(load_best(&path).unwrap(), 90);
    assert_eq!(fs::read(stage).unwrap(), b"busy");
}
