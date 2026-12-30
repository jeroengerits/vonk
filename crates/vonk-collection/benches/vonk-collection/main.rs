use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_collection::prelude::*;

#[path = "../../tests/support/sample.rs"]
mod sample;

fn benches(c: &mut Criterion) {
    let items = sample::values();
    let input = || black_box(&items).iter().copied();
    let pair = || (input(), 32..96);
    let keyed_pair = || (input(), sample::keyed_right());
    c.bench_function("CollectionExt/group_by_key", |b| {
        b.iter_batched(
            input,
            |items| items.group_by_key(|n| n % 8),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/group_by_key_ordered", |b| {
        b.iter_batched(
            input,
            |items| items.group_by_key_ordered(|n| n % 8),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/count_by", |b| {
        b.iter_batched(
            input,
            |items| items.count_by(|n| n % 8),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/frequencies", |b| {
        b.iter_batched(input, |items| items.frequencies(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/key_by", |b| {
        b.iter_batched(
            input,
            |items| items.key_by(|n| n % 8),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/try_key_by", |b| {
        b.iter_batched(
            input,
            |items| items.try_key_by(|n| *n),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/unique", |b| {
        b.iter_batched(input, |items| items.unique().count(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/unique_by", |b| {
        b.iter_batched(
            input,
            |items| items.unique_by(|n| n % 8).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/duplicates", |b| {
        b.iter_batched(
            input,
            |items| items.duplicates().count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/duplicates_by", |b| {
        b.iter_batched(
            input,
            |items| items.duplicates_by(|n| n % 8).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/all_unique", |b| {
        b.iter_batched(input, |items| items.all_unique(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/all_unique_by", |b| {
        b.iter_batched(
            input,
            |items| items.all_unique_by(|n| n % 8),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/first_or_error", |b| {
        b.iter_batched(input, |items| items.first_or_error(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/sole", |b| {
        b.iter_batched(input, |items| items.sole(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/sole_where", |b| {
        b.iter_batched(
            input,
            |items| items.sole_where(|n| *n == 3),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/at_least", |b| {
        b.iter_batched(input, |items| items.at_least(128), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/at_most", |b| {
        b.iter_batched(input, |items| items.at_most(128), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/exactly", |b| {
        b.iter_batched(input, |items| items.exactly(256), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/difference", |b| {
        b.iter_batched(
            pair,
            |(items, other)| items.difference(other).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/difference_by", |b| {
        b.iter_batched(
            keyed_pair,
            |(items, other)| items.difference_by(other, |n| n % 48).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/intersection", |b| {
        b.iter_batched(
            pair,
            |(items, other)| items.intersection(other).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/intersection_by", |b| {
        b.iter_batched(
            keyed_pair,
            |(items, other)| items.intersection_by(other, |n| n % 48).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/union", |b| {
        b.iter_batched(
            pair,
            |(items, other)| items.union(other).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/symmetric_difference", |b| {
        b.iter_batched(
            pair,
            |(items, other)| items.symmetric_difference(other).count(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/mode", |b| {
        b.iter_batched(input, |items| items.mode(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/median", |b| {
        b.iter_batched(input, |items| items.median(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/min_max", |b| {
        b.iter_batched(input, |items| items.min_max(), BatchSize::SmallInput)
    });
    c.bench_function("CollectionExt/top_by", |b| {
        b.iter_batched(
            input,
            |items| items.top_by(8, |n| *n),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CollectionExt/bottom_by", |b| {
        b.iter_batched(
            input,
            |items| items.bottom_by(8, |n| *n),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
