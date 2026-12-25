use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Compares the costs of partitioning values into key groups and counting occurrences.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "group_by_key", |it| it.group_by_key(|x| x % 32));
    measure(c, "group_by_key_ordered", |it| {
        it.group_by_key_ordered(|x| x % 32)
    });
    measure(c, "count_by", |it| it.count_by(|x| x % 32));
    measure(c, "frequencies", |it| it.map(|x| x % 32).frequencies());
}
