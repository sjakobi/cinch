# Managed lock-free benchmarks

See the [60-case release measurements and raw samples](results.md).

Run on an otherwise idle Linux host with Clang, Rust and a bootstrapped Cinch
compiler. Supply a new output directory.

```sh
python3 benchmarks/lock-free/run.py build/bootstrap/stage3 /tmp/word-results
```

## Word coordination

This first group contains 20 cases. Each operation runs on one shared cell
with 1, 2 and 4 workers, and on private cells with 2 and 4 workers. A single
worker runs directly. Parallel variants use Cinch scoped tasks or native
threads. All implementations enter the same timed rendezvous. Each block
shuffles the three languages, with one warmup block before 21 measured
blocks. The default is one million attempts per worker. Output JSON keeps
both successful operations and elapsed nanoseconds for every trial.

| Case | One attempt | Success |
| --- | --- | --- |
| Bounded counter | Relaxed load, upper-bound check and one strong relaxed CAS | Increment committed |
| Ready set | Set the worker's bit with release fetch-or, then acquire exchange with zero | One notification consumed, counted across all drains |
| Slot pool | Relaxed load, one strong acquire CAS clearing the lowest free bit, release fetch-or on success | Acquired and returned one slot |
| Mailbox | Strong release CAS into an empty slot, then acquire exchange with zero | Message published |

For the counter and slot pool, a failed CAS ends that attempt. Every
mailbox attempt performs a receive, including after a failed send. Each
successful send publishes the same zero payload. We check that the combined
number received equals the combined number sent. The package tests check
distinct payloads and exclusive claims. These tests use no backoff or hidden
retries.
Counter totals must match the final state. A worker cannot signal twice
without a drain, so total drained bits must equal attempts. Empty pools and
duplicate returns fail the run. The separate package tests check all slot
indices. The references implement the same protocols with Rust and C++
standard atomics. Their results describe these protocols only. Queue,
deque and map library comparisons need separate workloads.

## SPSC comparison

`run_spsc.py` adds five capacities with one dedicated producer and one
dedicated consumer per queue. The Cinch endpoints run in scoped tasks.
The references run in native threads. All three send the same increasing
sequence of U64 values and check FIFO order inside the measured interval.
The final empty check runs after the join. Full and empty attempts retry
immediately. A transfer counts one delivered word. Wall time starts when
both roles arrive and ends when the last finishes.

