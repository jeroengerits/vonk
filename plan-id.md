# vonk-id implementation plan

Target `crates/vonk-id`, `vonk_id`. Allocate stable names and recyclable handles
deterministically within an explicitly owned domain. A replay forks a domain.
Applications maintain separate streams for independent worlds and asset kinds.

| ID | Depends on | Private module and acceptance |
|---|---|---|
| I01 | baseline | `id`: typed nonzero u64 values, raw conversion, ordering/hash without marker bounds, compile-fail mixed kinds. A generator issues the last value once and stays exhausted. |
| I02 | baseline | `handle`: typed slot and generation, deterministic reuse, double-free and stale rejection, generation retirement instead of wrapping. |
| I03 | I01–02 | Persist generator cursor, slot status and reuse order. Reject malformed images before replacing a live pool. Compare generated operations against an independent live set and restored suffix. |
| I04 | I03 | Public import tests, runnable example, operation benchmarks and [integration](docs/foundations.md) mapping IDs to spatial keys and rejecting stale contacts. |

Keep allocation separate from object storage. Never infer identity from addresses,
wall time, thread order or a global counter. Test `cargo test --locked -p vonk-id`;
use the [event execution contract](plan-event.md#1-opencode-execution-contract).

## Implementation evidence

Baseline `005aee2`: untracked plan and crate scaffold; `cargo test --locked -p
vonk-id` passed with zero tests. All test commands below use this package prefix.

- I01 green: `--test id` initially failed with E0432 for `Id` and `IdGenerator`.
  The four tests now pass, including `last_id_is_issued_once_even_across_restore`
  and `restore_rejects_zero_and_replays_the_same_suffix`. `--doc` passed both
  mixed-kind compile failures. `Id::new` and `get` convert at raw boundaries.
  `IdGenerator::snapshot()` saves `Option<u64>` (next name or `None` when
  exhausted); `from_snapshot` rejects `Some(0)` with `TryFromIntError`.
- I02 and I04 red: after adding the missing exports, `--test handle` failed
  `reuse_follows_reverse_release_order_and_invalidates_old_handles` with
  `(2, 1)` instead of `(0, 2)`; `--test lib` failed
  `spatial_keys_resolve_only_current_contacts` because the slot changed.
  After implementing LIFO reuse, `--test handle --test lib` passed all four
  tests.
- I02–03 green: `--test handle` failed with E0432/E0599 for the missing
  snapshot types and `from_snapshot`. `last_generation_retires_permanently`,
  `restore_preserves_non_sorted_free_stack_and_live_slots`,
  `invalid_images_leave_live_pool_and_reuse_order_untouched` and
  `generated_operations_match_live_set_and_restored_suffix` now pass. The
  latter checks 4,096 generated operations in 32 replay segments. All 14
  package tests and doctests passed before the I04 documentation work.
- I04 green: `src/lib.test.rs` exercises the exported types, spatial-key
  resolution and handle equality across replay branches. `README.md` supplies
  the crate doctest. `examples/identity.rs` and `benches/vonk-id/` compile
  under the all-target check; see `BENCHMARKS.md` for the cases. The engine
  integration and shared workspace checks belong to the separate core task.

I01–I04 package work done. Tested crate fingerprint `8820d27afc48`
(Git hash of the `git hash-object` output for the manifest, README,
BENCHMARKS, then `src/*.rs`, `examples/*.rs` and `benches/vonk-id/*.rs`).

- `cargo test --locked -p vonk-id`: 16 passed, including three doctests.
- `cargo fmt -p vonk-id --check`: passed.
- `cargo clippy --locked -p vonk-id --all-targets -- -D warnings`: passed.

The [workspace run](docs/foundations.md#measurements) measured 28 cases.

## Ownership and replay

`Handle::from_parts(slot, generation)` accepts a zero-based `u32` slot and a
nonzero `u32` generation. `slot()` and `generation()` recover both raw values.
`HandlePool::snapshot()` returns `HandlePoolSnapshot { slots, free }`.
`SlotState::Occupied(g)` records a live generation; `Free(g)` saves the next
generation (at least two); `Retired` permanently excludes a slot. The last
entry of `free` is next. Both `HandlePool::from_snapshot` and `restore` consume
the image and return `Result<_, PoolSnapshotError>`; only `restore` replaces
an existing pool, and only on success.

Applications scope every value to one kind, world and timeline. Stage both
allocators with matching object data before publishing a restored world.
No allocator can detect that a structurally valid cursor or handle came from
another world or a discarded future. Clear external references on rollback
or check an application-owned branch identifier before accepting them.
