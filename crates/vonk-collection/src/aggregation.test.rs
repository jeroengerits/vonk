use vonk_collection::CollectionExt;

#[test]
fn borrowed_rankings_match_stable_sort_at_every_cutoff() {
    for mut pattern in 0..3_usize.pow(5) {
        let items = [0, 1, 2, 3, 4].map(|id| {
            let key = pattern % 3;
            pattern /= 3;
            (id, key)
        });
        for n in 0..=items.len() {
            let input = &items[..n];
            let mut ascending: Vec<_> = input.iter().collect();
            let mut descending = ascending.clone();
            ascending.sort_by_key(|item| item.1);
            descending.sort_by_key(|item| std::cmp::Reverse(item.1));
            for k in 0..=n + 1 {
                assert_eq!(input.iter().bottom_by(k, |x| x.1), ascending[..k.min(n)]);
                assert_eq!(input.iter().top_by(k, |x| x.1), descending[..k.min(n)]);
            }
        }
    }
}

/// Tracks extrema and frequency ties as samples move above and below the initial value.
#[test]
fn extrema_and_modes_follow_changes_in_both_directions() {
    for (items, extrema, modes) in [
        (vec![], None, vec![]),
        (vec![2], Some((2, 2)), vec![2]),
        (vec![4, 2, 1, 6, 2, 4], Some((1, 6)), vec![4, 2]),
        (vec![1, 2, 2], Some((1, 2)), vec![2]),
    ] {
        assert_eq!(items.iter().copied().min_max(), extrema);
        assert_eq!(items.into_iter().mode(), modes);
    }
}

/// Checks that ordering tied modes does not require copying the keys.
#[test]
fn modes_move_non_clone_keys_in_first_seen_order() {
    #[derive(Debug, PartialEq, Eq, Hash)]
    struct Key(u32);
    let keys = [7, 1, 5, 5, 3, 7].map(Key);
    assert_eq!(keys.into_iter().mode(), [Key(7), Key(5)]);
    assert_eq!([2, 4, 8, 4, 1].map(Key).into_iter().mode(), [Key(4)]);
}

/// Counts key evaluations separately from comparisons so ranking cannot recompute an expensive key.
#[test]
fn ranking_moves_non_ordered_records_and_evaluates_each_key_once() {
    struct Asset(String);
    let mut calls = 0;
    let ranked = ["abc", "x", "y"]
        .map(|s| Asset(s.into()))
        .into_iter()
        .bottom_by(1, |a| {
            calls += 1;
            a.0.len()
        });
    assert_eq!(calls, 3);
    assert_eq!(ranked[0].0, "x");
    assert_eq!(
        [Asset("z".into())].into_iter().top_by(2, |a| a.0.len())[0].0,
        "z"
    );
}

/// Covers the boundary between no statistic and a statistic defined by one observation.
#[test]
fn empty_and_singleton_statistics() {
    assert_eq!((0..0).median(), None);
    assert_eq!((0..0).min_max(), None);
    assert_eq!([1, 2, 4, 3].into_iter().min_max(), Some((1, 4)));
    assert!((0..0).mode().is_empty());
    assert_eq!((4..5).min_max(), Some((4, 4)));
    assert_eq!((4..5).median(), Some(4));
    assert_eq!((4..5).mode(), [4]);
}

/// Distinguishes median selection from averaging and frequency ties from key ordering.
#[test]
fn ties_use_first_appearance_and_lower_middle() {
    let data = [8, 2, 3, 2, 8, 1];
    assert_eq!(data.into_iter().mode(), [8, 2]);
    assert_eq!(data.into_iter().median(), Some(2));
    assert_eq!(data.iter().min_max(), Some((&1, &8)));
    assert_eq!([3, 5, 1].into_iter().median(), Some(3));
}

/// Uses stable sorting followed by truncation as an independent ranking oracle.
#[test]
fn ranking_matches_stable_sort_for_every_cutoff() {
    let rows = [(3, 'a'), (1, 'b'), (3, 'c'), (2, 'd'), (1, 'e')];
    for k in [0, 1, 2, 3, 4, 5, 6, usize::MAX] {
        let mut sorted = rows;
        sorted.sort_by_key(|r| r.0);
        assert_eq!(
            rows.into_iter().bottom_by(k, |r| r.0),
            sorted[..k.min(rows.len())]
        );
        sorted.sort_by_key(|r| -r.0);
        assert_eq!(
            rows.into_iter().top_by(k, |r| r.0),
            sorted[..k.min(rows.len())]
        );
    }
    assert!((0..).top_by(0, |x| *x).is_empty());
    assert!((0..0).bottom_by(1, |x| *x).is_empty());
}
