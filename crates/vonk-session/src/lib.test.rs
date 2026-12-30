use vonk_recording::stream::{Limits, StoreError};
use vonk_session::{Session, Simulation};

#[path = "../tests/support/score.rs"]
mod score;
use score::{BATCH, Command, Score};

#[test]
fn score_codec_and_ticks_distinguish_order_and_idle_time() {
    assert_eq!(Score::encode(&Command::Add), 1);
    assert_eq!(Score::encode(&Command::Double), 2);
    assert_eq!(Score::decode(1), Some(Command::Add));
    assert_eq!(Score::decode(2), Some(Command::Double));
    assert_eq!(Score::decode(0), None);
    assert_eq!(Score::decode(3), None);
    let mut game = Score::start(7);
    assert_eq!(game, Score { value: 7, ticks: 0 });
    assert_eq!(Score::tick(&mut game, &BATCH), 16);
    assert_eq!(Score::tick(&mut game, &[]), 16);
    assert_eq!(game.ticks, 2);
    let mut reversed = Score::start(7);
    assert_eq!(
        Score::tick(&mut reversed, &[Command::Double, Command::Add]),
        15
    );
}

#[test]
fn journal_capacity_rejects_a_tick_before_mutating_the_game() {
    let limits = Limits {
        batches: 1,
        ..Limits::default()
    };
    let mut run = Session::<Score>::with_limits(7, limits).unwrap();
    assert_eq!(run.game(), &Score { value: 7, ticks: 0 });
    assert_eq!(run.tick(&[Command::Add; 3]), Err(StoreError::Capacity));
    assert_eq!(run.tick(&BATCH), Ok(16));
    assert_eq!(run.tick(&[]), Err(StoreError::Capacity));
    assert_eq!(
        run.game(),
        &Score {
            value: 16,
            ticks: 1
        }
    );
    assert_eq!(run.replay().unwrap().progress(), (0, 1));
}

#[test]
fn replay_keeps_all_batches_after_stepping_and_rewinding() {
    let mut run = Session::<Score>::new(7).unwrap();
    assert_eq!(run.game(), &Score { value: 7, ticks: 0 });
    for _ in 0..32 {
        run.tick(&BATCH).unwrap();
        assert!(!Score::finished(run.game()));
        run.tick(&[]).unwrap();
    }
    assert!(Score::finished(run.game()));
    assert!(matches!(run.tick(&[]), Err(StoreError::Invalid(_))));
    let final_state = Score {
        value: (9_u64 << 32) - 2,
        ticks: 64,
    };
    assert_eq!(run.game(), &final_state);
    let mut replay = run.replay().unwrap();
    assert_eq!(replay.game(), &Score { value: 7, ticks: 0 });
    assert_eq!(replay.progress(), (0, 64));
    assert!(replay.step());
    assert_eq!(
        replay.game(),
        &Score {
            value: 16,
            ticks: 1
        }
    );
    assert_eq!(replay.progress(), (1, 64));
    assert_eq!(replay.pending(), Some([].as_slice()));
    let (seed, batches) = replay.recording();
    assert_eq!(seed, 7);
    let expected = [BATCH.as_slice(), &[]].repeat(32);
    assert_eq!(batches.collect::<Vec<_>>(), expected);
    assert_eq!(replay.progress(), (1, 64));
    replay.rewind();
    assert_eq!(replay.game(), &Score { value: 7, ticks: 0 });
    assert_eq!(replay.progress(), (0, 64));
    assert_eq!(replay.pending(), Some(BATCH.as_slice()));
    for (tick, batch) in expected.into_iter().enumerate() {
        assert_eq!(replay.pending(), Some(batch));
        assert!(replay.step());
        assert_eq!(replay.game().ticks, tick + 1);
    }
    assert_eq!(replay.pending(), None);
    assert!(!replay.step());
    assert_eq!(replay.progress(), (64, 64));
    assert_eq!(replay.game(), &final_state);
    assert_eq!(run.game(), &final_state);
}

