use vonk_event::{Event, Sequence, Step};

#[test]
fn steps_order_by_tick_then_phase() {
    fn event<T: Event>() {}
    event::<String>();
    assert_eq!(Step::new(1, 0), Step { tick: 1, phase: 0 });
    assert_eq!(Step::new(0, 0), Step { tick: 0, phase: 0 });
    assert!(Step::new(1, 2) < Step::new(1, 3));
    assert!(Step::new(1, u16::MAX) < Step::new(2, 0));
    assert!(Sequence(0) < Sequence(1));
}
