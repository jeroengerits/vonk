use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_random::{Random, ShuffleBag};

#[path = "../../tests/support/deck.rs"]
mod deck;
use deck::SEED;

fn benches(c: &mut Criterion) {
    let cards = deck::cards();
    let bag = ShuffleBag::new(SEED, cards);
    let last = deck::last_card();
    let random = Random::new(SEED);
    c.bench_function("Random/new", |b| b.iter(|| Random::new(black_box(SEED))));
    c.bench_function("Random/state", |b| b.iter(|| black_box(&random).state()));
    c.bench_function("Random/next_u64", |b| {
        b.iter_batched_ref(
            || Random::new(SEED),
            |rng| rng.next_u64(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Random/below", |b| {
        b.iter_batched_ref(
            || Random::new(SEED),
            |rng| rng.below(52),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Random/shuffle", |b| {
        b.iter_batched_ref(
            || (Random::new(SEED), cards),
            |(rng, cards)| rng.shuffle(black_box(cards)),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ShuffleBag/new", |b| {
        b.iter(|| ShuffleBag::new(black_box(SEED), cards))
    });
    c.bench_function("ShuffleBag/peek", |b| b.iter(|| black_box(&bag).peek()));
    c.bench_function("ShuffleBag/draw", |b| {
        b.iter_batched_ref(
            || bag.clone(),
            |bag| {
                let card = bag.draw();
                black_box(&*bag);
                card
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ShuffleBag/draw/refill", |b| {
        b.iter_batched_ref(
            || last.clone(),
            |bag| {
                let card = bag.draw();
                black_box(&*bag);
                card
            },
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
