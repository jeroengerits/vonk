# vonk-runtime

Implement `Application` once and drive it with scripted events through
`advance` or a desktop loop through `run`.

## Check shutdown without a window

```rust
use vonk_runtime::{Application, Event, advance};

struct Counter(u64);

impl Application for Counter {
    fn update(&mut self, ns: u64) -> vonk_runtime::Result<()> {
        self.0 += ns;
        Ok(())
    }
}

let mut app = Counter(0);
advance(&mut app, [], 10).unwrap();
assert!(advance(&mut app, [Event::Quit], 20).unwrap().quit);
assert_eq!(app.0, 10);
```

Desktop `run` advances a presentation deadline by one period each iteration.
Late wakeups shorten the following sleep. When work exceeds the deadline,
the next iteration starts immediately and pacing resumes from that point.
Set `VONK_FRAME_STATS=1` to write
`loop INDEX DELTA WORK PRESENT POLL UPDATE AUDIO DRAW` to stderr
after each successful presentation. Times are nanoseconds. `DELTA` measures
start to start, `WORK` runs from polling through the return of `present`,
and `PRESENT` measures that call alone. The last four fields split the
preceding work into event collection, event delivery and simulation, audio
queue servicing, and view update. The compositor may display later.

Events arrive before the elapsed-time update. A quit event ends this frame
without adding its 20 nanoseconds.

## Choose features

- `audio` is enabled by default. It provides mixing and adds playback
  buffering when combined with `desktop`.
- `desktop` adds a paced loop. Implement `View` to supply the frame and
  follow the [window setup](../vonk-window/README.md).
- `gpu` enables `desktop` and adds [native scene presentation](../../README.md#optional-native-presentation)
  with an RGB fallback.

## Integration and checks

For `vonk_core::runtime`, enable `platform` on `vonk-core`.

```sh
cargo test --locked -p vonk-runtime
cargo test --locked -p vonk-runtime --features desktop
```
