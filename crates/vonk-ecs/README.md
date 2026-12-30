# vonk-ecs

## Register systems and schedule work

Use `Schedule::register` for named plugins. Install prerequisites first.
The builder adds systems to an isolated schedule. Success appends them
in phase order; an error discards the additions. Existing systems in the
same phase run first. A dependency controls registration order; deferred
commands still become visible at the next phase.

```rust
use vonk_ecs::{Phase, Schedule, World};
let mut schedule = Schedule::<u64>::default();
schedule.register("clock", &[], |systems| {
    systems.add(Phase::Input, |_, tick, _| *tick += 1);
    Ok(())
})?;
let mut tick = 0;
assert!(schedule.run(&mut World::default(), &mut tick).is_empty());
assert_eq!(tick, 1);
# Ok::<(), vonk_ecs::PluginError>(())
```

Enable `tasks` for `Tasks<T>`. Set worker count and outstanding capacity
separately. Collect in submission order with `try_next` or `wait_next`.
An uncollected result still occupies capacity. Pass owned data to jobs
and apply their results on the schedule thread. For deterministic runs,
wait at a fixed phase or record when each result enters the simulation.
Dropping the pool waits for all accepted work. Avoid jobs that depend
on the dropping thread for progress.

`World` owns entities and typed components for a single-threaded simulation.
Start with the [world example](src/lib.rs). Queries and joins visit live
entities in ascending slot order, even after component removal moves a row
in storage. `each_mut::<A, B>` rejects identical component types before
calling the visitor.

```rust
use vonk_ecs::World;
let mut world = World::default();
let entity = world.spawn()?;
world.insert(entity, 100u16)?;
assert_eq!(world.get::<u16>(entity), Some(&100));
# Ok::<(), vonk_ecs::Error>(())
```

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

## Integration and checks

For `vonk_core::ecs`, enable `ecs` on `vonk-core`.

```sh
cargo test --locked -p vonk-ecs
```
