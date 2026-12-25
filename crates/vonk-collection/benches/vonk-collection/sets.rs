use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Measures ordered membership operations on overlapping input collections.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "difference", |it| it.difference(512..1536).count());
    measure(c, "difference_by", |it| {
        it.difference_by(512..1536, |x| x / 2).count()
    });
    measure(c, "intersection", |it| it.intersection(512..1536).count());
    measure(c, "intersection_by", |it| {
        it.intersection_by(512..1536, |x| x / 2).count()
    });
    measure(c, "union", |it| it.union(512..1536).count());
    measure(c, "symmetric_difference", |it| {
        it.symmetric_difference(512..1536).count()
    });
}
