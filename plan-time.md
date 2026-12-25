# vonk-time implementation plan

Target `crates/vonk-time`, `vonk_time`. A game supplies elapsed nanoseconds or
successive monotonic samples. Recording those inputs must reproduce all logical
ticks without reading a system clock. No scheduling, persistence or global time.

## Contracts and acceptance

| ID | Depends on | Private module and failing behavior to drive first |
|---|---|---|
| T01 | baseline | `clock`: accept zero, reject backward samples and overflow atomically; preserve sub-nanosecond carry at thousandths scale, including scale changes. Paused samples consume real time only. |
| T02 | baseline | `timer`: reject zero periods, count repeated completions and retain overshoot, fire once until reset, respect pause. |
| T03 | baseline | `fixed`: require positive step and budget, drain a bounded number of whole steps in tick order, retain debt, reject overflow without losing a tick. |
| T04 | T01–03 | Validate complete logical state on restore. Compare partitioned and whole advances, pause/resume, backlog drain, and snapshot continuation. |
| T05 | T04 | Root exports, runnable example and per-operation measurements; drive event steps including the empty tick in the [shared gate](docs/foundations.md). |

Use integer arithmetic and widened intermediates. Keep external sampling anchors
out of portable state. A restored session rebases at its first new sample.
Test sibling targets with `cargo test --locked -p vonk-time`. Follow the
[event execution contract](plan-event.md#1-opencode-execution-contract) and shared checkpoints.

## Implementation evidence

Baseline `005aee2`, newly registered crate: `cargo test --locked -p vonk-time`
ran zero tests. Each row uses that command with `--test <target>` during TDD.

| IDs | Targets | Red → green |
|---|---|---|
| T01 | `clock` | 8 failed against no-op updates, including lost carry and accepted backward samples → 8 passed. |
| T02 | `timer` | 5 failed, including zero periods and missed expirations → 5 passed. |
| T03 | `fixed` | 5 failed, including missing batches and accepted zero budget → 5 passed. |
| T04 | `clock`, `timer`, `fixed` | 9 new tests failed when restoring only initial settings → all 27 passed with validated restoration. |
| T05 | `lib` | The restored suffix issued zero ticks at 121 → both root tests passed, including expiration on empty tick 123. |

Final package check: 29 sibling tests and 2 README doctests passed. The same
`cargo test --locked -p vonk-time` run executed the example (now `examples/deadline.rs`) and printed
0, 0, 1 expirations for ticks 121–123. `cargo fmt -p vonk-time --check` and
`cargo clippy --locked -p vonk-time --all-targets -- -D warnings` passed.
Criterion covers 18 operations in 20 cases, measured in the [workspace run](docs/foundations.md#measurements).
Tested crate fingerprint: `528209a26d9e` (SHA-256 prefix of file contents
concatenated in sorted path order). The shared gate tracks core integration.

## Public contracts

Each root type is `Copy`. `state()` returns the corresponding public
`ClockState`, `TimerState` or `FixedStepState`; `from_state(state)` validates it
before returning a new value. The matching `ClockError`, `TimerError` and
`FixedStepError` implement `std::error::Error`.

- `Clock::default()` starts at scale 1,000. `advance(u64)` and `sample(u64)`
  return `Result<u64, ClockError>` in simulation nanoseconds. `set_scale(u32)`
  and `set_paused(bool)` preserve carry. A positive manual delta or restore
  rebases the next sample. A zero delta preserves the anchor.
- `Timer::once(u64)` and `Timer::repeating(u64)` require a positive period.
  `advance(u64)` counts expirations as `u64`. `reset()` retains the pause
  setting. One-shots finish at the period; repeating progress stays below it.
- `FixedStep::new(u64, u32)` takes a step duration and per-call tick budget.
  `advance(u64)` returns `Result<u32, FixedStepError>` and reserves enough tick
  numbers to drain all outstanding whole steps. Zero drains backlog; skip the
  call to freeze it. Stage a copy with the world when processing can fail.
  The core driver owns event delivery and checkpoint publication.
