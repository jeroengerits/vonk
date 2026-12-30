use vonk_recording::stream::{Limits, Revision, TickBatch};

#[test]
fn pages_stop_at_the_target_and_reject_invalid_ranges() {
    let head = Revision(8);
    assert_eq!(head.page(Revision(0), head, 4), Ok(Revision(4)));
    assert_eq!(head.page(Revision(4), Revision(6), 4), Ok(Revision(6)));
    assert!(head.page(head, Revision(7), 1).is_err());
    assert!(head.page(head, Revision(9), 1).is_err());
    assert!(head.page(head, head, 0).is_err());
}

#[test]
fn empty_ticks_still_advance_the_revision() {
    let batch = TickBatch {
        tick: 7,
        events: vec![],
    };
    assert_eq!(Revision(0).advance(None, &batch), Ok(Revision(1)));
    assert!(Revision(1).advance(Some(7), &batch).is_err());
    let limits = Limits::default();
    let bytes = batch.encode();
    assert_eq!(bytes.len(), 16);
    assert_eq!(
        batch.validate(&limits).unwrap(),
        bytes.len() + size_of::<u64>()
    );
    assert_eq!(TickBatch::decode(&bytes, &limits).unwrap(), batch);
    assert!(TickBatch::decode(&bytes[..bytes.len() - 1], &limits).is_err());
}