#[test]
fn replacement_save_reconstructs_the_complete_run_and_rejects_corruption() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("save");
    let mut run = Session::<Score>::new(7).unwrap();
    run.save(&path).unwrap();
    for _ in 0..32 {
        run.tick(&BATCH).unwrap();
        run.tick(&[]).unwrap();
    }
    run.save(&path).unwrap();
    let loaded = Session::<Score>::load(&path).unwrap();
    assert_eq!(loaded.game(), run.game());
    let replay = loaded.replay().unwrap();
    let (seed, batches) = replay.recording();
    assert_eq!(seed, 7);
    assert_eq!(
        batches.collect::<Vec<_>>(),
        [BATCH.as_slice(), &[]].repeat(32)
    );
    assert!(Session::<Digits>::load(&path).is_err());
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.pop();
    std::fs::write(&path, bytes).unwrap();
    assert!(Session::<Score>::load(&path).is_err());
}

#[test]
fn exhausted_tape_can_grow_without_replaying_the_prefix() {
    let mut tape = vonk_session::CommandTape::from_bytes(&[]);
    assert!(tape.is_empty());
    assert_eq!(tape.step(), None);
    tape.push(7);
    assert_eq!(tape.step(), Some(7));
    assert_eq!(tape.step(), None);
    assert!(!tape.is_empty());
    tape.push(9);
    assert_eq!(tape.bytes(), &[7, 9]);
    assert_eq!((tape.len(), tape.remaining()), (2, 1));
    assert_eq!(tape.step(), Some(9));
    tape.rewind();
    assert_eq!(tape.remaining(), 2);
    assert_eq!([tape.step(), tape.step()], [Some(7), Some(9)]);
}

#[test]
fn compact_restore_is_independent_of_playback() {
    let mut bytes = [2, 1];
    let mut tape = vonk_session::CommandTape::from_bytes(&bytes);
    bytes[0] = 9;
    assert_ne!(tape.bytes(), bytes);
    tape.push(3);
    assert_eq!(tape.step(), Some(2));
    let mut visited = Vec::new();
    assert_eq!(
        tape.restore((), |_, code| {
            visited.push(code);
            if code == 1 { Err(code) } else { Ok(()) }
        }),
        Err(1)
    );
    assert_eq!(visited, [2, 1]);
    assert_eq!(tape.remaining(), 2);
    assert_eq!(
        tape.restore(0, |v, c| {
            *v = *v * 10 + u32::from(c);
            Ok::<_, ()>(())
        }),
        Ok(213)
    );
    assert_eq!(tape.remaining(), 2);
    assert_eq!(tape.step(), Some(1));
    assert_eq!(tape.step(), Some(3));
    assert_eq!(tape.step(), None);
    tape.rewind();
    assert_eq!(tape.step(), Some(2));
}
struct Digits;
impl Simulation for Digits {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 42;
    const SCHEMA: u64 = 12;
    const COMMANDS: u8 = 2;
    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(c: &u8) -> u8 {
        *c
    }
    fn decode(c: u8) -> Option<u8> {
        Some(c)
    }
    fn tick(game: &mut u64, commands: &[u8]) {
        *game *= 10;
        for &c in commands {
            *game = *game * 10 + u64::from(c);
        }
    }
}
#[test]
fn encoded_commands_and_empty_ticks_match_live_state() {
    let mut reference = Digits::start(3);
    let mut session = Session::<Digits>::with_limits(3, Default::default()).unwrap();
    for batch in [&[][..], &[1, 2][..]] {
        let decoded: Vec<_> = batch
            .iter()
            .map(|command| Digits::decode(Digits::encode(command)).unwrap())
            .collect();
        assert_eq!(decoded, batch);
        Digits::tick(&mut reference, &decoded);
        session.tick(batch).unwrap();
        assert_eq!(*session.game(), reference);
        assert!(!Digits::finished(&reference));
    }
    assert_eq!(reference, 30012);
}

#[test]
fn playback_retains_order_and_empty_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run");
    let mut run = Session::<Digits>::new(3).unwrap();
    run.tick(&[]).unwrap();
    run.tick(&[1, 2]).unwrap();
    assert!(run.tick(&[0; 3]).is_err());
    run.save(&path).unwrap();
    let resumed = Session::<Digits>::load(&path).unwrap();
    let mut playback = resumed.replay().unwrap();
    assert_eq!(playback.progress(), (0, 2));
    assert!(playback.step());
    assert_eq!(*playback.game(), 30);
    assert!(playback.step());
    assert!(!playback.step());
    assert_eq!(*resumed.game(), 30012);
    assert_eq!(playback.game(), resumed.game());
    playback.rewind();
    assert_eq!(playback.pending(), Some([].as_slice()));
    assert!(playback.step());
    assert_eq!(playback.pending(), Some([1, 2].as_slice()));
    assert_eq!(playback.recording().0, 3);
}
