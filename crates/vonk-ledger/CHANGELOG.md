# vonk-ledger changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check account identifiers and reasons in rejected postings.

- Tests and benchmarks share a six-entry journal. Each posting starts
  from the preceding balances, and tests distinguish an exact transfer
  from an overdraft of one minor unit.

- Guidance on validating a journal before replacing live balances.

- Open accounts, record income and expenses, transfer funds atomically and rebuild balances from the ordered journal.
