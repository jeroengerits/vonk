use vonk_ledger::{AccountId, Ledger, LedgerError, Transaction::*};

#[test]
fn posting_diagnostics_preserve_the_account() {
    let id = AccountId(42);
    for (error, reason) in [
        (LedgerError::DuplicateAccount(id), "already open"),
        (LedgerError::UnknownAccount(id), "unknown"),
        (LedgerError::SelfTransfer(id), "itself"),
        (LedgerError::InsufficientFunds(id), "insufficient"),
        (LedgerError::Overflow(id), "overflow"),
    ] {
        let text = error.to_string();
        assert!(text.contains("42") && text.contains(reason));
    }
    assert_eq!(
        LedgerError::ZeroAmount.to_string(),
        "amount must be positive"
    );
}

#[path = "../tests/support/postings.rs"]
mod postings;

#[test]
fn each_posting_updates_only_its_accounts_and_appends_one_entry() {
    use postings::{CASH, ENTRIES, FEES, RESERVE};

    let mut ledger = Ledger::new();
    assert!(ledger.journal().is_empty());
    for account in [CASH, RESERVE, FEES] {
        assert_eq!(ledger.balance(account), None);
    }
    let balances = [
        [Some(500), None, None],
        [Some(500), Some(0), None],
        [Some(500), Some(0), Some(10)],
        [Some(550), Some(0), Some(10)],
        [Some(535), Some(0), Some(10)],
        [Some(0), Some(535), Some(10)],
    ];
    for (index, entry) in ENTRIES.into_iter().enumerate() {
        ledger.apply(entry).unwrap();
        assert_eq!(
            [
                ledger.balance(CASH),
                ledger.balance(RESERVE),
                ledger.balance(FEES)
            ],
            balances[index]
        );
        assert_eq!(ledger.journal(), &ENTRIES[..=index]);
    }
}

#[test]
fn replay_requires_income_before_the_full_balance_transfer() {
    use postings::{CASH, ENTRIES, FEES, RESERVE};

    let ledger = Ledger::from_journal(&ENTRIES).unwrap();
    assert_eq!(ledger.balance(CASH), Some(0));
    assert_eq!(ledger.balance(RESERVE), Some(535));
    assert_eq!(ledger.balance(FEES), Some(10));
    assert_eq!(ledger.balance(UNKNOWN), None);
    assert_eq!(ledger.journal(), ENTRIES);

    let mut reordered = ENTRIES;
    reordered.swap(3, 5);
    assert_eq!(
        Ledger::from_journal(&reordered),
        Err(LedgerError::InsufficientFunds(CASH))
    );
    let mut before = Ledger::from_journal(&ENTRIES[..5]).unwrap();
    let original = before.clone();
    assert_eq!(
        before.apply(Transfer {
            from: CASH,
            to: RESERVE,
            amount: 536
        }),
        Err(LedgerError::InsufficientFunds(CASH))
    );
    assert_eq!(before, original);
    before.apply(ENTRIES[5]).unwrap();
    assert_eq!(before, ledger);
}

const A: AccountId = AccountId(17);
const B: AccountId = AccountId(3);
const UNKNOWN: AccountId = AccountId(0);

#[test]
fn opening_distinguishes_zero_from_unknown() {
    let mut ledger = Ledger::new();
    assert_eq!(ledger.balance(A), None);
    assert!(ledger.journal().is_empty());
    ledger
        .apply(Open {
            account: A,
            balance: 0,
        })
        .unwrap();
    assert_eq!(ledger.balance(A), Some(0));
}

#[test]
fn transfers_conserve_funds_in_both_directions() {
    let mut ledger = Ledger::from_journal(&[
        Open {
            account: A,
            balance: u64::MAX,
        },
        Open {
            account: B,
            balance: 0,
        },
    ])
    .unwrap();
    for (from, to, amount) in [(A, B, u64::MAX), (B, A, 19), (A, B, 7)] {
        ledger.apply(Transfer { from, to, amount }).unwrap();
        assert_eq!(
            ledger
                .balance(A)
                .unwrap()
                .checked_add(ledger.balance(B).unwrap()),
            Some(u64::MAX)
        );
    }
    assert_eq!(ledger.balance(A), Some(12));
}

#[test]
fn journal_reconstructs_interleaved_openings_and_payments() {
    let entries = [
        Open {
            account: A,
            balance: 12,
        },
        Income {
            account: A,
            amount: 5,
        },
        Open {
            account: B,
            balance: 3,
        },
        Transfer {
            from: A,
            to: B,
            amount: 17,
        },
        Expense {
            account: B,
            amount: 20,
        },
    ];
    let mut ledger = Ledger::default();
    for entry in entries {
        ledger.apply(entry).unwrap();
    }
    assert_eq!(ledger.balance(A), Some(0));
    assert_eq!(ledger.balance(B), Some(0));
    assert_eq!(ledger.journal(), entries);
    assert_eq!(Ledger::from_journal(ledger.journal()), Ok(ledger));
}

#[test]
fn replay_stops_at_the_first_invalid_entry() {
    assert_eq!(
        Ledger::from_journal(&[
            Expense {
                account: A,
                amount: 1
            },
            Open {
                account: A,
                balance: 10
            },
            Income {
                account: A,
                amount: 0
            },
        ]),
        Err(LedgerError::UnknownAccount(A))
    );
}

#[test]
fn rejected_entries_preserve_all_balances_and_history() {
    use LedgerError::*;
    let mut ledger = Ledger::from_journal(&[
        Open {
            account: A,
            balance: 4,
        },
        Open {
            account: B,
            balance: u64::MAX,
        },
    ])
    .unwrap();
    let before = ledger.clone();
    for (entry, error) in [
        (
            Open {
                account: A,
                balance: 1,
            },
            DuplicateAccount(A),
        ),
        (
            Income {
                account: UNKNOWN,
                amount: 1,
            },
            UnknownAccount(UNKNOWN),
        ),
        (
            Expense {
                account: UNKNOWN,
                amount: 1,
            },
            UnknownAccount(UNKNOWN),
        ),
        (
            Transfer {
                from: UNKNOWN,
                to: A,
                amount: 1,
            },
            UnknownAccount(UNKNOWN),
        ),
        (
            Transfer {
                from: A,
                to: UNKNOWN,
                amount: 5,
            },
            UnknownAccount(UNKNOWN),
        ),
        (
            Transfer {
                from: A,
                to: A,
                amount: 1,
            },
            SelfTransfer(A),
        ),
        (
            Income {
                account: A,
                amount: 0,
            },
            ZeroAmount,
        ),
        (
            Expense {
                account: A,
                amount: 0,
            },
            ZeroAmount,
        ),
        (
            Transfer {
                from: A,
                to: B,
                amount: 0,
            },
            ZeroAmount,
        ),
        (
            Expense {
                account: A,
                amount: 5,
            },
            InsufficientFunds(A),
        ),
        (
            Transfer {
                from: A,
                to: B,
                amount: 5,
            },
            InsufficientFunds(A),
        ),
        (
            Income {
                account: B,
                amount: 1,
            },
            Overflow(B),
        ),
        (
            Transfer {
                from: A,
                to: B,
                amount: 1,
            },
            Overflow(B),
        ),
    ] {
        assert_eq!(ledger.apply(entry), Err(error), "{entry:?}");
        assert_eq!(ledger, before, "{entry:?}");
    }
}
