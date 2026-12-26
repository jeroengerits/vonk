use vonk_event::{
    Sequence, Step,
    trace::{Difference, TraceEntry, first_difference},
};

#[test]
fn compares_each_topic_in_fifo_order() {
    let entry = |topic, index| TraceEntry {
        topic,
        sequence: Sequence(index),
        step: Step::new(index, 0),
        payload: vec![],
    };
    let live = [entry(2, 0), entry(1, 0), entry(2, 1)];
    let replay = [entry(1, 0), entry(2, 0), entry(2, 1)];
    assert_eq!(first_difference(&live, &replay), None);
    assert_eq!(
        first_difference(&live, &replay[..2]),
        Some(Difference { topic: 2, index: 1 })
    );
}
