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

After flushing commands and draining events for the tick, save:

- `World::snapshot()` for allocator state only.
- Versioned component records in stable order, keyed by `Entity::parts()`.
- The tick and random generator state for deterministic replay.

Bound decoded lengths before calling `World::restore`. Resolve saved parts
in the restored world and attach components to those new handles. Handles
from the original world remain foreign even when their parts match.

The [arena example](examples/arena.rs) validates a temporary world before
replacing the live one. It compares subsequent ticks and the next allocated
handle against the original run.
