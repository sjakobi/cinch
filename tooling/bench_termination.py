#!/usr/bin/env python3
"""Exercise structural recursion at scale with the self-hosted phase timer.

Use the same interface package and build profile for both binaries.
For --module, the package must include the module's dependencies.
The timing includes all checking after parse, not just termination.
"""
import argparse
import json
from pathlib import Path
import statistics
import subprocess
import tempfile

EXAMPLES = Path(__file__).resolve().parents[1] / "design" / "termination-examples"


def workload(case, size):
    text = (EXAMPLES / f"shapes-{case}.cinch").read_text()
    definitions, main = text.split("main: Int")
    return "".join(
        definitions.replace("walk", f"walk{i}").replace("peel", f"peel{i}")
        for i in range(size)
    ) + "main: Int" + main.replace("walk", "walk0")


def check(compiler, base, directory):
    result = subprocess.run(
        [compiler, "--time-check-types", "--interfaces", base, "Main.cinch", "check.ll"],
        cwd=directory, text=True, capture_output=True,
    )
    if result.returncode:
        diagnostics = directory / "check.ll.diagnostics"
        raise RuntimeError(diagnostics.read_text() if diagnostics.exists() else result.stderr)
    report = next(json.loads(line) for line in result.stdout.splitlines() if line.startswith('{"open_ns"'))
    return report["check_ns"] / 1e6


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("compilers", nargs="+", type=Path)
    cases = parser.add_mutually_exclusive_group()
    cases.add_argument("--module", type=Path, help="check a real source module instead of generated functions")
    cases.add_argument("--case", choices=["direct", "alias", "helper"], default="direct")
    parser.add_argument("--sizes", nargs="+", type=int, default=[32, 128, 512])
    parser.add_argument("--runs", type=int, default=5)
    args = parser.parse_args()
    if args.runs < 1 or min(args.sizes) < 1:
        parser.error("runs and sizes must be positive")
    compilers = [path.resolve() for path in args.compilers]
    with tempfile.TemporaryDirectory() as tmp:
        directory = Path(tmp)
        if args.module:
            text = "-- source: test-module.cinch\n" + args.module.read_text()
            workloads = [(str(args.module), None, text)]
        else:
            workloads = [(args.case, n, workload(args.case, n)) for n in args.sizes]
        for case, size, text in workloads:
            (directory / "Main.cinch").write_text(text)
            samples = {path: [] for path in compilers}
            for run in range(args.runs):
                for path in compilers if run % 2 == 0 else reversed(compilers):
                    samples[path].append(check(path, args.base.resolve(), directory))
            for path, times in samples.items():
                print(json.dumps(dict(compiler=str(path), case=case, size=size,
                                      median_ms=statistics.median(times), samples_ms=times)), flush=True)


if __name__ == "__main__":
    main()
