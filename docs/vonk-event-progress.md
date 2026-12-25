# Event implementation checkpoints

Base `005aee24cc51303b0e3fdd911d003105d1245724`, clean dev, rustc 1.101.0, aarch64-apple-darwin.
`cargo test --locked -p vonk-core --quiet` passed (no tests); `-p vonk-event` had no matching package.
No prior event package, callers or progress file found. The requested module directories
and integration targets supplement the workspace's sibling tests for lib and prelude.
See [plan](../plan-event.md) for acceptance and dependencies. Commands below use the workspace root.

| IDs | State | Evidence | Changed files and dependencies | Next action |
|---|---|---|---|---|
| E01 | done | steps_order_by_tick_then_phase: missing exports then `cargo test --locked -p vonk-event` 2 passed; metadata one vonk_event; registration passed | Cargo manifests, test registration, lib, prelude, event fe643cac, lock 67de326c | E02 |
| E02 | done | full_queue_returns_original_non_clone_value: Queue absent; `cargo test --locked -p vonk-event --lib` passed, drops in live_delivery | queue/channel 91a1208c before fmt, event | E03 |
| E03 | done | dropping_a_partial_read_preserves_the_suffix: Subscription absent; same command 3 passed | subscription 008c5b8d before fmt | E04 |
| E04 | done | invalid_step_keeps_both_topics_pending and doctest: bus API absent; `cargo test --locked -p vonk-event` 10 passed after fmt, clippy and registration clean | bus ea137b7c before fmt, pubsub, prelude, live_delivery, README | E05–E07 |
| E05 | done | two_hits_one_death_across_render_schedules: [30,30,30] and zero hits; overflow and retry exposed partial staging, duplicate FirePressed. `cargo test --locked -p vonk-event --test headless` 10 passed | tests/support/headless 62e42763, tests/headless, examples/headless a2b50015 | E08 |
| E08 | done | public_example_matches_headless_trace: empty audio; `cargo test --locked -p vonk-event` 31 passed, fmt, clippy clean. `cargo run --locked -p vonk-event --example headless`: 18,0,0 HP; audio 1,1,0; HUD [18,0], one death, empty next frame, reload 30 | README, headless, baseline E07. Local single-target fixture. | E09–E14 |
| E06 | done | eviction_does_not_imply_reader_loss: stats, discard, unregistered_attempts missing. `cargo test --locked -p vonk-event --test diagnostics --test live_delivery --lib` 12 passed including seeds 7,1009,5521. `--doc` 5 passed; isolated coverage 98.13% lines (target/event-live-coverage.txt) | bus, channel, diagnostics, tests/diagnostics 964914eb pre-fmt; lock 66f17931 | combined playable gate |
| E07 | done | steady_state_transport_reuses_capacity: missing Bus/Vector and p95 helpers; `cargo test --locked -p vonk-event --test transport` passed, 4,096 wraps. `cargo bench -p vonk-event --all-features` 72 cases, zero steady allocations; see BENCHMARKS.md for timing and sampling limits | benches/vonk-event/live cf08c231, main, tests/transport f5e66ca6, stats_alloc dev only | E08 |
| E09 | done | shuffled_producers_yield_the_same_trace: nonempty boxes, then bad validation and commit binding; `cargo test --locked -p vonk-event --test dispatch` 7 merge tests passed | dispatcher/merge c90a85e7, queue/outbox, bus; one complete merge per step | E19 |
| E10 | done | disconnect_before_turn_skips_listener: disconnected listener ran, then one-shot and unwind failures; same command 5 signal tests passed | dispatcher/signal 6446f969; combined scheduling/dispatch/policies/diagnostics/live_delivery 41 passed | E20 |
| E13 | done | cancelled_handle_cannot_cancel_reused_slot cancelled replacement, backward time and invalid restore accepted; `cargo test --locked -p vonk-event --test scheduling --lib` 22 passed, 12,288 model operations | scheduler ad8edd53, checkpoint, scheduling; zero disables scheduling | E17 |
| E11 | done | filtered_read_advances_only_the_scanning_reader missing payload, steps, target; `cargo test --locked -p vonk-event --test policies` 5 selection tests passed | filter c5f72bac, tests/policies 5237a8ea | E19 |
| E12 | done | first_denial_returns_payload_without_staging missing pipeline and counters; same suite 4 policy tests plus saturation unit test passed | middleware 8b897916. Static rule identifiers and reasons | E19 |
| E14 | done | revision_counts_batches_including_empty_ticks missing TickBatch/Revision; `cargo test --locked -p vonk-event --lib stream::` 2 passed incl CRC-32C standard vector and split update; creation tested E15 | stream/format ab62e2e5 before fmt, values, mod | E15 |
| E15 | done | competing_appends_at_one_revision_have_one_winner unresolved store; `cargo test --locked -p vonk-event --test store_contract --lib` 14 passed including 128-operation seed 1009 | tests/store_contract, stream/ports, store/memory 67aad096 pre-fmt | E16 |
| E16 | done | snapshot_selection_never_crosses_target_or_stream missing snapshot module; `cargo test --locked -p vonk-event --test store_contract --lib` 10 passed, fallback and bad state tested E17 | snapshot 5b39b4de, store/memory | E17 |
| E17 | done | replay_from_s1_matches_full_replay_suffix missing replay then missing GameDriver; scheduled_command_and_trace_survive_the_exact_checkpoint missing record then from_start. `cargo test --locked -p vonk-event --test reconstruction --test store_contract --test scheduling --test headless` 35 passed including fallback, private decode/read failure, fresh identity, frozen endpoint, eviction and atomic installation. Memory doctests 15 passed | store/mod 0df39823, replay/mod e124304d, replay/runner, trace 73cf45bc, support/game 66d6adbb | E18, E22, E24 |
| E18 | done | corrected_prediction_never_emits_a_death_reward missing EffectBuffer; same 35-test run: 13 HP, one corrected effect, no rewards, duplicate, rewind and capacity checks | replay/effects f916df98; process-local confirmation only | E20 |
| E19 | done | inspector_overflow_does_not_change_game_reads missing Inspector, preview and formatting counters; `cargo test --locked -p vonk-event --test diagnostics` 12 passed plus unit and doctests, scoped lines 98.43% | diagnostics/inspector c109a160, tests/diagnostics f5ee0136 | E20 |
| E20 | done | append_failure_keeps_confirmed_state_and_effects_for_retry missing confirm, uncertain_append_requires_matching_stored_input missing reconcile_append; live_replay_and_restored_runs_agree missing run_session. `cargo test --locked -p vonk-event --test game_loop --test reconstruction --test diagnostics` 21 passed; `cargo run --locked -p vonk-event --example record_replay` passed | replay/reconciliation, support/game, examples/record_replay; four cadences × two orders × inspector on/off | E21 |
| E21 | done | documented_public_examples_compile_and_run failed on missing headless command; `cargo test --locked -p vonk-event --no-default-features --quiet` 122 passed (16 suites), example builds, strict integrated game lint and registration passed. Cargo metadata: one vonk_event; default tree has no runtime dependencies | README, examples, tests/public_examples; game 6479148a, record_replay 60ede6dc, runner 81c9bcaa | E26 |
| E22 | done | reopen_preserves_batches_snapshots_and_named_replays returned BackendUnavailable; import_uses_the_sources_pages_even_when_destination_reads_are_disabled exposed zero-page destination validation. `cargo test --locked -p vonk-event --features sqlite --test backend_parity --test sqlite_recovery --test store_contract` passed 8 shared contracts, 10 recovery, 2 parity | store/sqlite/mod c33c6ca4, tests/store_contract deb99e9f | E27 |
| E23 | done | interrupted_commit_never_exposes_a_partial_tick initially lacked backend; rollback, eviction, corrupt heads and target regressions. Same command passed, plus library replay import interruptions before/after commit | tests/sqlite_recovery e0a32c54; direct uncommitted SQL for one interruption fixture | E27 |
| E24 | done | portable_replay_plays_after_original_store_is_gone missing APIs; `cargo test --locked -p vonk-event --features sqlite --test portable_saves` 14 passed including 6,000-batch spool | stream/format, replay/portable, snapshot/portable, FORMAT.md, fixtures; combined 4b43045d7fb74f68 | E26, temporary disk required |
| E25 | done | failed_export_preserves_the_previous_save missing helpers, directory destination and interrupted EOF regressions; same portable suite passed, injected write/sync/rename faults and alias checks | same fingerprint; macOS verified, non-Unix alias checks conservative | E26 |
| E26 | done | memory_and_sqlite_exchange_both_save_kinds missing transfer verification and files; shared run above passed with 3 fresh processes. `cargo run --locked -p vonk-event --no-default-features --example save_load -- memory` and `--features sqlite --example save_load -- sqlite` passed | tests/backend_parity, support/transfer, examples/save_load; 4 backend pairs, head 5/4, corrected 13 HP | E27 |
| E27 | done | selected_backend_runs_the_same_public_game_loop failed on missing memory instructions then passed for both builds. malformed_pages_cannot_confirm_or_install_a_tick returned Committed for an impossible continuation; fixed, 32 reconstruction, portable and contract tests passed | CI, benchmarks, consumer, documentation, replay/reconciliation, SQLite append barriers | Release checks passed below; no pending test |

