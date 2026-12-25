use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Measures first-occurrence and duplicate filtering on the input stream.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "unique", |it| it.map(|x| x % 32).unique().count());
    measure(c, "unique_by", |it| it.unique_by(|x| x % 32).count());
    measure(c, "duplicates", |it| {
        it.map(|x| x % 32).duplicates().count()
    });
    measure(c, "duplicates_by", |it| {
        it.duplicates_by(|x| x % 32).count()
    });
    measure(c, "all_unique", |it| it.all_unique());
    measure(c, "all_unique_by", |it| it.all_unique_by(|x| x % 512));
}
