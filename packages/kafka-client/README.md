# `kafka/client`

Pure-Cinch Apache Kafka client and `Kafka.Streams` engine built on top of `kafka/protocol`, with no Rust runtime algorithm replacements.

## Architecture

- **Core Domain** (`Kafka.Errors`, `Kafka.Common`, `Kafka.Headers`, `Kafka.Serde`, `Kafka.Topic`, `Kafka.Client.Murmur2`):
  - Structured Kafka error codes (0–120) with KIP-487 retriability & fatality classification
  - Typed `Serde a` (`bytes`, `string`, `i32`, `i64`, `u64`, `f64`, `bool`, `uuid`, `unit`) and `Topic k v`
  - Exact Apache Kafka JVM-compatible `murmur2` partitioner
- **Networking & SASL Auth** (`Kafka.Network.*`):
  - Length-prefixed `FrameParser` and unified `Transport` over TCP (`Effect.Net`), TLS 1.3 (`Effect.Tls`), and deterministic in-process `LoopbackTransport`
  - SASL `PLAIN`, `SCRAM-SHA-256`, `SCRAM-SHA-512` (RFC 5802 / RFC 7677), `OAUTHBEARER` (RFC 7628), and `AWS_MSK_IAM` (SigV4)
  - `BrokerConnection` with automatic `ApiVersions` negotiation and SASL authentication
  - Shared `BrokerPool` caches connections by advertised address and routes partition requests to leaders, group/transaction requests to coordinators, and administrative requests to the controller.
  - Classified retries use bounded native backoff, refresh stale leader/coordinator routes, and replace broken connections without changing encoded request bodies.
- **Clients** (`Kafka.Client.*`):
  - `Producer` (idempotent `InitProducerId`, Murmur2/round-robin routing, per-partition `BatchAccumulator`, all 5 compression codecs)
  - `Consumer` (`subscribe`, `assign`, `poll`, `seek`, `seek-to-beginning`, `seek-to-end`, `pause`/`resume`, `commit-sync`, `committed`)
  - `Group` (`FindCoordinator`, Classic Join/Sync/Heartbeat/Leave, KIP-848 `ConsumerGroupHeartbeat`, KIP-932 `ShareGroupHeartbeat`) and partition assignors (`Range`, `RoundRobin`, `Sticky`, `CooperativeSticky`)
  - Cooperative assignment goes through the proved `kernel/rebal-transfer`; partitions remain unassigned until their previous owners advertise revocation.
  - Sticky balancing makes joining members eligible for existing partitions; `group/rejoin-and-sync` preserves member identity and advertises only ownership remaining after local revocation.
  - Active subscriptions require a visible `group/Service` owner: real coordinator join/sync, committed-offset initialization, reset policy, heartbeat-triggered rejoin and generation-fenced commits. `consumer/assign` remains explicit manual assignment and rejects mixing with an active subscription.
  - `Kafka.Client.Group.Runtime` provides `with-group-consumer`, `run-consumer` and `run-batched-consumer`. Its structured bracket owns a dedicated heartbeat worker/socket, stops and joins it before LeaveGroup, and leaves borrowed foreground pools usable.
  - Idempotent Produce retries preserve the encoded batch and sequence; acknowledgements advance via the shared kernel. Exhausted/ambiguous failures retire the identity rather than reusing its sequence for new data.
  - Buffered batches are removed only after acknowledgement; failed flushes retain unsent data.
  - `*-from-pool` clients borrow their pool; closing one client does not close shared sockets. The owner closes the pool with `pool-close`. Existing `*-from-connection` constructors retain owning-close semantics.
  - Read-committed Fetch honors the last stable offset and aborted transaction ranges; stable OffsetFetch and transactional offset commits reject missing requested responses rather than inventing success.
  - `Transaction` installs coordinator PID/epoch into its underlying Producer, supports automatic or explicit partition routing, stages actual offsets with `TxnOffsetCommit`, and preserves unresolved EndTxn state until an acknowledged decision or a successful `txn-reinitialize` epoch barrier. Fencing is terminal.
  - Empty untouched transactions finish locally. A registration attempt is marked before sending, so a lost registration acknowledgement cannot be mistaken for an empty transaction.
  - `AdminClient` (`create-topics`, `delete-topics`, `describe-cluster`, `list-groups`, `describe-groups`, `delete-groups`)
  - `Kafka.Client.Mock.Cluster`: wire-compatible in-process mock broker with fault injection
