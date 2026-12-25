# cinch/web

Build a request handler, render HTML and exercise it with an in-process HTTP or channel simulation. The [todo example](examples/todo-live.cinch) combines routes, resource callbacks, HTML and a live session. The [capacity example](examples/scale2-m.cinch) estimates memory for a proposed configuration and runs a small channel workload.

## A route

```cinch
import web

app: WebApp
app =
  let ping = dir-provide (dir-get <&> dir-path-exact "/ping")
        (\_ -> dir-complete-text 200 "pong") in
  web-app-with-route ping web-app-empty
```

Pass a request to `web-app-handle-ctx` or pass HTTP/1 bytes to `web-server-handle-http1-bytes`. The latter uses the standard library parser and requires the `MVar` effect. The app supplies request processing. Your host supplies sockets, TLS, timeouts, admission limits and connection teardown.

## HTML and live views

```cinch
import web/html as Html
import syntax web/html as html

greeting: String -> Html/HtmlNode
greeting name = html!{<p>Hello, #{name}</p>}
```

Use the ordinary import for the helpers named by the grammar and the syntax import for the template. The HTML renderer escapes interpolated text. Reserve raw markup for trusted content. To render a live view, import `web/live/template as Live` and `syntax web/live/template as live`. The [template tests](tests/test-web.cinch) exercise conditional and repeated elements, event attributes, escaping and diffs.

## Where to start

| Task | Module |
| --- | --- |
| Construct requests and responses | [web/types](src/web/types.cinch) |
| Parse parameters and combine routes | [web/codec](src/web/codec.cinch), [web/directive](src/web/directive.cinch) |
| Describe endpoints, generate links or produce OpenAPI data | [web/api](src/web/api.cinch) |
| Apply HTTP resource callbacks | [web/resource/machine](src/web/resource/machine.cinch) |
| Mount and update a session | [web/live/view](src/web/live/view.cinch) |
| Manage channel actors, subscriptions and presence | [web/channel/runtime](src/web/channel/runtime.cinch), [web/channel/pub-sub](src/web/channel/pub-sub.cinch), [web/channel/presence](src/web/channel/presence.cinch) |
| Calculate capacity or simulate an exchange | [web/scale](src/web/scale.cinch), [web/sim](src/web/sim.cinch) |

The [browser client](client/cinch-live.js) consumes live updates. Application code must decide which origins and users may connect, validate session credentials and enforce authorization on each action. The WebSocket response helper only prepares the handshake response.

## Verification

Run from the repository root with the Cinch build prerequisites available.

```sh
cargo test --locked --manifest-path seed/Cargo.toml --test web_framework --test web_formal_proofs --test syntax_islands
```

The [design notes](../../design/web-framework.md) describe what the proofs cover and where their guarantees end.
