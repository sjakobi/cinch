# Managed lock-free coordination

`lock-free/word` uses managed 64-bit atomic cells. Operations on an existing
cell use a bounded number of hardware atomics. The progress guarantee depends
on lock-free 64-bit operations on the target and excludes allocation, task
scheduling and memory reclamation.

An `Applied` result linearizes at its compare-and-swap. `AtLimit` describes
the initial load. `Contended` reports a failed strong compare-and-swap, so a
caller can back off, check cancellation or retry. No operation waits for a
specific thread to run.

* A counter ranges from zero through its inclusive limit. Updates return the
  previous count and use relaxed ordering. The count alone cannot publish data.
* A ready set coalesces repeated signals for each of 64 indices. One consumer
  may claim the lowest pending index or drain the whole mask. The release
  signal and acquire claim publish writes preceding the signal.
* A slot pool offers up to 64 exclusive indices, with release and acquire
  ordering on handoff. Release an index once, after its last use. The pool
  cannot detect a stale release after the same index has been acquired again.
  It manages availability only. The caller chooses storage for the slots.
* A single-slot mailbox carries the full U32 range. A successful send
  publishes a message with release ordering. A receive exchanges the slot
  with empty using acquire ordering. Sending into a full slot returns false,
  and receiving from an empty slot returns `None`. Neither operation waits.

The tests cover boundary values, two competing senders and receivers, and
a four-task race. The race
checks a full notification mask, the number of successful slot claims and
the sum of successful counter increments. The attempt budget follows from
the finite number of successful state changes in each phase.

## Single-producer, single-consumer ring

`lock-free/spsc` provides a managed bounded FIFO of U64 values. Pass a
nonzero U32 capacity to `ring`. Give the producer endpoint to one task and
the consumer endpoint to another. The API distinguishes those roles but
cannot enforce exclusive access to a copied endpoint. Concurrent use of
the same endpoint violates the queue contract. Transfer an endpoint to
another task only after synchronizing with its previous owner.

`offer` returns false on full. `poll` returns None on empty. Neither spins.
Each side owns its cursor and acquires the peer's cursor before accessing
the payload. The producer's release store publishes the pending word, and
the consumer's release store makes the slot reusable. A spare slot keeps
full and empty distinct at every wrap, including capacity one.

The array holds independently allocated managed atomic cells. This costs
one allocation per slot at construction and an extra indirection on access.
There is no cache-line separation guarantee for cursor allocations. The
boundary test covers zero capacity, one slot, overwrite rejection, repeated
wraparound and the full U64 payload range. The two-task benchmark checks
FIFO order for every message.

## Concurrent word map

`lock-free/word-map` maps U32 keys other than the maximum U32 to any U32
value. Choose a fixed capacity with `empty`. The table cannot grow or
delete keys. It uses the key modulo capacity and linear probing, so
clustered residues and high load factors can result in long scans.
`insert` reports `Added`, `Replaced old`, `Full` or `InvalidKey`. A full
table still accepts replacements. `lookup` returns None on a miss.

Each occupied slot holds a nonzero key tag and its payload in one managed
atomic word. An acquire load observes a snapshot of both parts. The first
release CAS on an empty slot publishes the pair. A losing writer examines
the winner's key before moving on. Keys never change, so subsequent
replacements can exchange the whole word and return the displaced value
without a retry loop. Every operation probes at most the table capacity.
A miss linearizes at the first empty slot or the last probe of a full
table. Insertion and replacement linearize at their successful RMW.

## Bounded read-copy-update snapshots

`lock-free/snapshot` stores a fixed-width array of U64 words in a pool of
two or more versions. The initial value determines the width. A read
returns a fresh immutable copy. Clients never hold a pin after the call.
Publication replaces the whole snapshot and supports multiple writers.
It does not check the previous value. Use it for independent replacements,
not a read-modify-write sequence.

The current slot owns one reference. A writer scans once, reserving a
zero-count slot with a strong CAS, fills it and exchanges the current
index. That exchange publishes the new slot and transfers the writer's
reference to it. The writer then drops the old publication reference.
Readers pin a nonzero reference count with a strong CAS and recheck
the current index before copying. A delayed reader may have pinned a
newer version at the same index. The validation load is its linearization
point, and its pin prevents further reuse until the copy completes.
The index and counts use sequential consistency. The payload uses relaxed
accesses ordered by publication and pinning.

`try-publish` reports `WrongWidth` for an invalid payload and `Busy` if
it cannot reserve a slot in one scan. `try-read` returns None if pinning
or validation fails. Attempts are bounded. A stalled participant can
occupy a version, and a small pool can prevent other writers from
publishing until a version becomes available. Do not assume a retry loop
will always complete. Each attempt costs up to a pool scan plus work
linear in the snapshot width. Storage costs one managed cell per payload
word per version, plus the reference counts and current index.

The test races two writers with two readers in a two-slot store, checks
that no mixed version is observed, then publishes another hundred times
after all readers leave to detect stranded pins.

## Short queues, stacks and stealing

`lock-free/deque` provides a bounded MPMC deque for 1 to 15 U64 values.
Push adds to the newest end, pop claims the newest item, and steal
claims the oldest. Use push and steal for FIFO order, or push and pop for
a stack. Owner and thief roles are optional. Any task can use either end.

Each item resides in one of 15 managed atomic cells. The order word stores
a sequence of nonzero four-bit cell IDs. A push acquires a free slot,
writes its payload and publishes the ID by release CAS. A losing writer
immediately returns its reservation. An acquire CAS removes an ID before
the winner reads the cell. Even if the same sequence of IDs appears
again, the winner takes the current payload. No speculative payload is
carried across the CAS. All changes to the order word are RMWs, preserving
the release sequence. Returning the slot only after reading prevents a
writer from overwriting an in-flight value.

`AtLimit` describes a full or empty queue at the initial load.
`Contended` means a CAS failed or all physical slots were in use.
Neither operation spins. Tasks paused during a transfer hold a slot.
For up to four concurrent participants choose capacity at most 12 to
leave three spare slots for other tasks. At capacity 15 an empty logical
position does not guarantee a physical slot is free. The algorithm is
designed for small queues and does not scale to arbitrary depths.

## Sparse radix map

`lock-free/radix` indexes 16-bit keys (passed as U32) and holds any U32
value. Its 1,024 directory entries use the high ten bits of the key.
Each published page covers 64 keys selected by the low six bits. The
argument to `empty` is a payload word budget. It is rounded down to
whole pages and capped at 4,096 words, so at most 64 distinct prefixes
can be installed. The directory takes another 1,024 managed cells when
the budget permits at least one page.

The first insert for a prefix claims an unused zeroed page from a slot
pool. A release CAS publishes its index. A losing writer returns the
unused page and acquires the winner's index. No operation changes the
directory entry once installed. All keys in an installed page remain
usable even if the pool is exhausted. Reads linearize at the absent
directory entry or the acquired value. Writes and removals exchange a
single word. `remove` clears the key without retiring the page.

`Unavailable` can indicate temporary contention during page installation
or permanent exhaustion. A key over 65,535 returns `InvalidKey` on
insertion and None on lookup or removal.

## Testing

From the repository root on Linux, run

```sh
python3 benchmarks/lock-free/check.py build/bootstrap/stage3 --repeats 8
```

This compiles the modules separately, removes their temporary sources,
and compiles each package test against the resulting provider. It checks
the exit status and leak diagnostics with one and four scheduler threads.
