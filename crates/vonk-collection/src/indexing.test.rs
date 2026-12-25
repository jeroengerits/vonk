use vonk_collection::CollectionExt;

/// Contrasts last-value-wins indexing with reporting the first duplicate key.
#[test]
fn replacement_and_rejection_are_explicit() {
    let rows = [(1, "a"), (1, "b"), (2, "c")];
    assert_eq!(rows.iter().key_by(|r| r.0)[&1], &rows[1]);
    let mut iter = rows.into_iter();
    assert_eq!(iter.by_ref().try_key_by(|r| r.0), Err(1));
    assert_eq!(iter.next(), Some((2, "c")));
}

/// Uses owned values to ensure indexing does not require cloning the input.
#[test]
fn indexing_moves_items() {
    let index = |items: &[i32]| items.iter().copied().try_key_by(|x| x.abs());
    assert_eq!(index(&[-1, 1]), Err(1));
    assert_eq!(index(&[-1, 2]).unwrap()[&1], -1);
    struct Row(u8);
    let index = [Row(1)].into_iter().try_key_by(|r| r.0).unwrap();
    assert_eq!(index[&1].0, 1);
    assert!((0..0).key_by(|x| *x).is_empty());
    assert!((0..0).try_key_by(|x| *x).unwrap().is_empty());
}
