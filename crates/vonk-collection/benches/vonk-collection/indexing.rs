use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Measures replacing and duplicate-checking key indexes on iterator input.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "key_by", |it| it.key_by(|x| *x));
    measure(c, "try_key_by", |it| it.try_key_by(|x| *x));
}
