use vonk_event::prelude::*;

#[test]
fn gameplay_phase() {
    assert_eq!(Step::new(120, 30).phase, 30);
}
