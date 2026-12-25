# vonk-id benchmarks

Compile the Criterion suite with `cargo check --locked -p vonk-id --benches`.
Names follow `Type/operation` or `Type/operation/case`.

- `Id` and `Handle` measure raw conversions, comparisons and hashing with a
  fresh `DefaultHasher`. `IdGenerator/issue` separates ordinary, last and
  exhausted cursors.
- `HandlePool/allocate` measures the first allocation and reuse of a released
  slot. Membership and release compare a matching occupant with a mismatched
  generation. Each mutating case starts from fresh state outside the timer.
- Pool snapshots have 256 slots, every second slot free. Restore includes
  validation and replacement of a one-slot pool. Input cloning is untimed.

When a run is explicitly requested, save and compare a filtered baseline:

```sh
cargo bench --locked -p vonk-id --bench vonk-id -- 'HandlePool/allocate' --save-baseline before
cargo bench --locked -p vonk-id --bench vonk-id -- 'HandlePool/allocate' --baseline before
```
