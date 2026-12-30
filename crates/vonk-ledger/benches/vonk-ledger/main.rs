use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use postings::{ENTRIES, RESERVE};
use vonk_ledger::Ledger;

#[path = "../../tests/support/postings.rs"]
mod postings;

fn ledger_benches(c: &mut Criterion) {
    let ledger = Ledger::from_journal(&ENTRIES).unwrap();
    c.bench_function("Ledger/new", |b| b.iter(Ledger::new));
    c.bench_function("Ledger/default", |b| b.iter(Ledger::default));
    c.bench_function("Ledger/balance", |b| {
        b.iter(|| black_box(&ledger).balance(black_box(RESERVE)))
    });
    c.bench_function("Ledger/journal", |b| {
        b.iter(|| black_box(&ledger).journal())
    });

    for (index, name) in [(2, "open"), (3, "income"), (4, "expense"), (5, "transfer")] {
        let before = Ledger::from_journal(&ENTRIES[..index]).unwrap();
        let entry = ENTRIES[index];
        c.bench_function(&format!("Ledger/apply/{name}"), |b| {
            b.iter_batched_ref(
                || before.clone(),
                |state| state.apply(black_box(entry)).unwrap(),
                BatchSize::SmallInput,
            );
        });
    }
    c.bench_function("Ledger/from_journal", |b| {
        b.iter(|| Ledger::from_journal(black_box(&ENTRIES)).unwrap());
    });
}

criterion_group!(benches, ledger_benches);
criterion_main!(benches);
