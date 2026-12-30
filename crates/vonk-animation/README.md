# vonk-animation

Select frames and interpolate scalar values from elapsed simulation time.
Keep the animation's start tick with the game state so replay can sample the
same pose directly.

## Loop a four-frame walk cycle

```rust
use vonk_animation::{Mode, frame};

assert_eq!(frame(11, 3, 4, Mode::Repeat), 3);
assert_eq!(frame(12, 3, 4, Mode::Repeat), 0);
assert_eq!(frame(12, 3, 4, Mode::Once), 3);
```

Each frame lasts three ticks here. `Mode::Once` holds the last frame.
Zero frames or a zero period returns index zero, so check an empty atlas
before indexing it.

Use [`tween`](src/lib.rs) for values such as panel position. Progress is
clamped to `0..=1`; choose linear motion for constant speed or smoothstep
to start and finish at rest.

## Integration and checks

For `vonk_core::animation`, enable `presentation` on `vonk-core`.

```sh
cargo test --locked -p vonk-animation
```
