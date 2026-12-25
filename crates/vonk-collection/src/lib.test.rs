use vonk_collection::prelude::*;

/// Checks that root and prelude imports make the same iterator extensions available.
#[test]
fn prelude_and_root_extend_standard_iterators() {
    let grouped = (0..6).filter(|x| x % 2 == 0).group_by_key(|x| x % 3);
    assert_eq!(grouped[&1], [4]);
    assert_eq!(vonk_collection::CollectionExt::sole(1..2), Ok(1));
}