Concurrent edits appeared after E04: config, id, serialization, time, core and shared manifests.
Preserve these. Registration check initially stopped at `vonk-config/src/lib.test.rs`; `bash .github/check-test-targets.sh` passed after E11–12.

## Release checkpoint — 2026-12-25

E01–E27 verified on the uncommitted `dev` tree at the base revision above.
Concurrent workspace work extracted CRC-32C into `vonk-checksum`. Rechecked
the shared implementation, golden bytes and both build configurations. The
default dependency tree contains only `vonk-event` and `vonk-checksum`.
No existing event package was renamed. No breaking caller migration was required.

Input fingerprint `6eeaa4a7fab7f4b5` (event subtree alone `35afd33f3c0ed756`).
Includes untracked sources, binary fixtures, reports and manifest changes;
excludes this self-referential log and build artifacts. Reproduce from the root:

```sh
git ls-files -co --exclude-standard -- crates/vonk-event crates/vonk-checksum Cargo.toml Cargo.lock .github/check-test-targets.sh .github/workflows/ci.yml .github/ci/rust.sh README.md plan-event.md | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256
```

| Checks run from the root | Result |
|---|---|
| `cargo check -p vonk-event --no-default-features`, `cargo test -p vonk-event --no-default-features` | Passed, 128 tests across 17 result summaries |
| `cargo test --locked -p vonk-event --all-features` | Passed, 142 across 19 summaries, including 17 doctests, 10 SQLite recovery tests, 8 shared contracts and both parity tests |
| `cargo test --workspace --all-features`, `cargo test --locked --workspace --no-default-features` | Both passed. All-feature log contains the event doctests and every named integration target |
| `cargo fmt --all -- --check`, `bash .github/ci/quality.sh`, `bash .github/ci/self-test.sh`, `bash .github/ci/dependencies.sh`, `git diff --check` | Passed, including registration, strict workspace Clippy and rustdoc with missing docs denied |
| `cargo clippy -p vonk-event --all-targets --all-features -- -D warnings`, same with `--no-default-features` | Passed both |
| `RUSTDOCFLAGS='-D warnings' cargo doc -p vonk-event --no-deps --all-features`, `cargo check --locked --workspace --benches`, `cargo build --locked --workspace --release --all-features` | Passed |
| `PACKAGES='["vonk-event"]' bash .github/ci/rust.sh all` and `minimal` | Passed. Also ran `headless`, `record_replay`, `save_load -- memory` without SQLite and `save_load -- sqlite` with SQLite directly. All assertions passed |
| `CARGO_LLVM_COV_TARGET_DIR=target/coverage-event-shared cargo llvm-cov --locked -p vonk-event --all-features --lib --tests --quiet --show-missing-lines` | 95.82% lines, 96.36% functions, 88.97% regions; `bash .github/ci/coverage.sh` passed the workspace gate at 98.25% lines |
| `cargo bench -p vonk-event --all-features` | Passed; [integrated report](../crates/vonk-event/BENCHMARKS.md). All 72 live rows had zero steady-state allocations and reallocations |

`append_barriers_preserve_the_revision_and_input_together` exercised the real
adapter on both sides of commit. Child processes had to exit at the barrier
with code 42. A missing child completion marker initially failed the transfer
test; it now verifies captured output from fresh SQLite processes and from the
offline memory-only consumer after the original database is moved. All four
transfer pairs reproduced S1 at 18 HP and R4 at 0 HP, one death and one timer.
Corrected prediction ended at 13 HP with one hit effect and no death reward.

Local logs: `target/event-{memory,all,workspace,coverage,quality}-shared.log`,
`target/event-workspace-coverage.log` and `target/event-benchmark-isolated.log`.
Uncovered lines include failed reservations, defensive decoding and driver
errors, database error mapping and file I/O paths. The local run covered
macOS; other platforms' replacement semantics remain unverified. Long archives
may use temporary disk, and atomic imports stage a memory copy subject to
logical quotas. Effect confirmation is process-local; persistent rewards
need an idempotent recipient. Heap figures sample requested bytes.
