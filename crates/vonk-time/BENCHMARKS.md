# vonk-time benchmarks

Compile the Criterion target without measuring it:

```sh
cargo clippy --locked -p vonk-time --all-targets -- -D warnings
```

Cases use `Type/operation` or `Type/operation/case`. Each mutation begins
with a fresh copy prepared outside the timed interval. The result and mutated
value remain observable.

- `Clock`: default, state, restoration, both settings, manual advance and
  sampling. The sampled clock starts at scale 375 with fractional carry.
- `FixedStep`: construction, state, restoration, a single frame and a
  zero-delta drain with 55 ms outstanding and a three-tick budget.
- `Timer`: both constructors, state, restoration, pause, reset and expiration.
  The repeating case crosses two periods during the measured call.

When explicitly asked to measure, save a baseline and repeat the same filter
on the comparison revision with the same machine and toolchain:

```sh
cargo bench --locked -p vonk-time --bench vonk-time -- 'FixedStep/advance' --save-baseline before
cargo bench --locked -p vonk-time --bench vonk-time -- 'FixedStep/advance' --baseline before
```
