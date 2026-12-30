# vonk-random

Use a seeded `Random` stream for reproducible simulation draws. Keep visual
effects on a separate stream so changing a particle count leaves gameplay intact.

## Resume a shuffled deck

```rust
use vonk_random::Random;

let mut rng = Random::new(42);
let mut deck = ["key", "torch", "coin"];
rng.shuffle(&mut deck);
let checkpoint = (deck, rng.state());

let (saved_deck, state) = checkpoint;
let mut restored = Random::new(state);
assert_eq!(saved_deck, deck);
assert_eq!(restored.next_u64(), rng.next_u64());
```

`state()` captures the stream position. Save the deck and its cursor separately.
`below(n)` samples `0..n`; a zero bound returns `None` without consuming a draw.
For previews across refills, see [`ShuffleBag`](src/lib.rs).

## Integration and checks

For `vonk_core::random`, enable `simulation` or `foundation` on `vonk-core`.

```sh
cargo run --locked -p vonk-random --example preview
cargo test --locked -p vonk-random
```