- **Kafka Streams** (`Kafka.Streams.*`):
  - `dsl/Builder`, `KStream`, `KTable`, `dsl/GroupedStream`, `TimeWindowedKStream`
  - Stateless ops (`filter`, `filter-not`, `map`, `map-values`, `flat-map`, `flat-map-values`, `select-key`, `branch`, `merge`, `to-topic`)
  - Stateful aggregations (`count`, `reduce`, `aggregate`), tumbling/hopping windows, Stream/KTable inner/left joins, and windowed Stream/Stream inner joins
  - State stores: `KeyValueStore`, `TimestampedKvStore`, `VersionedKvStore`, `TtlKvStore`, `WindowStore`, `SessionStore`
  - Topology description + Graphviz DOT export (`topology/describe`, `topology/to-dot`)
  - `TopologyTestDriver` and live `run-streams-poll-cycle` (`Consumer` → Topology → `Producer`)
  - `driver/checkpoint`, `driver/crash`, `driver/restore`, and `driver/from-checkpoint` use the recovery counters and transitions of `kafka/client/kernel`; restore discards uncommitted local changes.
  - Checkpoints are in-process values whose durable storage is caller-owned. The live bridge retains outputs on failed delivery and retries before polling again; delivery is **at least once**, not a remote EOS transaction. Callers must restore source offsets alongside checkpoints.
  - `runtime/Streams` is the separate production ExactlyOnceV2 path. Outputs, key/value and window changelog deltas, durable task checkpoints, and actual `TxnOffsetCommit` offsets share one transaction.
  - Connected topology components and partition numbers identify isolated tasks. Input and restore readers use `read_committed`; restoration pauses source processing until broker offsets, checkpoint identity and exact changelog bounds agree.
  - Formal scope: scalar bit-vector proofs about the shipped transition kernels; `tests/test-kernels.cinch` also tries every event in every reachable state of the two Streams kernels. Remote Kafka atomicity, stable offset fetch, isolation, and sufficient changelog/tombstone retention remain explicit broker/operator assumptions.

## Usage

Add `kafka/client` to your `.cinchpkg` dependencies (transitively installs `kafka/protocol`):

```json
{
  "dependencies": [
    { "name": "kafka/client", "source": "path", "path": "../kafka-client" }
  ]
}
```

Then install and import the facade:

```sh
cinch pkg install
```

```cinch
import Kafka
```

### Managed and manual consumers

Manual polling does not mean manual group coordination. Before entering an owned
service scope, call `prepare-group-pools raw-pool connection-config` to obtain
`(prepared-foreground, heartbeat-plan)`. Preparation resolves the bootstrap and
advertised broker names and authenticates the actual cluster ID. The opaque plan
contains immutable numeric routes and configuration, never a borrowed socket,
mutable pool, or resolver closure.

Call `consumer/subscribe service consumer topics` inside
`with-group-service prepared-foreground heartbeat-plan interval-ms body`, or use
`with-group-consumer prepared-foreground heartbeat-plan group-config body`.
The worker opens its own pool and verifies its actual cluster ID before the
foreground callback starts. A manual bracket invokes its affine body once.
No task or socket is detached; no resolver runs inside the worker or teardown.

`run-consumer raw-pool connection-config group-config handler` invokes one
record handler at a time; `run-batched-consumer` invokes one handler per batch.
The default runners automatically stop the old service, resolve newly discovered
broker or coordinator names outside its scope, verify the original cluster ID,
release any retained old membership, and join again from broker-committed
offsets. `prepare-group-pools-for` additionally accepts explicit `(host, port)`
routes from a `ResolutionRequired` error. A manual bracket surfaces that
structured error rather than replaying arbitrary callback IO.

Custom `*-with-error-handler` variants append a
`errors/Error -> Result errors/Error Bool` callback. Handler-origin errors never
become automatic infrastructure retries merely because they use the same error
constructor. All handlers and hooks run on the foreground task. Managed polling
and callback operations carry `Async`, `IO`, `Mut`, `Cancel`, `MVar` and `Diverge`.

