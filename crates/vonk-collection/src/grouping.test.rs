use vonk_collection::CollectionExt;

/// Checks selector invocation at the empty-input boundary.
#[test]
fn empty_inputs_skip_selectors_and_singletons_have_one_group() {
    assert!(
        (0..0)
            .group_by_key_ordered(|_| -> u8 { panic!() })
            .is_empty()
    );
    assert!((0..0).count_by(|_| -> u8 { panic!() }).is_empty());
    let rows = [String::from("bow")];
    assert_eq!(rows.iter().group_by_key(|s| s.len())[&3], [&rows[0]]);
    assert_eq!(rows.iter().count_by(|s| s.len())[&3], 1);
    assert_eq!(rows.into_iter().frequencies()["bow"], 1);
}

/// Uses borrowed keys to check ownership independently of group order.
#[test]
fn groups_keep_input_order_and_borrowed_keys() {
    let rows = [(String::from("b"), 3), ("a".into(), 1), ("b".into(), 2)];
    let groups = rows.iter().group_by_key(|r| r.0.as_str());
    assert_eq!(groups["b"], [&rows[0], &rows[2]]);
    let sorted = rows.into_iter().group_by_key_ordered(|r| r.1 % 2);
    assert_eq!(sorted.keys().copied().collect::<Vec<_>>(), [0, 1]);
    assert_eq!(sorted[&1][1].1, 1);
}

/// Exercises counting when the map must take ownership of the key.
#[test]
fn counts_include_repeated_non_clone_values() {
    #[derive(Hash, Eq, PartialEq)]
    struct Id(u8);
    assert_eq!([Id(3), Id(3)].into_iter().frequencies()[&Id(3)], 2);
    assert_eq!((0..7).count_by(|x| x % 2)[&0], 4);
    assert!((0..0).frequencies().is_empty());
    assert!((0..0).group_by_key(|x| *x).is_empty());
    assert_eq!((0..1).group_by_key_ordered(|_| 0)[&0], [0]);
}
