# vonk-audio

## Spatial stereo

Use `StereoMixer::new(voices, buses)` for 48 kHz `[left, right]` frames.
Each bus starts at unity. `set_bus` changes the gain of live voices; zero
silences them while their cursors advance. Each output block replaces the
destination and clips the combined mix once.

```rust
use vonk_audio::{Emitter, Sample, StereoMixer};

let effect = Sample::new(vec![[0.5; 2]; 480]).unwrap();
let mut mix = StereoMixer::new(8, 2);
let source = Emitter { position: [2., 0., 0.], reference: 1. };
let id = mix.play(&effect, 1, Some(source)).unwrap();
let mut block = [[0.; 2]; 240];
mix.render(&mut block).unwrap();
assert_eq!(block[0], [0., 0.25]);
assert!(mix.stop(id));
```

`None` preserves the stereo image. A point emitter averages both channels,
then pans with equal power using the direction relative to the listener's
right axis. Gain halves with each doubling of distance beyond `reference`.
Use `place` and `set_listener` between blocks. A coincident source plays
centered. The default listener sits at the origin with positive X to the right.

`Sample::wav(reader, max_frames)` imports reusable PCM16 RIFF/WAVE clips
with one or two channels at 8–192 kHz. The limit counts source frames.
`stream` accepts an owned reader and decodes incrementally with linear
interpolation, holding the final frame for its remaining duration. Use
`BufReader<File>` for disk input. Reads run synchronously inside `render`;
keep blocking I/O off a real-time device callback. If reading fails, the
failed voice stops, other voices finish the block and the first error is
returned. Consume that block once. `write_wav` exports stereo PCM16.

## Mono synthesis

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

## Integration and checks

For `vonk_core::audio`, enable `audio` on `vonk-core`.

```sh
cargo test --locked -p vonk-audio
```
