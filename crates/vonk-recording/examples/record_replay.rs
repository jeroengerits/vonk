#[path = "../tests/support/game.rs"]
pub mod game;
use vonk_recording::{replay::*, store::*, stream::*};

/// Compares a live session with full replay and checkpoint reconstruction.
///
/// # Errors
/// Propagates recording, replay lookup and reconstruction failures.
///
/// # Panics
/// Panics if the checkpoint, state or trace differs from the expected run,
/// or if either reconstruction emits live effects.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut store = open_store(StoreConfig::Memory, Limits::default())?;
    let live = game::run_session(store.as_mut(), &[0, 2, 2, 0], true, true)?;
    let replay = store.load_replay(game::SAVE)?;
    let full = ReplayRunner::from_start::<game::Game>(&*store, &replay)?.game;
    let restored = ReplayRunner::play::<game::Game>(&*store, &replay, None)?;
    assert_eq!(restored.from, Revision(1));
    assert_eq!(full.image(), live.image());
    assert_eq!(restored.game.image(), live.image());
    assert_eq!((live.hp, live.counts), (0, [2, 1, 1]));
    assert_eq!(full.trace, live.trace);
    assert_eq!(restored.game.trace, live.trace[1..]);
    assert!(full.effects.is_empty() && restored.game.effects.is_empty());
    println!("Ticks 120–123: 0 HP, two hits, one death, one timer. S1 and full playback agree.");
    Ok(())
}
/// Runs the in-memory replay comparison.
///
/// # Errors
/// Propagates recording and replay errors from [`run`].
///
/// # Panics
/// Panics if any replay consistency check in [`run`] fails.
pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()
}
