use vonk_collection::prelude::*;

#[path = "../tests/support/sample.rs"]
mod sample;

#[test]
fn partial_overlap_keeps_the_first_left_payload_for_each_residue() {
    let values = sample::values();
    let left = || values.iter().copied();
    let key = |n: &usize| n % 48;
    let absent = left().difference_by(sample::keyed_right(), key);
    let common = left().intersection_by(sample::keyed_right(), key);
    assert_eq!(
        absent.collect::<Vec<_>>(),
        [
            18, 21, 24, 27, 64, 30, 67, 70, 17, 20, 23, 26, 29, 25, 28, 31
        ]
    );
    assert_eq!(
        common.collect::<Vec<_>>(),
        [
            0, 37, 3, 40, 6, 43, 9, 46, 12, 49, 15, 52, 55, 58, 61, 33, 36, 2, 39, 5, 42, 8, 45,
            11, 14, 32, 35, 38, 41, 44, 47, 34
        ]
    );
}

#[test]
fn repeated_keys_have_distinct_first_and_second_payloads() {
    let values = sample::values();
    let input = || values.iter().copied();
    let key = |n: &usize| n % 8;
    assert_eq!(
        input().unique_by(key).collect::<Vec<_>>(),
        [0, 37, 3, 6, 9, 12, 15, 18]
    );
    assert_eq!(
        input().duplicates_by(key).collect::<Vec<_>>(),
        [40, 43, 46, 49, 52, 55, 21, 58]
    );
    let mut keyed = input();
    assert!(!keyed.by_ref().all_unique_by(key));
    assert_eq!(keyed.len(), 252);
    let mut plain = input();
    assert!(!plain.by_ref().all_unique());
    assert_eq!(plain.len(), 184);
}

#[test]
fn thresholds_and_selection_leave_the_undecided_tail_untouched() {
    use vonk_collection::SelectionError::Multiple;
    let values = sample::values();
    let input = || values.iter().copied();
    let mut iter = input();
    assert_eq!(iter.by_ref().first_or_error(), Ok(0));
    assert_eq!(iter.len(), 255);
    let mut iter = input();
    assert_eq!(iter.by_ref().sole(), Err(Multiple));
    assert_eq!(iter.len(), 254);
    let mut iter = input();
    assert_eq!(iter.by_ref().sole_where(|n| *n == 3), Err(Multiple));
    assert_eq!(iter.len(), 182);
    let mut iter = input();
    assert!(iter.by_ref().at_least(128));
    assert_eq!(iter.len(), 128);
    let mut iter = input();
    assert!(!iter.by_ref().at_most(128));
    assert_eq!(iter.len(), 127);
    let mut iter = input();
    assert!(iter.by_ref().exactly(256));
    assert_eq!(iter.len(), 0);
    assert!(!input().exactly(255));
    assert!(!input().exactly(257));
}

/// Checks that root and prelude imports make the same iterator extensions available.
#[test]
fn prelude_and_root_extend_standard_iterators() {
    let grouped = (0..6).filter(|x| x % 2 == 0).group_by_key(|x| x % 3);
    assert_eq!(grouped[&1], [4]);
    assert_eq!(vonk_collection::CollectionExt::sole(1..2), Ok(1));
}
