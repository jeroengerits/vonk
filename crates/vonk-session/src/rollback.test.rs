#[path = "../tests/support/score.rs"]
mod score;
use score::{
    BATCH,
    Command::{Add, Double},
    Score,
};
use vonk_session::{Rollback, RollbackError};

#[test]
fn correction_rebuilds_every_boundary_and_replaces_outcomes() {
    let mut run = Rollback::<Score>::new(7, 4);
    for batch in [&[Double, Add][..], &[], &[Double], &[Add]] {
        run.tick(batch).unwrap();
    }
    assert_eq!(run.game().value, 31);
    assert_eq!(run.correct(1, &BATCH).unwrap(), [16, 16, 32, 33]);
    for (tick, value) in [7, 16, 16, 32, 33].into_iter().enumerate() {
        assert_eq!(run.checkpoint(tick).unwrap().image, (value, tick));
    }
    assert_eq!(run.replay(1).unwrap(), [16, 32, 33]);
    assert!(run.replay(4).unwrap().is_empty());
    run.restore(2).unwrap();
    assert!(run.checkpoint(3).is_none());
    assert_eq!(run.tick(&[Add]).unwrap(), 17);
}

#[test]
fn authority_replaces_prefix_and_rejection_preserves_history() {
    let mut run = Rollback::<Score>::new(7, 2);
    for batch in [&[Add][..], &[], &[Double]] {
        run.tick(batch).unwrap();
    }
    assert!(run.checkpoint(0).is_none());
    assert_eq!(run.correct(1, &[]), Err(RollbackError::OutsideWindow));
    assert_eq!(run.replay(4), Err(RollbackError::OutsideWindow));
    assert_eq!(run.correct(3, &[Add; 3]), Err(RollbackError::Capacity));
    let mut authority = Rollback::<Score>::new(7, 2);
    authority.tick(&BATCH).unwrap();
    authority.tick(&[]).unwrap();
    let mut image = authority.checkpoint(2).unwrap().clone();
    image.seed = 0;
    assert_eq!(run.reconcile(&image), Err(RollbackError::WrongSeed));
    image.seed = 7;
    image.image.1 = 12;
    assert_eq!(run.reconcile(&image), Err(RollbackError::InvalidImage));
    assert_eq!(run.game().value, 16);
    assert_eq!(run.replay(1).unwrap(), [8, 16]);
    assert_eq!(
        run.reconcile(authority.checkpoint(2).unwrap()).unwrap(),
        [32]
    );
    assert!(run.checkpoint(1).is_none());
    assert_eq!(run.correct(2, &[]), Err(RollbackError::OutsideWindow));
    assert_eq!(run.correct(3, &[Add]).unwrap(), [17]);
}

#[test]
fn repeated_delayed_inputs_converge_after_eviction() {
    let mut run = Rollback::<Score>::new(2, 8);
    let mut reference = Rollback::<Score>::new(2, 64);
    for tick in 1..=64 {
        reference.tick(&BATCH).unwrap();
        run.tick(if tick % 8 == 1 { &[Add] } else { &BATCH })
            .unwrap();
        if tick % 8 == 0 {
            assert_ne!(run.current(), reference.current());
            run.correct(tick - 7, &BATCH).unwrap();
            for boundary in tick - 8..=tick {
                assert_eq!(run.checkpoint(boundary), reference.checkpoint(boundary));
            }
        }
    }
    assert!(run.reconcile(reference.current()).unwrap().is_empty());
    assert_eq!(run.game(), reference.game());
    assert!(run.checkpoint(63).is_none());
}

#[test]
fn zero_history_keeps_current_boundary_and_respects_terminal_state() {
    let mut run = Rollback::<Score>::new(1, 0);
    for _ in 0..64 {
        run.tick(&[]).unwrap();
    }
    assert_eq!(run.tick(&[]), Err(RollbackError::Finished));
    assert_eq!(run.restore(63), Err(RollbackError::OutsideWindow));
    assert_eq!(run.current().tick, 64);
    assert!(run.replay(64).unwrap().is_empty());
}
