# Boundaries and timing

Own authoritative rules in a plain game value. A host translates ordered events, advances the clock and consumes outcomes. A view reads the game. Keep filesystem, time source and device access at the edges. Small games can use a few functions. Add modules only for independent responsibilities.

In [Abyss](../../../../games/abyss/src/main.rs), Down enters Pilot's tap and held masks. The first fixed update consumes the tap. `Session<Rules>` records the action; `Dive::act` accelerates, updates depth and checks salvage. `Cue::Collect` triggers one sweep. `Screen::draw` reads cargo and flash. Extra draws spend no air. Coalesce simultaneous directions only when the rules define a mask. Preserve order for menu actions.

For continuous play feed elapsed nanoseconds once, process the fixed budget and stop at a modal transition. Record idle steps. For turn-based play commit exactly one accepted action per turn. Reject invalid transitions, clear held input on focus loss and reset timing, pending actions, effects and audio on restart. State explicitly which seed, upgrades and records survive.

Where replay matters, implement `session::Simulation` with stable IDs, rate, bounds and inverse encoding. Separate world and cosmetic draws. Validate candidate loads before replacing state. Define a history limit and recovery policy. Use a game-specific storage directory and score tag. Reproduce seed plus commands through the [test matrix](testing.md).
