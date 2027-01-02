#!/usr/bin/env python3
"""Compare Stage 3 table accesses. The default retains the original combined workload.

python3 tooling/bench_relational_probes.py build/modules/cinch --matrix --sizes 16 128
"""
import argparse
import json
import os
from pathlib import Path
import re
import statistics
import struct
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
MODULES = ["prim/rel", "data/query", "data/table", "data/finite", "meta/ast", "meta/compiler", "meta/derive", "meta/derive/eq"]
STRATEGIES = ("first-scan", "first-all", "first-fused", "member-scan", "member-index")
PATTERNS = ("uniform", "miss", "hot", "collide")


def source_text(body):
    return "".join(f"-- source: prelude/{m}.cinch\n"
                   + (ROOT / f"packages/stdlib/{m}.cinch").read_text() + "\n"
                   for m in MODULES) + "-- source: Main.cinch\n" + body


def run(cmd, **kwargs):
    """wait4 attributes CPU and high water mark to this process alone."""
    start = time.monotonic_ns()
    with subprocess.Popen(cmd, **kwargs) as child:
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            raise subprocess.CalledProcessError(child.returncode, cmd)
    return dict(ms=(time.monotonic_ns() - start) / 1e6,
                cpu_ms=1000 * (usage.ru_utime + usage.ru_stime),
                rss_bytes=usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024))


def emit(compiler, base, work, body):
    source, ir = work / "Main.cinch", work / "out.ll"
    source.write_text(source_text(body))
    try:
        metrics = run([compiler, "--emit-ir-only", "--interfaces", base / "base.cpk",
                       "--objects", base / "base-objects.json", source, ir])
    except subprocess.CalledProcessError:
        diagnostic = Path(str(ir) + ".diagnostics")
        if diagnostic.exists():
            print(diagnostic.read_text(), file=sys.stderr)
        raise
    return ir, metrics


def bucket(key, mask):
    # The low bits of the same eight-byte FNV-1a hash used by csr-hash-int.
    h = 14695981039346656037
    for byte in key.to_bytes(8, "little"):
        h = (h ^ byte) * 1099511628211 & ((1 << 64) - 1)
    return (h or 1) & mask


def reference_index(keys):
    """Independent, insertion-ordered model of the XIDT bytes for integer keys."""
    capacity = 1 << max(2, (2 * len(keys) - 1).bit_length())
    mask = capacity - 1
    groups = {}
    for row, key in enumerate(keys):
        groups.setdefault(bucket(key, (1 << 64) - 1), []).append(row)
    slots = [None] * capacity
    ids = []
    for key_hash, rows in groups.items():
        slot = key_hash & mask
        while slots[slot] is not None:
            slot = (slot + 1) & mask
        slots[slot] = (key_hash, len(ids), len(rows))
        ids.extend(rows)
    return (struct.pack("<4sIII", b"XIDT", mask, capacity, len(ids))
            + b"".join(struct.pack("<QII", *(entry or (0, 0, 0))) for entry in slots)
            + struct.pack(f"<{len(ids)}I", *ids))


def workload_keys(size, pattern):
    if pattern == "collide":
        # All rows start probing in one bucket. Alternate last hit and deep miss.
        mask = (1 << max(2, (2 * size - 1).bit_length())) - 1
        keys = []
        n = 0
        while len(keys) <= size:
            if bucket(n, mask) == 0:
                keys.append(n)
            n += 1
        return keys
    return list(range(size + 1))