`config/Sync` commits only successfully acknowledged record prefixes.
`config/Async` queues actual generation-tagged OffsetCommit work in the owned
service; errors are surfaced and shutdown drains still-valid queued work before
leaving. `config/Manual` commits only through explicit `commit`, unless
`enable-auto-commit` enables its acknowledgement-only foreground timer.
`max-poll-records` leaves an unreturned Fetch tail available to later polls.

Failed records are never acknowledged. Unlike the source Haskell `SkipRecord`,
which counts a failed record as delivered, this port pauses and rewinds its
partition while continuing other partitions. A continuing failed batch rewinds
the entire batch. This prevents a later success from committing past a failure.
Rebalances discard old-generation acknowledgements; lost membership never gets
a pre-rejoin commit permit. Hooks run in the foreground, and cooperative rejoin
advertises only partitions still owned after revocation.

Explicit manual assignment uses `consumer/assign consumer partitions` and
returns a checked `Result`; no heartbeat service is needed. Closing a client
created with `*-from-pool` never closes the shared pool. The owner must close it
after its service has stopped.

The default TCP and TLS paths use one absolute monotonic request deadline across
connection attempts, authentication, partial frames, TLS records, routing
refresh and retries. Numeric connections retain the original hostname for SNI
and certificate verification. Cancellation interrupts socket waits. Arbitrary
user callbacks and custom loopback transports remain cooperatively cancellable,
not preemptible.

`close-timeout-ms` fixes one absolute cleanup budget, shared by the heartbeat
worker, acknowledged-offset drain, EOS transaction cleanup and LeaveGroup.
`service-close-deadline` latches that budget before foreground cleanup starts;
`consumer/with-deadline` creates a same-state, same-pool task-local view.
Suspending commit authorization for a rejoin retains the last remote membership
until cleanup releases it. Owners that must leave before their bracket exits use
`service-leave-now`: it stops and joins the actual I/O worker, drains
unacknowledged queued commits, and performs the bounded Leave. Only confirmation
(or broker error 25) clears the retained identity. This completes the service;
the borrowed foreground pool remains usable, and the bracket does not repeat a
confirmed Leave. Worker cancellation returns only the unchanged subscription's
unacknowledged commit tail for the foreground drain, never an obsolete epoch.
Cleanup can finish bounded wire work after cancellation without globally masking
cancellation. Failed LeaveGroup during route recovery retains the actual group
and member IDs in the structured resolution error; only an authoritative
unknown-member response counts as already released. DNS preparation happens
outside the controlled service lifetime and is not a bounded resolver API.

Remote broker generation fencing, durable offsets and transaction atomicity
remain external assumptions, not consequences of the kernel proofs.

## Transactional Streams

Use `eos-streams-config application-id` (100ms default commit interval) with
`with-streams-eos config builder prepared-foreground prepared-plan unique-process-instance-id body`.
The affine body executes once in one visible structured runtime lifetime. Prepare
numeric routes outside the service scope; the worker independently owns its
connections. A typed `ResolutionRequired` is surfaced only after bounded cleanup,
never by replaying the body. The foreground pool is borrowed: call `pool-close`
only after the bracket and other clients end.
`with-streams-eos-configured` takes source/restore consumer configurations and a
transaction configuration, constructing every client from that same foreground
pool. Auto-commit is rejected. The source group must equal `application.id`;
the restore reader is group-less. Do not share a runtime between processing owners.

`run-streams-eos config builder raw-pool connection-config unique-process-instance-id`
owns the default pure-graph join/cycle/commit loop. Infrastructure route changes
stop the old scope, accumulate required hosts (including coordinator-only hosts),
pin actual cluster identity, finish retained Leave receipts and reinitialize the
transaction before restoring broker truth. Processor failures are terminal; no
arbitrary startup or application IO callback is replayed. `close-timeout-ms` is
one absolute budget shared by foreground cleanup, worker close, drain and Leave.

`runtime/eos-join runtime restore-timeout-ms` performs the actual broker join/sync
and restores its assignment. Its topology-bound cooperative assigner moves entire
connected-source/partition tasks, never independent halves of a joined task.
The heartbeat worker remains active while the foreground restores or processes.
`runtime/eos-cycle` handles real rejoin/lost events before polling input and
commits at the configured interval; `runtime/eos-commit` forces a commit.
`runtime/eos-await-heartbeat` and `runtime/eos-await-event` observe actual worker
notifications without sleeps. Sink records use the producer's Murmur2/round-robin
routing, while changelogs and checkpoints use task partitions.
Internal topics are created with broker-default replication and compaction-only
cleanup, then their real partition counts and `DescribeConfigs` policy are
validated. Co-partitioned sources must have equal partition counts.

