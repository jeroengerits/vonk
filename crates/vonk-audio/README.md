# vonk-audio

Mix short sound effects into mono samples at 48 kHz. A `Mixer` allocates
its voice pool up front. Rendering works without an audio device.

## Render ten milliseconds of an impact

```rust
use vonk_audio::{Cue, Mixer};

let mut mixer = Mixer::new(1);
assert!(mixer.set_volume(0.5));
assert!(mixer.play(Cue::Impact));
assert!(!mixer.play(Cue::Impact));
let mut samples = [0.0; 480];
mixer.render(&mut samples);
assert!(samples.iter().any(|s| s.abs() > 0.01));
```

The second request fails because the only voice is busy. Keep the same mixer
across buffers so active effects can finish. Use `sweep` for a custom pitch
change with noise, or `clear` to stop active effects on restart.

For device playback, enable `desktop` and `audio` in
[vonk-runtime](../vonk-runtime/README.md).
