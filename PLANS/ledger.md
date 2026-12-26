# Ledger: auditable transactions

Follow the [parallel contract](README.md) in `crates/vonk-ledger`.

1. Model accounts with balances in integer minor units and an ordered journal. Define opening balances and overdraft rules.
2. Apply income, expenses and transfers with checked arithmetic. Validate both accounts before changing either balance or appending history.
3. Test conservation across transfers, unknown accounts, self-transfer, insufficient funds, overflow and reconstruction from the journal.
