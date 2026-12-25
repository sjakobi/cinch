# Web request processing and live sessions

The [web package](../packages/web/README.md) provides pure request handling and state transitions alongside explicit operations on mutable router and channel storage. The [facade](../packages/web/src/web.cinch) exports the runtime modules. Import the model specifications separately to run their checks.

## Request path

1. [web/server](../packages/web/src/web/server.cinch) parses an HTTP/1 request using the standard library request view. The conversion copies names, values, path, query and body into a request context while the source and scratch buffers remain live.
2. [web/directive](../packages/web/src/web/directive.cinch) combines route predicates and extractions. A handler can complete a request or reject it so another branch can handle it.
3. [web/resource/machine](../packages/web/src/web/resource/machine.cinch) evaluates resource callbacks and uses the [decision kernel](../packages/web/src/web/resource/kernel.cinch) to select outcomes. The kernel carries authorization, precondition and mutation decisions in packed fields.
4. [web/api](../packages/web/src/web/api.cinch) describes endpoints as data. A compiled router is an owned resource. Call `api-destroy-router` when matching is complete. Construct links and descriptions from the same endpoint list so path captures agree.

## HTML, events and diffs

[HTML](../packages/web/src/web/html.cinch) and [live templates](../packages/web/src/web/live/template.cinch) declare their own [syntax grammars](../reference/33-syntax-islands.md). A template expands into calls to typed constructors. Literal segments, dynamic values, attributes and events remain distinguishable at rendering time.

The first live render produces a tree with static strings and dynamic slots. An update can leave the tree unchanged, replace it, update individual slots or update a repeated section. The [session layer](../packages/web/src/web/live/view.cinch) associates the tree with the mounted state. The [todo example](../packages/web/examples/todo-live.cinch) follows the initial render with add and toggle events. A production integration must supply transport and session policy. Treat the demo secrets as test inputs.

## Channels and capacity

[Channel runtime](../packages/web/src/web/channel/runtime.cinch) uses generation-checked handles and 128-byte actor slots. The channel state, queue length and thresholds drive delivery decisions. On teardown, release subscriptions and connections before destroying the shard and its pub/sub hub. [Presence](../packages/web/src/web/channel/presence.cinch) tracks replica clocks and dots to merge joins and leaves.

[Scale planning](../packages/web/src/web/scale.cinch) estimates the cost of actor storage, hub state, mesh buffers and sockets from a configuration. The two-million-connection example is a calculation. The simulation tests use much smaller workloads. Measure actual memory, queueing, traffic and file descriptor limits on the intended hosts before sizing a deployment.

## Scope of verification

The [resource](../packages/web/src/web/resource/kernel.cinch) and [channel](../packages/web/src/web/channel/kernel.cinch) kernels carry `by bv_decide` proofs about the functions that the runtime calls. The [proof tests](../seed/tests/web_formal_proofs.rs) check them, and weaken a guard in each kernel to see the check fail.

The proofs do not establish end-to-end network behavior, browser compatibility, safe deployment configuration or sustained throughput. The [runtime tests](../seed/tests/web_framework.rs) separately exercise native examples with reference-count diagnostics and leak checks enabled.