Checkpoint records bind actual broker cluster, application, canonical topology,
task, partition and store identity. They contain acknowledged store-log boundaries and processed
source offsets, not an assumed atomic local filesystem snapshot. An abort drops
local state, resolves the producer through `InitProducerId`, fetches stable broker
offsets, and replays committed changelogs. A lost `EndTxn` ACK therefore restores
the broker's committed outcome instead of blindly rewinding an obsolete local
checkpoint. Missing, foreign, malformed or inconsistent checkpoints fail loudly
and keep input paused. Source-backed tables replay only through committed input
offsets, including tombstones.

`runtime/eos-before-rejoin`/`runtime/eos-revoke` force the old generation's commit
before releasing ownership. A normal rejoin event permits that exact retained
generation; illegal-generation, lost and failed events never do. `runtime/eos-lost`
resolves without committing lost ownership and requires a new assignment. Rejoin
reuses the known member ID, including after illegal generation. Only a real
unknown-member response permits a fresh Join and resets the old generation guard.
Fencing is terminal. After cancellation or interrupted commit, use
`runtime/eos-recover` before processing again, or start a fresh instance and
restore from broker truth. Closing joins the actual service I/O worker before
draining acknowledgements and leaving; no detached heartbeat task survives.

Only the application should write its internal topics. Operators must preserve
source-table history and allow restores to finish within tombstone retention.
These are environment conditions, not proofs of the remote broker. The
`TopologyTestDriver` and at-least-once bridge retain their nontransactional APIs.

## Testing

```sh
cinch pkg install
cp tests/TestClient.cinch ./TestClient.cinch
cinch run ./TestClient.cinch
rm -f ./TestClient.cinch
```

The compiler checkout runs the shipped native suite, real TCP managed-service
acceptance, and the kernel proofs with:

```sh
cd seed
cargo test -j 2 --test kafka_client_runtime --test kafka_managed_consumer --test kafka_formal_proofs --test kafka_streams_eos
```

Focused `net_deadline` and `tls_deadline` targets exercise the actual clock ABI,
stalled and partial TCP traffic, cancellation and socket cleanup. Managed-service
tests use the authoritative Mock on one broker actor; bridge threads only route
encoded frames, and synchronization uses receipts or barriers rather than
guessed sleeps.

`CINCH_KAFKA_MANAGED_SCENARIOS` selects comma-separated managed scenarios for a
focused rerun, for example `async-close-drain,async-early-drain`. Unset it for
the complete acceptance run; unknown or empty selections fail rather than skip.

The native `TestRouting` entry exercises two independently addressed wire endpoints:
partition sharding, leader movement, coordinator movement, immutable retries,
connection replacement, and shared-pool close ownership. This is an executable
client/environment contract test, not evidence about a remote Kafka deployment.

Source-only project checks and native fixtures can explicitly select a release
seed with `CINCH_TEST_RELEASE_SEED`. Executable builds also require an explicit
`CINCH_TEST_RUNTIME_ARCHIVE`; they never borrow the compiler's checkout default.
This selector refuses staged selectors and unrepresented profiles or options.
It is not Stage 3 evidence: staged acceptance still selects the admitted compiler,
interfaces and objects through the existing native test runner.

The EOS target builds a native Cinch Mock broker and client. Its Rust TCP/pipe
bridge forwards opaque frames only; transaction, offset, isolation, fault and
config semantics run in `Kafka.Client.Mock.Cluster`. It covers failed commit
stages, commit-before-ACK-loss, fresh-instance restore, background group events,
task isolation, tombstones and malformed/foreign state. Default-loop cases
exercise actual advertised-host re-preparation and cancellation; an affine
body's error must not cause callback replay. A separate partial-EndTxn-response
case requires peer socket closure while the client remains alive, then checks
fresh broker-truth restoration. `tests/test-kernels.cinch` tries every event in
every state of the shipped EOS controller.
