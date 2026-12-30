---
name: vonk-economy
description: Review Vonk resource conversion, bounded stock, ledger postings and integer transfers.
---
Read the relevant `vonk-resource` or `vonk-ledger` README and registered test. Record units, balances and limits before the operation. For conversion, make input sufficient but output storage full; compare all stock after rejection. Repeat at exact capacity. For a transfer, reconcile both accounts and posting history, then probe insufficient funds and arithmetic boundaries using documented errors. Check whether a repeated account or stock identifier is legal before asserting behavior.

Test each owner in isolation. Keep prices and exchange policy in the game. If persistence is involved, verify the round trip with vonk-data; for divergent replay use vonk-simulation.
