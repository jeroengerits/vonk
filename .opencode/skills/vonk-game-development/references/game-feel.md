# Define response before decoration

Measure ticks to accelerate, release distance, reversal and time to first feedback. Example: Abyss reaches 32 subpixels per tick in 16 steps, coasts at 15/16 with integer truncation and responds to reverse thrust immediately. A precision jumper might buffer one early press and allow a short grace period off a ledge. Test tap, hold, release, reversal and blur separately.

| Trigger | Visual response | Audio | Lifetime and priority |
|---|---|---|---|
| Pickup | Change load, scatter sparks | Rising chirp | One burst, suppress duplicates |
| Hit | Flash, small camera offset | Noisy impact | One per damage window, outranks collection |
| Low air | Persistent text and pulsing gauge | Alarm | Rate-limit while low; stop on refill |
| Upgrade | Change value and balance | Confirmation | Once per paid level; use separate denial feedback |
| Threat | Show path before charge | Optional approach cue | Leave time to dodge |
| Victory | Hold result and score | Completion sweep | Clear stale effects and play once |

Set exact durations in game ticks, including any hit stop. Suppress stale cues on replay seek, mute and restart. Prefer adjustable shake. Compare identical commands with drawing and sound skipped; outcomes must agree. See [audio](audio-design.md).
