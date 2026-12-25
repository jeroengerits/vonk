use crate::{Criterion, measure};
use vonk_collection::CollectionExt;

/// Measures order statistics and bounded ranking on the collection fixture.
pub(super) fn bench(c: &mut Criterion) {
    measure(c, "mode", |it| it.map(|x| x % 32).mode());
    measure(c, "median", |it| it.map(|x| x * 37 % 1024).median());
    measure(c, "min_max", |it| it.min_max());
    measure(c, "top_by", |it| it.top_by(16, |x| x * 37 % 1024));
    measure(c, "bottom_by", |it| it.bottom_by(16, |x| x * 37 % 1024));
}
