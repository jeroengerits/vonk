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

Events arrive before the elapsed-time update. A quit event ends this frame
without adding its 20 nanoseconds.

## Choose features

- `audio` is enabled by default. It provides mixing and adds playback
  buffering when combined with `desktop`.
- `desktop` adds a paced loop. Implement `View` to supply the frame and
  follow the [window setup](../vonk-window/README.md).
- `gpu` enables `desktop` and adds [native scene presentation](../../README.md#optional-native-presentation)
  with an RGB fallback.
