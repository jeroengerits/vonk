#![doc = include_str!("../README.md")]

use std::{
    collections::{BTreeMap, btree_map::Entry},
    fmt,
};

/// A caller-assigned identifier unique within a ledger.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AccountId(pub u64);

/// One proposed or recorded change, denominated in integer minor units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transaction {
    /// Create an account with its initial funds.
    Open {
        /// A previously unused identifier.
        account: AccountId,
        /// Initial funds, including zero.
        balance: u64,
    },
    /// Add funds from outside the ledger.
    Income {
        /// Account receiving funds.
        account: AccountId,
        /// Positive credit.
        amount: u64,
    },
    /// Spend funds outside the ledger.
    Expense {
        /// Account paying the expense.
        account: AccountId,
        /// Positive debit.
        amount: u64,
    },
    /// Move funds between two distinct accounts as one journal entry.
    Transfer {
        /// Account paying the transfer.
        from: AccountId,
        /// Account receiving the transfer.
        to: AccountId,
        /// Positive amount debited and credited.
        amount: u64,
    },
}

/// Reason a transaction was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LedgerError {
    /// The opening identifier is already in use.
    DuplicateAccount(AccountId),
    /// The referenced account has never been opened.
    UnknownAccount(AccountId),
    /// A transfer named the same account twice.
    SelfTransfer(AccountId),
    /// A payment or credit specified zero units.
    ZeroAmount,
    /// The debit exceeds the available balance.
    InsufficientFunds(AccountId),
    /// The resulting balance would exceed [`u64::MAX`].
    Overflow(AccountId),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateAccount(id) => write!(f, "account {} already open", id.0),
            Self::UnknownAccount(id) => write!(f, "unknown account {}", id.0),
            Self::SelfTransfer(id) => write!(f, "cannot transfer from account {} to itself", id.0),
            Self::ZeroAmount => f.write_str("amount must be positive"),
            Self::InsufficientFunds(id) => write!(f, "insufficient funds in account {}", id.0),
            Self::Overflow(id) => write!(f, "balance overflow in account {}", id.0),
        }
    }
}

impl std::error::Error for LedgerError {}

/// In-memory balances with an append-only history of accepted transactions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ledger {
    balances: BTreeMap<AccountId, u64>,
    journal: Vec<Transaction>,
}

impl Ledger {
    /// Starts with no accounts or history.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds balances and history by applying entries in slice order.
    ///
    /// # Errors
    ///
    /// Returns the first [`Self::apply`] error and discards the partial ledger.
    pub fn from_journal(entries: &[Transaction]) -> Result<Self, LedgerError> {
        let mut ledger = Self::new();
        ledger.journal.reserve(entries.len());
        for &entry in entries {
            ledger.apply(entry)?;
        }
        Ok(ledger)
    }

    /// Returns available minor units, or `None` for an unopened account.
    #[must_use]
    pub fn balance(&self, account: AccountId) -> Option<u64> {
        self.balances.get(&account).copied()
    }

    /// Borrows all accepted entries, including openings, oldest first.
    #[must_use]
    pub fn journal(&self) -> &[Transaction] {
        &self.journal
    }

    /// Commits one entry after validating every affected balance.
    ///
    /// # Errors
    ///
    /// Returns [`LedgerError`] for duplicate openings, unknown accounts, zero
    /// payment amounts, self-transfers, overdrafts or balance overflow.
    /// Both balances and history remain unchanged on error.
    pub fn apply(&mut self, entry: Transaction) -> Result<(), LedgerError> {
        use LedgerError::*;
        use Transaction::*;
        match entry {
            Open { account, balance } => {
                let Entry::Vacant(slot) = self.balances.entry(account) else {
                    return Err(DuplicateAccount(account));
                };
                slot.insert(balance);
            }
            Income { amount: 0, .. } | Expense { amount: 0, .. } | Transfer { amount: 0, .. } => {
                return Err(ZeroAmount);
            }
            Income { account, amount } => {
                let balance = self
                    .available(account)?
                    .checked_add(amount)
                    .ok_or(Overflow(account))?;
                self.balances.insert(account, balance);
            }
            Expense { account, amount } => {
                let balance = self
                    .available(account)?
                    .checked_sub(amount)
                    .ok_or(InsufficientFunds(account))?;
                self.balances.insert(account, balance);
            }
            Transfer { from, to, amount } => {
                let source = self.available(from)?;
                let destination = self.available(to)?;
                if from == to {
                    return Err(SelfTransfer(from));
                }
                let remaining = source.checked_sub(amount).ok_or(InsufficientFunds(from))?;
                let received = destination.checked_add(amount).ok_or(Overflow(to))?;
                self.balances.insert(from, remaining);
                self.balances.insert(to, received);
            }
        }
        self.journal.push(entry);
        Ok(())
    }

    fn available(&self, account: AccountId) -> Result<u64, LedgerError> {
        self.balance(account)
            .ok_or(LedgerError::UnknownAccount(account))
    }
}
