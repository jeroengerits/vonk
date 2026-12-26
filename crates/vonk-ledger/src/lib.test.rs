use vonk_ledger::{AccountId, Ledger, LedgerError, Transaction::*};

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
