#[path = "../tests/support/game.rs"]
pub mod game;
use vonk_event::{replay::*, store::*, stream::*};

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
pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()
}
