use vonk_collection::CollectionExt;

/// Returns duplicate representatives even when the item cannot be cloned.
#[test]
fn duplicates_accepts_owned_items_without_clone() {
    #[derive(Debug, Eq, Hash, PartialEq)]
    struct Id(u64);

    let items = [Id(1), Id(2), Id(2), Id(2), Id(1)];
    assert_eq!(
        items.into_iter().duplicates().collect::<Vec<_>>(),
        [Id(2), Id(1)]
    );
}

/// Checks both input lengths below the minimum needed for repetition.
#[test]
fn empty_and_singleton_inputs_never_have_duplicates() {
    let name = String::from("atlas");
    for data in [&[][..], std::slice::from_ref(&name)] {
        assert_eq!(data.iter().unique().count(), data.len());
        assert_eq!(data.iter().unique_by(|s| s.len()).count(), data.len());
        assert_eq!(data.iter().duplicates().next(), None);
        assert_eq!(data.iter().duplicates_by(|s| s.len()).next(), None);
        assert!(data.iter().all_unique());
        assert!(data.iter().all_unique_by(|s| s.len()));
    }
}

/// Distinguishes the order keys first appear from the order their second occurrences arrive.
#[test]
fn first_and_second_occurrences_have_independent_orders() {
    let values = [3, 1, 1, 1, 3, 2];
    assert_eq!(values.into_iter().unique().collect::<Vec<_>>(), [3, 1, 2]);
    assert_eq!(values.iter().duplicates().collect::<Vec<_>>(), [&1, &3]);
    assert!(!values.into_iter().all_unique());
    assert!((0..0).all_unique());
    assert_eq!((0..1).duplicates().next(), None);
}

/// Checks partial consumption with values that can only be moved.
#[test]
fn adapters_stop_on_demand_and_accept_move_only_items() {
    struct Item(i32);
    let mut source = (0..).map(Item);
    assert_eq!(
        source.by_ref().duplicates_by(|v| v.0 % 3).next().unwrap().0,
        3
    );
    assert_eq!(source.by_ref().unique_by(|v| v.0).next().unwrap().0, 4);
    assert!(!source.by_ref().all_unique_by(|v| v.0 % 2));
    assert_eq!(source.next().unwrap().0, 8);
}
