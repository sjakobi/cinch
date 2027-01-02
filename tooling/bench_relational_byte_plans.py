#!/usr/bin/env python3
"""Check the meta rules, then compare three hand-written native closure plans."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile

from bench_relational_probes import ROOT, emit, positive

CASES = [("reverse", 1024), ("reverse", 2048), ("forward", 65536),
         ("star", 65536), ("split", 65536)]


def compile_case(stage, work, case, clang):
    source = ROOT / "benchmarks" / "stdlib" / f"relational-byte-{case}.cinch"
    ir, _ = emit(stage / "cinch", stage, work, source.read_text())
    objects = json.loads((stage / "base-objects.json").read_text())
    binary = work / case
    subprocess.run([clang, "-O2", "-Wno-override-module",
                    *(["-no-pie"] if sys.platform == "linux" else []), ir,
                    objects["object"], objects["runtime_archive"], "-o", binary,
                    "-ldl", "-lm", "-pthread"], check=True)
    check = subprocess.run([binary], check=True, capture_output=True, text=True,
                           env=dict(os.environ, CINCH_LEAK_CHECK="1"))
    if "leaked=0" not in check.stderr:
        raise ValueError(check.stderr)
    print(f"{case}: answers and leak check passed", file=sys.stderr)
    return binary


def sample(binary):
    lines = subprocess.check_output([binary], text=True).splitlines()
    results = {}
    for line in lines:
        shape, n, first, *times = line.split()
        first = int(first)
        key = (shape, int(n), first)
        if key in results or len(times) != 3:
            raise ValueError(line)
        # Each successive suite rotates which plan runs first.
        results[key] = [int(times[(i - first) % 3]) for i in range(3)]
    if results.keys() != {(s, n, i) for s, n in CASES for i in range(3)}:
        raise ValueError(lines)
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path, help="directory with cinch, base.cpk and base-objects.json")
    parser.add_argument("--runs", type=positive, default=9)
    parser.add_argument("--clang", default="clang")
    args = parser.parse_args()
    stage = args.stage.resolve()
    print("cinch sha256", hashlib.sha256((stage / "cinch").read_bytes()).hexdigest(), file=sys.stderr)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        compile_case(stage, work, "rules", args.clang)
        binary = compile_case(stage, work, "plans", args.clang)
        runs = [sample(binary) for _ in range(args.runs)]

    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["shape", "slots", "processes", "samples", "scan_ns", "index_ns", "hybrid_ns"])
    for shape, n in CASES:
        values = [run[shape, n, i] for run in runs for i in range(3)]
        writer.writerow([shape, n, args.runs, len(values), *map(statistics.median, zip(*values))])


if __name__ == "__main__":
    main()
