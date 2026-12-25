# Event transport benchmarks

Run from the workspace root:

```sh
cargo test --locked -p vonk-event --test transport -- --test-threads=1
cargo check --locked -p vonk-event --all-features --bench vonk-event
cargo bench -p vonk-event --all-features
```

## E07 live delivery baseline

Measured 2026-12-25 on an Apple M4 Max, 36 GiB, macOS 27.2.1, with
`rustc 1.101.0 (4fe83d837 2026-12-22)` targeting `aarch64-apple-darwin`,
LLVM 23.1.8, Cargo's optimized bench profile (thin LTO). The working tree
included live delivery and channel statistics on top of `005aee2`.
Compare runs on the same host and profile. These are synthetic batches;
use a representative game trace before setting a frame budget.

Each row uses prebuilt inline byte arrays of 8 or 1,024 bytes. Event `i`
contains the low byte of `7 + i` repeated throughout (seed 7). Pending and
history capacities each equal `max(1, events)`. Every nonempty bus batch
replaces a full history after warm-up. The additional idle-topic rows have
eight readers and 32 other registered types with one slot per buffer.

The vector baseline pushes into one reserved typed `Vec`, commits by exposing
its length and scans with a cursor per reader. Clearing it and resetting
cursors happen before timing. It keeps one batch and omits type lookup,
sequence metadata and lag detection. The bus calls `try_publish` per event,
commits once and drains each subscription. Both paths pass each borrowed
payload reference through `black_box` and verify the delivery count. The
scan excludes game logic and payload traversal.

Each row reports setup time and allocation counts separately, then uses
eight warm-up batches, eight allocation probes and 100 timed batches.
Publication is mean nanoseconds per event; commit and complete fan-out are
means per batch. Batch p95 is the 95th smallest elapsed time from the start
of publication to the end of fan-out, including intermediate clock reads.
Timer overhead and resolution dominate the shortest batches. For comparison,
capture the CSV rows printed by the benchmark and match transport, payload
bytes, events and readers.

### Batch latency

Each cell is **vector / bus** p95 in nanoseconds.

| Bytes | Events | 0 readers | 1 reader | 8 readers | 32 readers |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 0 | 84 / 84 | 84 / 84 | 84 / 125 | 84 / 334 |
| 8 | 1 | 84 / 84 | 84 / 84 | 84 / 167 | 84 / 375 |
| 8 | 1,000 | 500 / 12,209 | 1,542 / 12,417 | 9,917 / 17,042 | 40,250 / 31,375 |
| 8 | 10,000 | 9,292 / 110,458 | 18,708 / 114,625 | 94,167 / 147,042 | 331,334 / 273,375 |
| 1,024 | 0 | 42 / 83 | 42 / 84 | 42 / 125 | 83 / 292 |
| 1,024 | 1 | 84 / 84 | 83 / 84 | 83 / 125 | 84 / 334 |
| 1,024 | 1,000 | 12,916 / 58,083 | 14,541 / 59,000 | 21,125 / 60,750 | 43,416 / 84,167 |
| 1,024 | 10,000 | 145,250 / 589,416 | 155,625 / 580,500 | 231,375 / 621,292 | 474,625 / 742,334 |

### Phase costs and retention

10,000 events, eight readers. Times are in nanoseconds. Setup is a single
observation per row, including reservation and cursor creation.

| Bytes | Transport | Setup | Publish/event | Commit | Fan-out | Batch p95 | Peak heap bytes |
| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | Vector | 667 | 0.81 | 17.48 | 78,757.97 | 94,167 | 80,064 |
| 8 | Bus | 916 | 6.48 | 34,302.87 | 40,678.75 | 147,042 | 680,420 |
| 8 | Bus + 32 idle | 12,125 | 6.61 | 34,661.25 | 41,511.66 | 156,583 | 687,872 |
| 1,024 | Vector | 667 | 13.58 | 8.29 | 81,317.53 | 231,375 | 10,240,064 |
| 1,024 | Bus | 1,417 | 23.45 | 322,297.88 | 41,951.68 | 621,292 | 21,000,420 |
| 1,024 | Bus + 32 idle | 10,375 | 23.42 | 324,159.59 | 42,344.99 | 622,416 | 21,007,872 |

