use vonk_event::{
    Sequence, Step,
    trace::{Difference, TraceEntry, first_difference},
};

#[test]
fn final_payload_mismatch_yields_to_an_earlier_sequence_change() {
    let expected: Vec<_> = (0..32)
        .map(|tick| TraceEntry {
            topic: 1,
            step: Step::new(tick, 0),
            sequence: Sequence(tick),
            payload: vec![1],
        })
        .collect();
    let mut actual = expected.clone();
    assert_eq!(first_difference(&expected, &actual), None);
    actual[31].payload[0] = 2;
    assert_eq!(
        first_difference(&expected, &actual),
        Some(Difference {
            topic: 1,
            index: 31
        })
    );
    actual[7].sequence = Sequence(8);
    assert_eq!(
        first_difference(&expected, &actual),
        Some(Difference { topic: 1, index: 7 })
    );
}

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
