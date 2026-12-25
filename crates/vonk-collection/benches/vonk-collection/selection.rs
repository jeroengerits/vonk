use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Measures selection operations with different stopping conditions.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "first_or_error", |it| it.first_or_error());
    measure(c, "sole", |it| it.sole());
    measure(c, "sole_where", |it| it.sole_where(|x| *x == 512));
    measure(c, "at_least", |it| it.at_least(512));
    measure(c, "at_most", |it| it.at_most(512));
    measure(c, "exactly", |it| it.exactly(1024));
}
