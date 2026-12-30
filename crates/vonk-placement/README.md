# vonk-placement

Preview an irregular footprint before changing a grid. Use `vonk_placement`
directly with the standard library. Each `(i32, i32)` offset counts whole cells
from an anchor, with x increasing right and y increasing down. Each clockwise
quarter turn maps `(x, y)` to `(-y, x)` before translation.

```rust
use vonk_placement::{PlacementError, QuarterTurn, preview};

fn main() -> Result<(), PlacementError> {
    let mut buildings = vec![(3, 1)];
    let water = [(2, 3)];
    let site = preview(
        &[(0, 0), (1, 0), (1, 1)],
        (2, 1),
        QuarterTurn::One,
        |(x, y)| (0..6).contains(&x) && (0..4).contains(&y),
        |cell| buildings.contains(&cell),
        |cell| !water.contains(&cell),
    )?;
    assert_eq!(site.cells, [(2, 1), (2, 2), (1, 2)]);
    assert!(site.issues.is_empty());
    if site.issues.is_empty() {
        buildings.extend(site.cells);
    }
    Ok(())
}
```

An empty footprint or an `i32` overflow in a final coordinate fails before
any grid query. Otherwise the preview retains every cell in input order, so
you can draw even a rejected footprint. Each repeated cell gets a duplicate
issue. First occurrences outside the grid skip occupancy and terrain checks.
Inside the grid, both checks run and report issues in that order.

Use read-only callbacks. The preview reserves no cells. Check `issues` before
committing and repeat the preview if the grid has changed.

Use the same footprint and rotation for preview and commit. If two builds
target one site in the same tick, commit the first and preview the second
against the updated cells.

## Integration and checks

For `vonk_core::placement`, enable `placement` on `vonk-core`.

```sh
cargo test --locked -p vonk-placement
```
