use vonk_collection::{
    CollectionExt,
    SelectionError::{Empty, Multiple},
};

/// Checks distinct user-facing descriptions for both selection failures.
#[test]
fn selection_errors_distinguish_missing_and_ambiguous_matches() {
    assert_eq!((0..0).sole(), Err(Empty));
    assert_eq!((0..1).sole(), Ok(0));
    assert_eq!((0..2).sole(), Err(Multiple));
    assert_eq!(Empty.to_string(), "no matching items");
    assert_eq!(Multiple.to_string(), "more than one matching item");
}

/// Exercises selection on borrowed and owned inputs without cloning the selected value.
#[test]
fn selection_preserves_borrows_and_moves_single_values() {
    let value = String::from("item");
    assert_eq!(std::iter::once(&value).sole_where(|_| true), Ok(&value));
    assert_eq!(std::iter::once(&value).first_or_error(), Ok(&value));
    assert_eq!(std::iter::once(value).sole(), Ok(String::from("item")));
}

/// Distinguishes zero matches from multiple matches using the same selection operation.
#[test]
fn distinguishes_absent_and_ambiguous_matches() {
    assert_eq!((0..0).first_or_error(), Err(Empty));
    assert_eq!((0..).first_or_error(), Ok(0));
    assert_eq!((0..0).sole(), Err(Empty));
    assert_eq!((0..).sole(), Err(Multiple));
    assert_eq!((0..5).sole_where(|x| *x == 3), Ok(3));
    assert_eq!((0..5).sole_where(|x| *x > 6), Err(Empty));
    let mut source = 0..;
    assert_eq!(source.by_ref().sole_where(|x| x % 2 == 1), Err(Multiple));
    assert_eq!(source.next(), Some(4));
}

/// Counts consumed items to catch unnecessary traversal after the result is known.
#[test]
fn thresholds_stop_as_soon_as_decided() {
    for n in 0..5 {
        for limit in [0, 1, 2, 3, 4, usize::MAX] {
            assert_eq!((0..n).at_least(limit), n >= limit);
            assert_eq!((0..n).at_most(limit), n <= limit);
            assert_eq!((0..n).exactly(limit), n == limit);
        }
    }
    let mut iter = 0..;
    assert!(iter.by_ref().at_least(0));
    assert!(iter.by_ref().at_least(3));
    assert!(!iter.by_ref().at_most(2));
    assert!(!iter.by_ref().exactly(1));
    assert_eq!(iter.next(), Some(8));
}