def workload(size, pattern, strategy, queries):
    keys = workload_keys(size, pattern)
    miss = keys.pop()
    if pattern == "collide":
        expr = f"if nat/rem n 2 == 0 then {keys[-1]} else {miss}"
        hits = queries // 2
    elif pattern == "hot":
        expr, hits = str(keys[-1]), queries
    elif pattern == "miss":
        expr, hits = f"{size} + nat/to-int (nat/rem n {size})", 0
    else:
        period = size + max(1, size // 4)
        expr = f"nat/to-int (nat/rem n {period})"
        hits = sum(n % period < size for n in range(1, queries + 1))

    if strategy.startswith("member"):
        table = "keys: Table Closed Int\nkeys = from-list " + str(keys)
        operation = "t/member k keys" if strategy == "member-index" else "scan keys k"
        helper = "scan: Table Closed Int -> Int -> Bool\nscan rows k = t/member k rows"
    else:
        rows = ", ".join(f"Entry {{ code = {k} }}" for k in keys)
        table = ("data Entry = { code: Int } deriving (Eq)\n"
                 f"entries: Table Closed Entry\nentries = from-list [{rows}]")
        helper = """scan: Table Closed Entry -> Int -> Option Entry
scan rows k = q/one (q/by (.code) k rows)"""
        if strategy == "first-all":
            helper = """matches: Int -> q/Query Entry
matches k = q/by (.code) k entries"""
        first = {"first-scan": "scan entries k", "first-all": "q/one (matches k)",
                 "first-fused": "q/one (q/by (.code) k entries)"}[strategy]
        operation = f"case {first} of\n  None -> False\n  Some row -> row.code == k"
    if strategy in ("member-index", "first-fused"):
        helper = ""
    return f"""import data/nat as nat
import data/query as q
import data/table as t
import data/table (Closed, Table, from-list)

{table}
{helper}

#[inline(never)]
hit: Int -> Bool
hit k = {operation}

#[decreases(n)]
total: Nat -> Nat -> Nat
total n acc =
  if n == 0 then acc
  else
    let k = {expr}
        bonus = if hit k then 1 else 0
    in total (n - 1) (acc + bonus)

main: Int
main = if total {queries} 0 == {hits} then 0 else 1
""", hits


def measure(compiler, base, clang, runs, body, strategy, expected_index=None):
    objects = json.loads((base / "base-objects.json").read_text())
    with tempfile.TemporaryDirectory(dir=ROOT / "build") as directory:
        work = Path(directory)
        ir, front = emit(compiler, base, work, body)
        code = ir.read_text()
        # Count only encoded XIDT slabs, excluding row arrays and string literals.
        slabs = re.findall(r'\[(\d+) x i8\] c"(?:\\58\\49\\44\\54|XIDT)', code)
        calls = [line for line in code.splitlines() if " call " in line]
        paths = {name: any(symbol in line for line in calls) for name, symbol in (
            ("first-fused", "rel.one$2dby$2dindex"), ("first-all", "rel.by$2dindex"),
            ("member-index", "rel.member$2dindex"))}
        if strategy != "combined":
            expected = [] if strategy.endswith("-scan") else [strategy]
            if [name for name, present in paths.items() if present] != expected or bool(slabs) != bool(expected):
                raise ValueError(f"{strategy}: unexpected emitted code {paths}, slabs={slabs}")
            if expected_index is not None:
                escaped = "".join(f"\\{byte:02X}" for byte in expected_index)
                if slabs != [str(len(expected_index))] or f'c"{escaped}"' not in code:
                    raise ValueError(f"{strategy}: index differs from reference layout")
        binary = work / "probe"
        link = run([clang, "-O2", "-Wno-override-module",
                    *(["-no-pie"] if sys.platform == "linux" else []), ir,
                    objects["object"], objects["runtime_archive"], "-o", binary,
                    "-ldl", "-lm", "-pthread"])
        stats = subprocess.run([binary], check=True, text=True, capture_output=True,
                               env=dict(os.environ, CINCH_ALLOC_STATS="1", CINCH_LEAK_CHECK="1"))
        alloc = re.search(r"cinch-alloc: .*? bytes=(\d+) peak=(\d+)", stats.stderr)
        if not alloc or "leaked=0" not in stats.stderr:
            raise ValueError(stats.stderr)
        samples = [run([binary]) for _ in range(runs)]
        legacy = {}
        if strategy == "combined":
            legacy = dict(emit_seconds=front["ms"] / 1000, allocation_stats=stats.stderr.splitlines(),
                          fused=paths["first-fused"], indexed_member=paths["member-index"])
        return dict(compiler=str(compiler), strategy=strategy, frontend=front, link=link, runs=runs, **legacy,
                    index_bytes=sum(map(int, slabs)), allocated_bytes=int(alloc[1]),
                    peak_live_bytes=int(alloc[2]), paths=paths,
                    **{"median_" + k: statistics.median(s[k] for s in samples) for k in samples[0]})


def positive(raw):
    n = int(raw)
    if n < 1:
        raise argparse.ArgumentTypeError("must be positive")
    return n


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", nargs="+", type=Path)
    parser.add_argument("--base", type=Path, default=ROOT / "build/bootstrap/stage2")
    parser.add_argument("--clang", default=os.environ.get("CINCH_CLANG", "clang"))
    parser.add_argument("--runs", type=positive, default=7)
    parser.add_argument("--matrix", action="store_true")
    parser.add_argument("--sizes", nargs="+", type=positive, default=[16, 128])
    parser.add_argument("--patterns", nargs="+", choices=PATTERNS, default=PATTERNS)
    parser.add_argument("--strategies", nargs="+", choices=STRATEGIES, default=STRATEGIES)
    parser.add_argument("--queries", type=positive, default=10000)
    args = parser.parse_args()
    for path in args.compiler:
        def report(body, strategy, **parameters):
            expected = None
            if strategy != "combined" and not strategy.endswith("-scan"):
                expected = reference_index(workload_keys(parameters["size"], parameters["pattern"])[:-1])
            data = measure(path.resolve(), args.base, args.clang, args.runs, body, strategy, expected)
            print(json.dumps({**parameters, **data}), flush=True)

        if not args.matrix:
            report((ROOT / "benchmarks/stdlib/relational-probes.cinch").read_text(), "combined")
            continue
        for size in args.sizes:
            for pattern in args.patterns:
                for strategy in args.strategies:
                    source, hits = workload(size, pattern, strategy, args.queries)
                    report(source, strategy, size=size, pattern=pattern, queries=args.queries, hits=hits)
