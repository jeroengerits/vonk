use vonk_ledger::{AccountId, Transaction, Transaction::*};

pub const CASH: AccountId = AccountId(17);
pub const RESERVE: AccountId = AccountId(3);
pub const FEES: AccountId = AccountId(9);

pub const ENTRIES: [Transaction; 6] = [
    Open {
        account: CASH,
        balance: 500,
    },
    Open {
        account: RESERVE,
        balance: 0,
    },
    Open {
        account: FEES,
        balance: 10,
    },
    Income {
        account: CASH,
        amount: 50,
    },
    Expense {
        account: CASH,
        amount: 15,
    },
    Transfer {
        from: CASH,
        to: RESERVE,
        amount: 535,
    },
];
