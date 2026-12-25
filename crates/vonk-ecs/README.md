# vonk-ecs

`World` owns entities and typed components for a single-threaded simulation.
Start with the [world example](src/lib.rs). Queries and joins visit live
entities in ascending slot order, even after component removal moves a row
in storage. `each_mut::<A, B>` rejects identical component types before
calling the visitor.

## Scheduling a tick

`Schedule::run` executes Input, Simulation and Cleanup in that order.
Systems in a phase run in registration order. A direct world edit is visible
to the next system. Use `Commands` when all systems in the phase should see
the same structural state.

Each phase ends by applying queued commands in submission order. A failed
command leaves earlier successes in place and later commands still run.
Check the returned errors before recording a successful tick. For example,
despawning an entity and then replacing one of its components produces
`Error::Stale`, even if a queued spawn reused its slot.

## Restoring a world

At a completed tick, save `World::snapshot()` alongside component values
keyed by `Entity::parts()`. The snapshot contains allocator state only.
Bound decoded lengths before calling `World::restore`. Resolve saved parts
in the restored world and attach components to those new handles. Handles
from the original world remain foreign even when their parts match.

Run `cargo test --locked -p vonk-ecs` from the workspace root.
