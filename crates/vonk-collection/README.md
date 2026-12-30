# vonk-collection

Import `vonk_collection::CollectionExt` or `vonk_collection::prelude::*`
to group, index and rank iterator items. The crate uses safe Rust and has
no runtime dependencies.

For `vonk_core::collection`, enable `collection` on `vonk-core`.

```rust
use vonk_collection::prelude::*;

let inventory = [("bow", 1), ("arrow", 2), ("arrow", 3)];
let by_name = inventory.iter().group_by_key(|item| item.0);
assert_eq!(by_name["arrow"].len(), 2);
assert_eq!(inventory.iter().count_by(|item| item.0)["bow"], 1);
```

Use `.iter()` to retain ownership and `.into_iter()` to move records into the
result. Selectors receive a reference to the iterator item. Prefer `unique_by`
and `duplicates_by` with a small key for large records. `unique` clones each
input for tracking. `duplicates` retains the first item for each value and
yields the second without requiring `Clone`.

Use `try_key_by` for an inventory that requires unique IDs. When several rows
intentionally share an ID, `group_by_key` preserves the input order within each
group.

## Choosing an operation

Hash table costs are expected, assuming constant-time keys. Here n counts
input items across both sides, d counts distinct keys and k is the ranking
limit. Storage includes results. Hash map traversal order is unspecified.

| Operations | Behavior | Time | Storage |
|---|---|---|---|
| `group_by_key`, `group_by_key_ordered` | Input order within each group; ordered version sorts keys | O(n), ordered O(n log(d+1)) | O(n) |
| `count_by`, `frequencies`, `mode` | Counts saturate at `usize::MAX`; modes follow first appearance | O(n) | O(d) |
| `key_by`, `try_key_by` | Keep the last value or fail at the first repeated key | O(n) | O(d) |
| `unique`, `unique_by`, `duplicates`, `duplicates_by` | Lazy first or second occurrences | O(n) | O(d) |
| `all_unique`, `all_unique_by` | Stop at the first duplicate | O(n) | O(d) |
| `first_or_error`, `sole` | Inspect up to one or two items | O(1) | O(1) |
| `sole_where`, `at_least`, `at_most`, `exactly` | Stop once the answer is known | O(n) | O(1) |
| `difference`, `difference_by`, `intersection`, `intersection_by` | Index the right side immediately, then stream distinct left matches or exclusions | O(n) | O(d) |
| `union`, `symmetric_difference` | First appearances, left before right; union streams, symmetric difference buffers both sides | O(n) | O(d) |
| `median` | Buffer items and select the lower middle rank | O(n) | O(n) |
| `min_max` | One pass; empty input gives `None` | O(n) | O(1) |
| `top_by`, `bottom_by` | Stable ties, best first; zero limit skips the input | O(n log(k+1)) for k > 0 | O(min(n,k)) |

When equal keys span the ranking cutoff, the earliest items fill the
remaining places. For example, `top_by(2, |item| item.1)` on an iterator
over `[("a", 3), ("b", 5), ("c", 3)]` selects `"b"` then `"a"`.

For repeated frame queries, use a caller-owned map with `clear` and `entry`
when capacity reuse matters. These helpers create fresh results. For a single
lookup, `find` avoids building an index.

## Examples and checks

See `crates/vonk-collection/BENCHMARKS.md` for input distributions and
the distinction between building and consuming an iterator.

From the workspace root:

```sh
cargo run --locked -p vonk-collection --example inventory
cargo run --locked -p vonk-collection --example entities
cargo run --locked -p vonk-collection --example assets
cargo test --locked -p vonk-collection
```
