# vonk-ledger

Track accounts in memory and reconstruct balances from an ordered journal.
Choose one minor unit per ledger, such as cents. Balances and amounts use `u64`.
Assign each account a unique `AccountId` and open it once with any balance,
including zero. Income, expenses and transfers require positive amounts.

```rust
use vonk_ledger::{AccountId, Ledger, LedgerError, Transaction::*};

fn main() -> Result<(), LedgerError> {
    let cash = AccountId(1);
    let reserve = AccountId(2);
    let mut ledger = Ledger::new();
    ledger.apply(Open { account: cash, balance: 500 })?;
    ledger.apply(Open { account: reserve, balance: 0 })?;
    ledger.apply(Income { account: cash, amount: 100 })?;
    ledger.apply(Transfer { from: cash, to: reserve, amount: 250 })?;
    ledger.apply(Expense { account: cash, amount: 50 })?;
    assert_eq!(ledger.balance(cash), Some(300));
    assert_eq!(ledger.balance(reserve), Some(250));
    assert_eq!(Ledger::from_journal(ledger.journal())?, ledger);
    Ok(())
}
```

Each successful `apply` appends one entry, including for a transfer. Both
accounts must exist and be distinct. The ledger rejects overdrafts and credits
above `u64::MAX`. Any error leaves balances and history unchanged.
`from_journal` starts empty, follows the supplied order and returns the first
error if replay fails. The caller handles storage.

To check a saved journal, rebuild a separate ledger with
`Ledger::from_journal`. Replace the live ledger only after the entire sequence
succeeds.

## Integration and checks

For `vonk_core::ledger`, enable `ledger` on `vonk-core`.

```sh
cargo test --locked -p vonk-ledger
```
