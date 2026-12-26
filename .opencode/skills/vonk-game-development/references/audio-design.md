# Make cues distinguishable

Use original effects. Inspect [Mixer](../../../../crates/vonk-audio/src/lib.rs) and [Pilot::step](../../../../games/abyss/src/main.rs). A sweep takes sample count, starting and ending frequency and noise gain. Render mono samples through `Application::mix`. Simulation emits the event once; drawing never retriggers it.

Set a voice budget, short low-priority pickup sounds and a distinct warning rhythm. Reserve space for danger and end states. Check whether a voice request succeeds. `set_volume` accepts 0 through 1; `clear` stops voices while retaining volume. Expose mute, clear buffered sound on interruption and keep essential warnings visible.

Test a single impulse, simultaneous pickups, repeated damage, sustained warning, muted launch, pause, restart and expiry. Check nonzero active samples, silence after clearing, finite peaks within [-1,1] and unchanged gameplay without playback. Listen on hardware for clipping, fatigue and masking before claiming a balanced mix.
