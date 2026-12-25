use vonk_debug::*;
#[test]
fn paused_time_never_accumulates() {
    let mut c = Controls::default();
    c.apply(Action::Pause);
    assert_eq!(c.advance(u64::MAX), Advance::Steps(0));
    for _ in 0..2 {
        c.apply(Action::Step);
    }
    assert_eq!(c.advance(1), Advance::Steps(2));
    assert_eq!(c.advance(1), Advance::Steps(0));
    c.apply(Action::Resume);
    assert_eq!(c.advance(u64::MAX), Advance::Elapsed(0));
    assert_eq!(c.advance(3), Advance::Elapsed(3));
}
