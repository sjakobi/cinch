#!/usr/bin/env python3
"""Profile the real compiler's demand solver without adding production counters.

Build with tooling/module-build.sh first. Only the private copy is relinked.
Checks each site in the retained module IR and fails if the lowering changes.
"""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from bench_relational_probes import ROOT, positive, source_text, run

COUNTERS = r"""
#include <stdint.h>
#include <stdio.h>
#include <stdatomic.h>
#include <time.h>

static _Atomic uint64_t counts[6];
uint64_t profile_now(void) {
    struct timespec t;
    clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
void profile_add(int index, uint64_t start) {
    atomic_fetch_add(&counts[index], start ? profile_now() - start : 1);
}
__attribute__((destructor)) static void report(void) {
    fprintf(stderr, "demands %llu %llu %llu %llu %llu %llu\n",
            (unsigned long long)counts[0], (unsigned long long)counts[1],
            (unsigned long long)counts[2], (unsigned long long)counts[3],
            (unsigned long long)counts[4], (unsigned long long)counts[5]);
}
"""


def instrument(ir, module):
    """Mark the miss path, round step and successful new provenance entry."""
    hits = set()

    def patch(match):
        function, body = match[1].replace("$2d", "-").split("#")[0], match[0]
        if function in ("intern-query-call", "run-scc-fixpoint"):
            index = 0 if function == "intern-query-call" else 1
            if "entry:\n" not in body or "\n  ret " not in body:
                raise ValueError(f"unrecognized control flow in {function}")
            body = body.replace("entry:\n", "entry:\n  %profile.start = call i64 @profile_now()\n", 1)
            body = body.replace("\n  ret ", f"\n  call void @profile_add(i32 {index}, i64 %profile.start)\n  ret ")
            hits.add(index)
        if function == "intern-query-call":
            body = body.replace("entry:\n", "entry:\n  call void @profile_add(i32 2, i64 0)\n", 1)
            hits.add(2)
        for owner, callee, index in (
            ("intern-query-call", "insert-visit" if module == "meta__demands" else "list-len-qv", 3),
            ("run-query-fixpoint-rounds", "step-query-visits", 4),
            ("record-prov-fact", "dedup-nats", 5),
        ):
            if function == owner:
                symbol = re.escape(callee.replace("-", "$2d"))
                body, n = re.subn(r'(?m)^  (?=.*call .*?@"[^"]+\.' + symbol + r'[#"])',
                                  f"  call void @profile_add(i32 {index}, i64 0)\n  ", body)
                if n > 1:
                    raise ValueError(f"ambiguous counter for {owner}")
                if n:
                    hits.add(index)
        return body

    patched = re.sub(r'(?ms)^define [^\n]+?@"cinch\.typed\.m\.[^".]+\.([^".]+)"\(.*?^}', patch, ir)
    required = {"meta__eval": {4}, "meta__demands": {0, 2, 3}, "rel__engine": {1}, "rel__provenance": {5}}
    if module == "meta__eval" and "intern$2dquery$2dcall" in ir and 0 in hits:
        required[module] |= {0, 2, 3}
    if hits != required[module]:
        raise ValueError(f"{module}: expected {required[module]}, found {hits}")
    return patched + "\ndeclare i64 @profile_now()\ndeclare void @profile_add(i32, i64)\n"


def profiler(build, work, clang, base):
    manifest = json.loads((build / "link-objects.json").read_text())
    inputs = [build / entry for entry in manifest["objects"]]
    modules = ["meta__eval", "rel__engine", "rel__provenance"]
    if any("cinch__meta__demands" in path.parts for path in inputs):
        modules.append("meta__demands")
    for name in modules:
        module = build / "modules" / ("cinch__" + name)
        ir = work / (name + ".ll")
        ir.write_text(instrument((module / "unit.ll").read_text(), name))
        inputs = [path for path in inputs if module not in path.parents] + [ir]
    runtime = json.loads((base / "base-objects.json").read_text())["runtime_archive"]
    counters = work / "counters.c"
    counters.write_text(COUNTERS)
    binary = work / "profile"
    subprocess.run([clang, "-O2", "-Wno-override-module",
                    *(["-no-pie"] if sys.platform == "linux" else []),
                    *inputs, counters, manifest["base_object"], runtime,
                    "-ldl", "-lm", "-pthread", "-o", binary], check=True)
    return binary


def program(depth, width):
    return f"""import data/query as q
import data/table (Open, Table, open)

query walk: Int -> Int -> q/Query Int
walk depth key = if depth == 0 then pure key else walk (depth - 1) key

query roots: Int -> q/Query Int
roots depth = do
  key <- {list(range(width))}
  walk depth key

observed: Table Open Int
observed = open
meta insert observed (roots {depth})

main: Int
main = if q/count observed == {width} then 0 else 1
"""


def measure(binary, base, work, depth, width, clang):
    source, ir, log = work / "Main.cinch", work / "out.ll", work / "profile.log"
    source.write_text(source_text(program(depth, width)))
    with log.open("w") as err:
        try:
            front = run([binary, "--emit-ir-only", "--objects", base / "base-objects.json",
                         "--interfaces", base / "base.cpk", source, ir], stderr=err)
        except subprocess.CalledProcessError:
            print(log.read_text(), file=sys.stderr)
            print(Path(str(ir) + ".diagnostics").read_text(), file=sys.stderr)
            raise
    line, = [line for line in log.read_text().splitlines() if line.startswith("demands ")]
    intern, solve, calls, distinct, rounds, provenance = map(int, line.split()[1:])
    # Two top-level evaluations (growth, then stability). Each has one root
    # and one visit per (depth, key). The interner resets for each solve.
    expected = 2 * (1 + (depth + 1) * width)
    if distinct != expected or provenance != width or calls <= distinct or not rounds or not solve:
        raise ValueError(f"incomplete profile, expected {expected} cells and {width} facts: {line}")
    objects = json.loads((base / "base-objects.json").read_text())
    program_path = work / "run"
    run([clang, "-O0", "-Wno-override-module",
         *(["-no-pie"] if sys.platform == "linux" else []), ir,
         objects["object"], objects["runtime_archive"], "-o", program_path, "-ldl", "-lm", "-pthread"])
    check = subprocess.run([program_path], check=True, text=True, capture_output=True,
                           env=dict(os.environ, CINCH_LEAK_CHECK="1"))
    if "leaked=0" not in check.stderr:
        raise ValueError(check.stderr)
    return dict(depth=depth, fanout=width, distinct=distinct, duplicate_visits=calls - distinct,
                demand_rounds=rounds, provenance_entries=provenance, intern_cpu_ms=intern / 1e6,
                solver_cpu_ms=solve / 1e6, frontend=front)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", type=Path, default=ROOT / "build/modules")
    parser.add_argument("--base", type=Path, default=ROOT / "build/bootstrap/stage2")
    parser.add_argument("--clang", default=os.environ.get("CINCH_CLANG", "clang"))
    parser.add_argument("--depths", nargs="+", type=positive, default=[2, 8, 24])
    parser.add_argument("--widths", nargs="+", type=positive, default=[1, 4, 16])
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir=ROOT / "build") as directory:
        work = Path(directory)
        binary = profiler(args.build.resolve(), work, args.clang, args.base)
        for depth in args.depths:
            for width in args.widths:
                print(json.dumps(measure(binary, args.base, work, depth, width, args.clang)), flush=True)
