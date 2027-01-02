#!/usr/bin/env python3
"""Compare two resident Cinch compilers on identical checked dependency layers.

Run on Linux. Use a baseline Stage 3 directory whose compiler, module
interfaces and source revision match. Each result includes one request's
CPU time and the worker's cumulative memory high-water mark.
"""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
MODULES = ("cinch/effect-contract", "cinch/infer/effects/progress",
           "cinch/infer/termination", "cinch/load", "cinch/infer/promoted",
           "cinch/core/reduce")


def cpu(pid):
    # The comm field in /proc may itself contain spaces or parentheses.
    stat = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return sum(map(int, stat[11:13])) / os.sysconf("SC_CLK_TCK")


def peak(pid):
    status = Path(f"/proc/{pid}/status").read_text().splitlines()
    return int(next(row for row in status if row.startswith("VmHWM:")).split()[1])


def worker(stack, stage, compiler):
    work = Path(stack.enter_context(tempfile.TemporaryDirectory()))
    command = [compiler, "--serve-object", "--interfaces", stage / "base.cpk",
               "--objects", stage / "serve-base-objects.json"]
    process = stack.enter_context(subprocess.Popen(
        command, cwd=work, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        env={**os.environ, "CINCH_THREADS": "1"}))
    stack.callback(process.stdin.close)
    if process.stdout.readline().strip() != "ready":
        raise RuntimeError(f"{compiler} failed to start")
    return process, work


def measure(process, work, name, source, layers):
    (work / "source.cinch").write_bytes(source)
    output = work / "unit.ll"
    diag = work / "unit.ll.diagnostics"
    output.unlink(missing_ok=True)
    diag.unlink(missing_ok=True)
    request = dict(name=name, source="source.cinch", ir=output.name,
                   abi="layer.cpk", layers=layers, roots="")
    start = cpu(process.pid)
    process.stdin.write(json.dumps(request) + "\n")
    process.stdin.flush()
    reply = json.loads(process.stdout.readline())
    elapsed = cpu(process.pid) - start
    if reply["status"] or not output.stat().st_size:
        detail = diag.read_text() if diag.exists() else reply
        raise RuntimeError(f"{name} did not compile: {detail}")
    return dict(cpu=round(elapsed, 3), peak_kib=peak(process.pid),
                ir=hashlib.sha256(output.read_bytes()).hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, help="baseline Stage 3 directory")
    parser.add_argument("candidate", type=Path, help="candidate compiler executable")
    parser.add_argument("--revision", required=True, help="Git revision of baseline source")
    parser.add_argument("--trials", type=int, default=5)
    parser.add_argument("--modules", nargs="+", default=MODULES)
    args = parser.parse_args()
    if args.trials < 1:
        parser.error("--trials must be positive")
    stage = args.baseline.resolve()
    census = runpy.run_path(str(Path(__file__).with_name("divergence-census.py")))
    with tempfile.TemporaryDirectory() as work:
        meta, _ = census["interfaces"](stage, Path(work), {})
    sources = {}
    for name in args.modules:
        if name not in meta:
            parser.error(f"{name} missing from the stage manifest")
        sources[name] = subprocess.check_output(
            ["git", "show", f"{args.revision}:compiler/{name}.cinch"], cwd=ROOT)

    with ExitStack() as stack:
        processes = [worker(stack, stage, binary)
                     for binary in (stage / "cinch", args.candidate.resolve())]
        for trial in range(args.trials):
            for name, source in sources.items():
                layers = census["layers"](stage, meta, name)
                hashes = set()
                for index in (trial % 2, 1 - trial % 2):
                    row = measure(*processes[index], name, source, layers)
                    hashes.add(row["ir"])
                    print(json.dumps(dict(trial=trial, name=name, new=index, **row)), flush=True)
                if len(hashes) != 1:
                    raise RuntimeError(f"{name} changed its emitted IR")


if __name__ == "__main__":
    main()
