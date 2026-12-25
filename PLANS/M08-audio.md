# M08 · Play sound effects

**Outcome:** Locking a cluster, clearing rows and ending a game give distinct short audio cues. Silent play and headless simulation work without an audio device.

## Contract and ownership

`crates/vonk-audio` owns a bounded mono PCM mixer, volume control and short original synthesized effects. Use numeric sample generation for nonmusical impacts and sweeps. M01 owns device access and drains the mixer into a limited queue. M06 maps domain outcomes to cues; recorded commands stay independent of device timing.

## Work and handoff

1. Test fixed-length rendering, silence before and after sounds, overlap, peak limiting, mute, invalid volume and a full voice pool. Define how excess requests are rejected and verify they leave active sounds intact.
2. Render finite samples into a caller-provided slice at 48 kHz. Keep cue progression continuous across buffer boundaries. Support clearing outstanding sounds on restart and pause.
3. Request an optional audio queue in the host, bound the buffered duration and refill only available space. Present one cue per live outcome. Suppress effects during M10 reconstruction. Offer mute through M09 and handle device failure without stopping play.

## Acceptance

Run `cargo test --locked -p vonk-audio`. Compare one large render to multiple short renders and assert finite samples in range. Exercise the desktop smoke path with dummy audio if necessary. Report physical listening separately. No music or external recordings are required.
