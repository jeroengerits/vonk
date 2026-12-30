use vonk_debug::*;
#[test]
fn paused_time_never_accumulates() {
    let mut c = Controls::default();
    assert!(!c.paused());
    c.apply(Action::Pause);
    assert!(c.paused());
    assert!(!c.overlay && !c.collisions && !c.spatial);
    c.apply(Action::Overlay);
    assert!(c.overlay && !c.collisions && !c.spatial && c.paused());
    c.apply(Action::Overlay);
    assert_eq!(c.advance(u64::MAX), Advance::Steps(0));
    for _ in 0..2 {
        c.apply(Action::Step);
    }
    assert!(c.paused());
    assert_eq!(c.advance(16_666_667), Advance::Steps(2));
    assert!(c.paused());
    assert_eq!(c.advance(1), Advance::Steps(0));
    c.apply(Action::Resume);
    assert!(!c.paused());
    assert_eq!(c.advance(u64::MAX), Advance::Elapsed(0));
    assert_eq!(c.advance(3), Advance::Elapsed(3));
}
