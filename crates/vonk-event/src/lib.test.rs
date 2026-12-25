use vonk_event::{Event, Sequence, Step};

#[test]
fn steps_order_by_tick_then_phase() {
    fn event<T: Event>() {}
    event::<String>();
    assert!(Step::new(1, 2) < Step::new(1, 3));
    assert!(Step::new(1, u16::MAX) < Step::new(2, 0));
    assert!(Sequence(0) < Sequence(1));
}