The comparison uses [rtrb 0.3.6](https://crates.io/crates/rtrb/0.3.6)
and [Rigtorp SPSCQueue v2.0.1](https://github.com/rigtorp/SPSCQueue/tree/cd49c7cb430fbb298d981c1793c0d46348c4c9d5).
Supply unpacked sources. The runner records source and binary hashes,
uses Rust's default std feature and requires a C++20 compiler.

```sh
python3 benchmarks/lock-free/run_spsc.py build/bootstrap/stage3 /tmp/spsc-results \
    --rtrb /path/to/rtrb-0.3.6 --rigtorp /path/to/SPSCQueue/include
```

Usable capacities are 1, 8, 64, 1024 and 4096 words. Each language gets
one warmup and 21 measured trials per capacity in randomized blocks.
The managed Cinch implementation reads both cursors each attempt. The
reference implementations can cache the peer's cursor and use contiguous
payload storage. These are implementation differences included in the
measurement. The runner does not control CPU affinity.

## Concurrent word maps

`run_map.py` compares the fixed-capacity Cinch word map against
[DashMap 6.1.0](https://crates.io/crates/dashmap/6.1.0) and
[parallel-hashmap 2.0.0](https://github.com/greg7mdp/parallel-hashmap/tree/v2.0.0).
Both reference maps use 16 synchronized shards. C++ uses the mutex-enabled
`parallel_flat_hash_map_m` alias. The Rust dependencies are locked in
`map/Cargo.lock`. Supply the C++ source directory containing
`parallel_hashmap/phmap.h`.

```sh
python3 benchmarks/lock-free/run_map.py build/bootstrap/stage3 /tmp/map-results \
    --phmap /path/to/parallel-hashmap-2.0.0
```

All three request space for 2,048 entries and preload 1,024 U32 keys
with their own values. Each worker cycles through those keys from a
different offset, replacing one in sixteen values and reading the rest.
The writer for a key toggles bit 10 each visit and checks the exact
previous value. A reader checks the key and accepts either generation.
Workers write disjoint key sets and can read each other's writes. The
five sharing regimes, clock boundaries and sample counts match the word
tests. Keys have distinct start buckets in the Cinch implementation.
This workload excludes collisions in that table, growth, deletion and
simultaneous writes to one key. The reference maps support a broader
domain and use different hashing and locking policies.

Add `--radix` to the map command and use a new output directory to run
the same five workloads on the Cinch radix map. Only the import changes.
The directory has 1,024 entries. Sixteen of the 32 available pages are
used. DashMap and parallel-hashmap serve as general concurrent map
controls with the same keys and updates. Neither is a radix trie.

## Immutable snapshots

`run_snapshot.py` compares the Cinch version pool with
[arc-swap 1.7.1](https://crates.io/crates/arc-swap/1.7.1) and C++20
`std::atomic<std::shared_ptr<const Snapshot>>`. The latter need not be
lock-free. The Rust crate is locked in `snapshot/Cargo.lock`.

```sh
python3 benchmarks/lock-free/run_snapshot.py build/bootstrap/stage3 /tmp/snapshot-results
```

One, two or four readers run alone. One or three readers also run with
one writer. Each worker performs 100,000 successful operations. The
writer alternates between two prebuilt eight-word values. Every read
checks all words against the possible versions. The final version is
checked after joining. Throughput counts reads and publications together.
Cinch retries failed attempts and uses six versions. It copies into the
store on publication and out on read. Rust and C++ can publish a shared
immutable allocation and read through a protected reference. The cost
of those different lifetime strategies is included.

## Short queues, stacks and stealing

`run_deque.py` adds 20 cases. The default 120,000 tickets are divided
among the workers, with each transfer counting one push and one removal.
Each worker retries unsuccessful attempts immediately. Transfer counts
are fixed per worker and the sum of removed tickets must match the sum of
the integers from 1 through the total. The checksum cannot detect every
combination of lost and duplicated messages. The package tests check exact
membership in a smaller four-way race.

| Workload | Five regimes | Rust | C++ |
| --- | --- | --- | --- |
| FIFO | One worker fills and drains batches of 1, 2, 4, 8 or 12, checking each item | Crossbeam ArrayQueue | Rigtorp MPMCQueue |
| MPMC | 1P/2C, 2P/1C, 1P/3C, 2P/2C and 3P/1C, capacity 8 | Crossbeam ArrayQueue | Rigtorp MPMCQueue |
| Stack | Push then pop, shared with 1, 2 or 4 workers and private with 2 or 4 | lockfree Stack | Boost.Lockfree stack |
| Stealing | Owner pushes, 1/2/3 thieves take all or 1/2 thieves take half and owner pops half | Crossbeam LIFO worker | Taskflow BoundedTaskQueue |

Each worker has at most one outstanding stack push. The Rust stack uses
dynamic nodes. Boost and Cinch have space for eight. The stealing cases
limit the queue to eight tasks. The Crossbeam owner checks length before
pushing into its growable deque. Taskflow uses pointers into one allocation
as word-sized tickets. Mixed owners attempt a pop on a failed push or
after each even ticket while they have remaining quota. After pushing,
they finish any remaining local pops. Retry counts and the distribution
of latency across workers can differ. The measurements do not establish
a library's progress guarantees.

The Rust dependencies are locked in `deque/Cargo.lock`. Supply the include
roots for [Rigtorp MPMCQueue v1.0](https://github.com/rigtorp/MPMCQueue/tree/v1.0),
[Boost 1.83](https://www.boost.org/releases/1.83.0/) and
[Taskflow v3.10.0](https://github.com/taskflow/taskflow/tree/v3.10.0).

```sh
python3 benchmarks/lock-free/run_deque.py build/bootstrap/stage3 /tmp/deque-results \
    --rigtorp /path/to/MPMCQueue/include --boost /path/to/boost/include \
    --taskflow /path/to/taskflow
```

## Coverage

Together the drivers cover 60 workloads in 12 families. The cases are
a reconstruction from the family descriptions. No original matrix or
recovered source was available to establish an exact match.

## Provider profiles

The benchmark and package test runners request `--release` for both
`--emit-object` providers and `--emit-ir` clients. The
[default-provider samples](default-provider-samples.json) preserve a
separate control run from `79892b2fd`, which used the default compilation
strategy for the providers and release clients. Each JSON group records
the actual counts, tool artifacts and language samples by trial. Word
samples include the number of successes and elapsed nanoseconds. Other
groups record elapsed nanoseconds. Pair languages only within each case
and run. The two profile runs were sequential and can differ in VM load.
