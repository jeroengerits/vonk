# vonk-resource

`ResourceStore` tracks whole `u64` quantities by resource kind. Declare each
kind once with a static base unit label and a capacity in that unit. Labels
describe the counts; callers supply all conversion ratios.

```rust
use vonk_resource::{ResourceError, ResourceStore};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Material { Ore, Metal }

fn main() -> Result<(), ResourceError<Material>> {
    use Material::{Ore, Metal};
    let mut store = ResourceStore::new();
    store.declare(Ore, "g", 5_000)?;
    store.declare(Metal, "bar", 4)?;
    store.produce(Ore, 2_500)?;
    store.convert(&[(Ore, 2_000)], &[(Metal, 2)])?;
    store.consume(Metal, 1)?;
    assert_eq!(store.available(Ore), Some(500));
    assert_eq!(store.available(Metal), Some(1));
    Ok(())
}
```

Declared kinds start empty. Zero capacity is valid. Blank labels and duplicate
declarations fail. `unit`, `capacity` and `available` return `None` for unknown
kinds. Mutations require declared kinds even for zero amounts.

Conversions consume inputs in slice order, then produce outputs in slice order.
Repeated entries share one balance per kind. Inputs can free capacity for
outputs; an output cannot supply an input. Either slice may be empty.
The first error leaves the entire store unchanged. A subtraction below zero
reports insufficient supply. Addition checks for `u64` overflow before testing
the inclusive capacity limit.

Use `available` for a preview. At commit time, handle the result of `consume`
because an earlier request in the same tick may have used the remaining supply.

## Integration and checks

For `vonk_core::resource`, enable `resource` on `vonk-core`.

```sh
cargo test --locked -p vonk-resource
```
