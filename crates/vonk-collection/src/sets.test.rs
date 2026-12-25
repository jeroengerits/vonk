use vonk_collection::CollectionExt;

/// Tracks consumption on both sides to verify the membership set is ready before yielding left items.
#[test]
fn keyed_sets_consume_right_first_then_stream_left() {
    let mut left = 1..;
    assert_eq!(left.by_ref().difference_by([1], |x| *x).next(), Some(2));
    assert_eq!(left.by_ref().intersection_by([5], |x| *x).next(), Some(5));
    assert_eq!(left.next(), Some(6));
    assert_eq!((0..0).intersection_by([], |x| *x).next(), None);
    assert_eq!((1..2).difference_by([], |x| *x).next(), Some(1));
}

/// Checks each set operation against a direct scan of small ordered inputs.
#[test]
fn short_sequences_match_ordered_membership_scan() {
    let sequences: Vec<_> = (0..=3)
        .flat_map(|len| {
            (0..3u32.pow(len))
                .map(move |code| (0..len).map(|i| code / 3u32.pow(i) % 3).collect::<Vec<_>>())
        })
        .collect();
    for left in &sequences {
        for right in &sequences {
            let mut union = Vec::new();
            for value in left.iter().chain(right) {
                if !union.contains(value) {
                    union.push(*value);
                }
            }
            let expected = |include: fn(bool, bool) -> bool| {
                union
                    .iter()
                    .copied()
                    .filter(|v| include(left.contains(v), right.contains(v)))
                    .collect::<Vec<_>>()
            };
            let a = left.iter().copied();
            let b = right.iter().copied();
            assert_eq!(
                a.clone().difference(b.clone()).collect::<Vec<_>>(),
                expected(|l, r| l && !r)
            );
            assert_eq!(
                a.clone().intersection(b.clone()).collect::<Vec<_>>(),
                expected(|l, r| l && r)
            );
            assert_eq!(
                a.clone()
                    .symmetric_difference(b.clone())
                    .collect::<Vec<_>>(),
                expected(|l, r| l != r)
            );
            assert_eq!(a.union(b).collect::<Vec<_>>(), union);
        }
    }
}

/// Separates encounter order from hash iteration order for both input sides.
#[test]
fn distinct_results_follow_left_then_right_order() {
    let a = [4, 2, 4, 3, 1];
    let b = [1, 5, 5, 2, 6];
    assert_eq!(a.into_iter().difference(b).collect::<Vec<_>>(), [4, 3]);
    assert_eq!(a.into_iter().intersection(b).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(
        a.into_iter().union(b).collect::<Vec<_>>(),
        [4, 2, 3, 1, 5, 6]
    );
    assert_eq!(
        a.into_iter().symmetric_difference(b).collect::<Vec<_>>(),
        [4, 3, 5, 6]
    );
    assert_eq!(a.iter().intersection([]).count(), 0);
    assert_eq!((0..0).symmetric_difference([1]).next(), Some(1));
}

/// Uses records sharing a key to identify which representative survives.
#[test]
fn computed_keys_preserve_first_left_record() {
    struct Row(u8, u8);
    let rows = || [Row(1, 4), Row(1, 5), Row(2, 7)].into_iter();
    let common = rows().intersection_by([Row(1, 9)], |r| r.0);
    assert_eq!(common.map(|r| r.1).collect::<Vec<_>>(), [4]);
    let extra = rows().difference_by([Row(2, 9)], |r| r.0);
    assert_eq!(extra.map(|r| r.1).collect::<Vec<_>>(), [4]);
}
