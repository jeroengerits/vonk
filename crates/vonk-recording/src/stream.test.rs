use vonk_recording::stream::{Revision, TickBatch};

#[test]
fn empty_ticks_still_advance_the_revision() {
    let batch = TickBatch {
        tick: 7,
        events: vec![],
    };
    assert_eq!(Revision(0).advance(None, &batch), Ok(Revision(1)));
    assert!(Revision(1).advance(Some(7), &batch).is_err());
}
