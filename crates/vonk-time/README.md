# vonk-time

Drive simulation time from recorded nanosecond deltas or monotonic samples.
The crate reads no system clock and has no runtime dependencies.

## Run a fixed simulation

`Clock` scales real time in thousandths. `FixedStep` limits the number of ticks
issued per call. Advance simulation timers once per tick, including ticks with
no input. In this example a 100 ms frame at half speed produces five 10 ms
ticks. The first call issues three and the second drains the remaining two.

```rust
use vonk_time::{Clock, FixedStep, Timer};

let mut clock = Clock::default();
clock.set_scale(500);
let step_ns = 10_000_000;
let mut fixed = FixedStep::new(step_ns, 3)?;
let mut timer = Timer::repeating(20_000_000)?;
let mut expirations = 0;
for delta in [100_000_000, 0] {
    let count = fixed.advance(clock.advance(delta)?)?;
    for _ in 0..count {
        expirations += timer.advance(step_ns);
    }
}
assert_eq!(fixed.state().tick, 5);
assert_eq!(expirations, 2);
assert_eq!(timer.state().elapsed_ns, step_ns);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`clock.set_paused(true)` still consumes real time. To freeze outstanding ticks
too, skip the fixed-step call while paused. `timer.set_paused(true)` freezes an
individual timer. `timer.reset()` clears progress and preserves its pause state.

Use `Clock` to scale elapsed time, `FixedStep` to budget updates and `Timer`
for deadlines. Apply the scale once before passing elapsed time to the other
two.

## Checkpoint and resume

Save each `state()` with the simulation and restore it with `from_state`.
Checkpoints include fractional time, pause settings, tick debt and timer
progress. When a batch can fail, advance copies of the time values and publish
them with the successfully processed world.

The first `sample` after creation, restoration or a positive manual `advance`
sets a fresh anchor. Sample just before a pause or rate change so the previous
interval uses the old setting. Sample again before resuming.

```rust
use vonk_time::Clock;

let mut clock = Clock::default();
clock.set_scale(500);
assert_eq!(clock.sample(100)?, 0);
assert_eq!(clock.sample(101)?, 0);
let mut resumed = Clock::from_state(clock.state())?;
assert_eq!(resumed.sample(7)?, 0);
assert_eq!(resumed.sample(8)?, 1);
# Ok::<(), vonk_time::ClockError>(())
```

Run `cargo run --locked -p vonk-time --example deadline` to follow a deadline
through ticks 120–123 and compare it with a restored run.

## Integration and checks

For `vonk_core::time`, enable `simulation` or `foundation` on `vonk-core`.

```sh
cargo test --locked -p vonk-time
```
