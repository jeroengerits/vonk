#[path = "support/game.rs"]
pub mod game;
use vonk_recording::{replay::*, store::*, stream::*};
#[test]
fn live_replay_and_restored_runs_agree() {
    let mut baseline = None;
    for cadence in [&[1, 1, 1, 1][..], &[0, 2, 2, 0], &[0, 0, 4], &[3, 0, 1]] {
        for reverse in [true, false] {
            for inspect in [true, false] {
                let mut s = InMemoryEventStore::new(Limits {
                    page: 1,
                    ..Limits::default()
                });
                let live = game::run_session(&mut s, cadence, reverse, inspect).unwrap();
                let r = s.load_replay(game::SAVE).unwrap();
                let full = ReplayRunner::from_start::<game::Game>(&s, &r).unwrap().game;
                let restored = ReplayRunner::play::<game::Game>(&s, &r, None).unwrap().game;
                assert_eq!(live.image(), full.image());
                assert_eq!(restored.image(), full.image());
                assert_eq!(live.trace, full.trace);
                assert_eq!(restored.trace, full.trace[1..]);
                assert_eq!(
                    live.trace,
                    *baseline.get_or_insert_with(|| live.trace.clone())
                );
                assert_eq!((live.hp, live.counts), (0, [2, 1, 1]));
                assert!(full.effects.is_empty() && restored.effects.is_empty());
                assert_eq!(s.head(game::ID), Ok(Revision(4)));
            }
        }
    }
}