The 32 idle topics raised mean empty commit time for the 8-byte case with
eight readers from 18.34 to 84.17 ns. For larger batches, copying large
inline payloads into retained history accounts for work absent from the
vector's length update.

**Rejection:** a separate full one-slot `u64` topic, eight warm-up attempts
then 100 batches of 10,000 failed publishes. Mean 6.16 ns per rejection,
65,917 ns batch p95, zero allocations and reallocations. The pending item
remained staged.

### Allocation and wraparound checks

`stats_alloc` 0.1.10 instruments the system allocator in the standalone
benchmark and the single-test `transport` binary. Counters are process-wide.
Inputs are built before setup; the allocation probes cover publication,
commit and borrowed reads only. The payloads have no destructors. Formatting,
recording, adapters and consumer work are outside the probes.

All 72 live rows recorded **zero allocations, reallocations and frees**
after warm-up. In the eight-reader rows, setup used 2 allocations for the
vector, 7 for the bus, and 107 plus 4 reallocations with idle topics.
Peak retained heap is the maximum net requested bytes since setup, sampled
after reservation and at batch boundaries. It includes the registry,
buffers and cursors, excludes inputs, stack space and allocator overhead,
and stayed at the reserved size. It does not measure process RSS.

The separate wraparound test commits 4,096 bursts of seven `u64` events
into 17 history slots. It checks all 56 deliveries per burst, empty second
reads, a pending high-water mark of seven, retention capped at 17 and
28,655 cumulative evictions. After eight warm-ups it checks both allocator
activity per burst and net heap bytes against the original reservation.

## E27 integrated run

Measured on the E07 machine and profile on 2026-12-25 with `sqlite` enabled
and the shared `vonk-checksum` implementation. Run the commands above after
other build and coverage jobs finish. The first concurrent run showed large
outliers, including a 1.71 ms batch p95 for the 1,024-byte bus case below.
All tables here use the subsequent run with those jobs finished.

### Transport

The full E07 matrix ran again: 32 vector, 32 bus and eight idle-topic cases.
All 72 recorded zero steady-state allocations and reallocations. Selected
results for 10,000 events and eight readers (100 batches after warm-up):

| Transport | Bytes/event | Publish ns/event | Commit µs | Fan-out µs | Batch p95 µs | Peak requested B |
|---|---:|---:|---:|---:|---:|---:|
| Vector | 8 | 0.64 | 0.014 | 78.27 | 90.58 | 80,064 |
| Bus | 8 | 6.43 | 33.40 | 40.82 | 144.96 | 680,420 |
| Bus + 32 idle topics | 8 | 6.47 | 33.98 | 40.61 | 143.58 | 687,872 |
| Vector | 1,024 | 13.88 | 0.015 | 80.16 | 232.88 | 10,240,064 |
| Bus | 1,024 | 23.73 | 322.51 | 41.60 | 615.54 | 21,000,420 |
| Bus + 32 idle topics | 1,024 | 23.80 | 322.77 | 41.82 | 618.00 | 21,007,872 |

E07's corresponding bus p95s were 147.04 and 621.29 µs; requested heap
was unchanged. The 1,024-byte case spends most of its time moving payloads
into retained storage. A full 8-byte channel rejected 10,000 attempts per
batch at 6.01 ns/attempt (62.96 µs p95) with zero allocations or reallocations.
These differences between individual runs do not establish a speedup.

### Dispatch, selection and scheduling

Each case uses 1,024 sequential `u64` inputs, eight warm-up batches and
100 measured batches. Paired values follow the order in the case label.
Allocation counts cover all measured batches; the last column counts
reallocations separately.

