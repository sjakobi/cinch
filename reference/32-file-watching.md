# File watching and reload-on-save

Re-running compiler commands by hand on every edit slows down feedback, while naive timestamp polling either misses rapid editor saves or triggers redundant rebuilds. Cinch builds a zero-dependency, Watchman-class file watcher directly into the runtime (`cinchruntime`) so terminal builds, resident compiler servers, and user programs share one reliable filesystem stream. This subsystem powers the `cinch watch` CLI commands, the self-hosted compiler's resident `--serve-stream` loop, and the standard library's `effect/watch` module.

# Architecture and guarantees

Rather than polling modification times or relying on raw OS callbacks that drop events under load, Cinch's watcher enforces nine invariants across platforms:

| Guarantee | Mechanism |
| --- | --- |
| **Zero-polling kernel delivery** | Raw Linux `inotify_init1` + `ppoll` (`x86_64`, `aarch64`, `x86`) and macOS `kqueue` `EVFILT_VNODE` (`O_EVTONLY`), with a portable recrawl fallback on WASI and unsupported targets. |
| **Monotonic logical clocks** | Each settled batch advances a per-root clock `c:<instance>:<tick>`. Consumers issue `since` queries so edits arriving mid-build are never lost. |
| **Overflow & restart recovery** | When the kernel queue overflows (`IN_Q_OVERFLOW`) or a clock belongs to a prior process, the watcher runs a full recrawl diff and sets `is_fresh_instance = true`. |
| **Cookie synchronization barriers** | `watch/sync` (and `--sync-ms`) writes and unlinks a hidden `.cinch-watch-cookie-<pid>-<seq>` file in the root and blocks until the kernel stream delivers it, proving prior writes are indexed. |
| **Settle debouncing** | Rapid multi-step editor saves (`write tmp -> fsync -> rename -> unlink`) and `git checkout` bursts coalesce within `settle_ms` (default 30 ms, capped at `max_settle_ms = 500` ms) into one atomic batch. |
| **Content-hash deduplication** | Files up to 4 MiB are fingerprinted with FNV-1a so re-saving identical bytes (`:w`, `touch`) skips spurious rebuilds (disable with `--no-content-dedup`). |
| **Nested directory race immunity** | The watcher registers newly created or renamed directories with the kernel before crawling them so writes immediately inside `mkdir -p a/b/c` are never missed. |
| **VCS deferral (`state-enter` / `state-leave`)** | Entering a named state (such as `"git.rebase"` or `"cinch.bundle"`) pauses `watch/wait` delivery until the matching `state-leave`, flushing one coalesced batch afterward. |
| **Project config & ignores** | Automatically respects `.watchmanconfig` (`ignore_dirs`, `settle`), `.cinchwatchignore` (line-based globs and directories), and built-in VCS/editor ignores (`.git`, `.jj`, `target`, `node_modules`, `*.swp`, `*~`, `.#*`). |

# Compiler reload-on-save (`-w`/`--watch` and `cinch watch`)

Pass `-w` or `--watch` to everyday commands (`cinch check -w`, `cinch build -w`, `cinch run -w`, `cinch test -w`, `cinch lint -w`) to re-run automatically whenever source files change, or invoke `cinch watch` directly for streaming queries:

```sh
# Re-typecheck on save:
cinch check -w src/main.cinch

# Rebuild a native executable (or --shared library) on save:
cinch build -w src/main.cinch -o build/app -O1

# Compile, run, and cleanly restart a long-running process on save:
cinch run -w src/server.cinch -- --port 8080

# Manage the background incremental compiler daemon:
cinch daemon start
cinch daemon status
cinch daemon stop

# Drive the self-hosted compiler's resident incremental `--serve-stream` server
# (keeps decoded contracts, item fingerprints, and unit IR cache resident in RAM):
cinch watch serve src/main.cinch --stage build/bootstrap/stage3 -o build/main.ll

# Watchman-style delta queries & JSONL streaming:
cinch watch query . --suffix cinch --sync-ms 1000 --json
cinch watch query . --suffix cinch --wait --json
```

For live-evolving services, `cinch watch build --shared` pairs with `effect/evolution` and `compiler/WrapFn` instrumentation (see [Chapter 17](17-upgrades-and-temporal-contracts.md)) to rebuild versioned shared libraries (`.so` or `.dylib`) whenever source files change on disk.

# Self-hosted resident protocol (`--serve-stream`)

Keeping parsed module contracts and unit caches warm in memory avoids cold-start overhead on every save. The self-hosted compiler's `--serve-stream` mode (`compiler/cinch/pipeline.cinch`) reads Watchman trigger lines directly:

- `changed <clock> <file1,file2,...>`: emits `{"event":"watch","revision":N,"trigger":"..."}`, short-circuits byte-identical saves to a sub-millisecond `noop` `done` event, and otherwise runs incremental `PlanBodyOnly` or `PlanFullRebuild` compilation.

# Standard library API (`effect/watch`)

Application tools, asset pipelines, and live-reload runners can embed the exact same Watchman engine directly through `effect/watch`:

```cinch
import effect/watch

-- Open a kernel watcher, read its initial clock, and wait for settled edits:
case watch/open "." watch/default-config of
  Err err -> ...
  Ok root ->
    case watch/clock root of
      Ok c0 ->
        case watch/wait root c0 (watch/filter-suffix "cinch") 5000 of
          Ok (Some batch) -> ... -- batch clock, is-fresh, JSON events
          Ok None -> ...         -- idle timeout
          Err err -> ...
      Err err -> ...
```

Key exports of `effect/watch`:

| Category | Exports |
| --- | --- |
| **Lifecycle** | `watch/open`, `watch/open-default`, `watch/close` |
| **Clocks & barriers** | `watch/clock`, `watch/sync`, `watch/recrawl` |
| **Queries** | `watch/query-since`, `watch/wait`, `watch/stats-json` |
| **VCS deferral** | `watch/state-enter`, `watch/state-leave` |
| **Filter builders** | `watch/filter-all`, `watch/filter-suffix`, `watch/filter-glob`, `watch/filter-dir` (or structured JSON specs such as `{"suffix":["cinch"],"glob":"src/**/*.cinch","files_only":true,"exclude":["**/gen/**"]}`) |

See [`examples/watch/watch-demo.cinch`](../examples/watch/watch-demo.cinch) for a complete runnable program.
