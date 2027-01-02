#!/usr/bin/env python3
"""Measure full-buffer edits and cold/warm dot completion over stdio.

Run from the repo root, for example
    python3 tooling/bench_compiler_lsp.py --baseline /path/to/old/cinch --lines 4000

Both compilers use the same Stage 3 base interfaces and cursor positions.
An edit includes waiting for diagnostics. Each completion includes JSON-RPC
transport. Keep allocation statistics separate from timing comparisons.
"""

import argparse
import csv
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time


def send(server, method, params, request_id=None):
    message = dict(jsonrpc="2.0", method=method, params=params)
    if request_id is not None:
        message["id"] = request_id
    body = json.dumps(message, separators=(",", ":")).encode()
    server.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    server.stdin.flush()


def receive(server):
    headers = {}
    while True:
        line = server.stdout.readline()
        if not line:
            raise RuntimeError("LSP closed stdout before responding")
        if not line.strip():
            break
        name, value = line.split(b":", 1)
        headers[name.lower()] = value.strip()
    message = json.loads(server.stdout.read(int(headers[b"content-length"])))
    if "error" in message:
        raise RuntimeError(message["error"])
    return message


def run(server, name, trial, args, writer):
    doc = {"uri": "file:///Main.cinch"}
    send(server, "initialize", {}, 1)
    if receive(server).get("id") != 1:
        raise RuntimeError("missing initialization response")
    send(server, "initialized", {})
    prefix = ["shape Person = { person: Int }", "shape Pet = { pet: String }"]
    prefix.extend(["-- some text here"] * args.lines)
    for i in range(args.edits):
        receiver = "Pet" if i % 2 else "Person"
        lines = prefix + [f"read-name: {receiver} -> Int", "read-name receiver = receiver."]
        text = "\n".join(lines) + "\n"
        document = dict(doc, version=i + 1)
        start = time.perf_counter_ns()
        if i == 0:
            send(server, "textDocument/didOpen",
                 {"textDocument": dict(document, languageId="cinch", text=text)})
        else:
            send(server, "textDocument/didChange",
                 {"textDocument": document, "contentChanges": [{"text": text}]})
        if receive(server).get("method") != "textDocument/publishDiagnostics":
            raise RuntimeError("missing diagnostics notification")
        edit = time.perf_counter_ns() - start
        position = {"line": len(lines) - 1, "character": len(lines[-1])}
        times = []
        for j in range(args.samples + 1):
            request_id = 2 + i * (args.samples + 1) + j
            start = time.perf_counter_ns()
            send(server, "textDocument/completion",
                 {"textDocument": doc, "position": position}, request_id)
            response = receive(server)
            times.append(time.perf_counter_ns() - start)
            labels = [item["label"] for item in response["result"]["items"]]
            if response["id"] != request_id or labels != [receiver.lower()]:
                raise RuntimeError(f"unexpected completion for {receiver}: {labels}")
        writer.writerow([name, trial, len(lines), i + 1, edit, times[0], int(statistics.median(times[1:]))])
    send(server, "shutdown", {}, 0)
    if receive(server).get("id") != 0:
        raise RuntimeError("missing shutdown response")
    send(server, "exit", {})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", type=Path, default=Path("build/bootstrap/stage3"))
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--rounds", type=int, default=1, help="fresh sessions, alternating order")
    parser.add_argument("--lines", type=int, default=4000, help="padding before the signature")
    parser.add_argument("--edits", type=int, default=5, help="versions including didOpen")
    parser.add_argument("--samples", type=int, default=12, help="warm requests per version")
    parser.add_argument("--alloc-stats", action="store_true")
    args = parser.parse_args()
    if args.lines < 0 or min(args.rounds, args.edits, args.samples) < 1:
        parser.error("use nonnegative padding and positive round, edit and sample counts")
    env = dict(os.environ, CINCH_THREADS="1", CINCH_HEAP_LIMIT="2G", CINCH_LEAK_CHECK="1")
    if args.alloc_stats:
        env["CINCH_ALLOC_STATS"] = "1"
    writer = csv.writer(sys.stdout)
    writer.writerow(["compiler", "round", "lines", "version", "edit_ns", "first_ns", "warm_median_ns"])
    compilers = [("current", args.stage / "cinch")]
    if args.baseline:
        compilers.insert(0, ("baseline", args.baseline))
    for trial in range(1, args.rounds + 1):
        for name, binary in compilers:
            if args.alloc_stats:
                print(f"{name} round {trial}", file=sys.stderr)
            command = [binary.resolve(), "lsp", "--interfaces", (args.stage / "base.cpk").resolve()]
            with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env) as server:
                try:
                    run(server, name, trial, args, writer)
                    server.stdin.close()
                    if server.wait(timeout=30):
                        raise RuntimeError(f"{name} exited with status {server.returncode}")
                finally:
                    if server.poll() is None:
                        server.kill()
        compilers.reverse()


if __name__ == "__main__":
    main()
