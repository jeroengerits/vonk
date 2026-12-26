use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_ledger::{AccountId, Ledger, Transaction::*};

fn ledger_benches(c: &mut Criterion) {
    let cash = AccountId(1);
    let reserve = AccountId(2);
    let ledger = Ledger::from_journal(&[
        Open {
            account: cash,
            balance: 500,
        },
        Open {
            account: reserve,
            balance: 0,
        },
    ])
    .unwrap();
    c.bench_function("Ledger/new", |b| b.iter(Ledger::new));
    c.bench_function("Ledger/default", |b| b.iter(Ledger::default));
    c.bench_function("Ledger/balance", |b| {
        b.iter(|| black_box(&ledger).balance(black_box(cash)))
    });
    c.bench_function("Ledger/journal", |b| {
        b.iter(|| black_box(&ledger).journal())
    });

    let mut history = ledger.clone();
    for (name, entry) in [
        (
            "open",
            Open {
                account: AccountId(3),
                balance: 10,
            },
        ),
        (
            "income",
            Income {
                account: cash,
                amount: 50,
            },
        ),
        (
            "expense",
            Expense {
                account: cash,
                amount: 15,
            },
        ),
        (
            "transfer",
            Transfer {
                from: cash,
                to: reserve,
                amount: 25,
            },
        ),
    ] {
        history.apply(entry).unwrap();
        c.bench_function(&format!("Ledger/apply/{name}"), |b| {
            b.iter_batched_ref(
                || ledger.clone(),
                |state| state.apply(black_box(entry)).unwrap(),
                BatchSize::SmallInput,
            );
        });
    }
    c.bench_function("Ledger/from_journal", |b| {
        let entries = history.journal();
        b.iter(|| Ledger::from_journal(black_box(entries)).unwrap());
    });
}

criterion_group!(benches, ledger_benches);
criterion_main!(benches);