| Case | Mean ns/input | Batch p95 ns | Allocations | Reallocations |
|---|---:|---:|---:|---:|
| Merge, 1 / 8 producers | 0.92 / 1.45 | 1,000 / 1,542 | 200 / 200 | 0 |
| Signal, 0 / 1 listeners | 2.01 / 10.87 | 2,417 / 18,542 | 0 / 102,400 | 0 |
| Signal, 8 / 32 listeners | 24.08 / 63.59 | 31,667 / 72,583 | 102,400 each | 0 |
| Filter, 1 / 63 matches in 64 | 0.54 / 0.79 | 584 / 834 | 0 | 0 |
| Admission, 0 / 2 passing rules | 1.76 / 1.90 | 1,875 / 1,917 | 0 | 0 |
| Schedule | 39.18 | 42,500 | 14,400 | 0 |
| Cancel | 21.81 | 22,875 | 0 | 0 |
| Drain | 18.17 | 20,750 | 100 | 800 |
| Inspection off / on | 9.65 / 12.76 | 10,000 / 13,167 | 0 | 0 |

Merge includes validation, sorting reverse submissions and staging. Filling
outboxes and committing are outside the timer. Signals snapshot the listeners
and increment a counter per callback. Filters scan every input; admission
uses an already resolved publisher. Scheduling uses 64 deadlines and drain
includes the owned result allocation. Inspection includes publication and
commit in both cases and a metadata poll only when enabled.

### Confirmed history

The driver plays the four-tick combat scenario, then empty ticks. It simulates
before timing each append, checks both reconstructed images, reads in pages
of 32 and saves one 130-byte canonical checkpoint four ticks before the end.
All times below are ns. Append uses every tick. Read and full playback use
five samples each, nearest lookup 20, seek ten; each repeated measurement
has one warm-up. Snapshot write is a single observation.

| Store | Ticks | Append mean / p95 | Read entire range | Snapshot write | Nearest | Full playback | Seek |
|---|---:|---:|---:|---:|---:|---:|---:|
| Memory | 16 | 239 / 916 | 308 | 1,917 | 93 | 10,250 | 3,441 |
| SQLite | 16 | 113,791 / 171,916 | 18,841 | 99,917 | 35,831 | 51,150 | 106,037 |
| Memory | 2,048 | 153 / 208 | 4,391 | 1,916 | 43 | 900,900 | 3,429 |
| SQLite | 2,048 | 68,990 / 103,584 | 1,670,625 | 72,375 | 35,241 | 2,496,691 | 103,533 |

SQLite uses WAL and FULL synchronization. At 16 / 2,048 ticks, mean reopen
over five samples took 424.12 / 392.72 µs. A competing immediate transaction
forced `Busy` after 274.70 / 272.26 ms. Main file growth relative to creation
was 0 / 249,856 B; WAL size during the session was 292,552 / 4,144,752 B.
Short sessions can cost more to seek than to play through. The long session
mostly measures empty ticks; games with dense inputs should measure their
own traces before budgeting frame time.

### Portable files

Snapshot files were 152 B. Replay files included the checkpoint and measured
954 B at 16 ticks and 74,106 B at 2,048 ticks on both backends. Snapshot
operations use ten samples; replay operations use five. Timings are means in
ns except for `sync_all`, timed separately after writing the replay bytes.

| Source | Ticks | Snapshot save / load ns | Replay encode / decode ns | File seek ns | Sync ms |
|---|---:|---:|---:|---:|---:|
| Memory | 16 | 1,825 / 1,150 | 7,458 / 7,758 | 3,858 | 6.72 |
| SQLite | 16 | 26,387 / 1,279 | 59,708 / 8,066 | 3,550 | 4.40 |
| Memory | 2,048 | 1,791 / 1,262 | 511,783 / 454,583 | 4,250 | 4.71 |
| SQLite | 2,048 | 26,262 / 1,133 | 2,151,633 / 423,891 | 3,341 | 24.55 |

The maximum net requested heap sampled at writer / reader calls was
830 / 1,210 B for the short replay and 1,342 / 74,042 B for the long replay
from either source. Sampling can miss transient allocations between calls;
it excludes process RSS, filesystem cache and native SQLite allocations.
Decode and seek use portable data independently of the source store. File
sync varies with local filesystem activity and excludes directory sync.
