#!/usr/bin/env python3
"""Measure warmed --serve-object requests against one modular bootstrap stage.

    python3 tooling/bench_compiler_resident.py --stage build/bootstrap/stage3 \
        --module cinch/parse/expr --workers 1 4 --samples 5

Pass one or more compatible compiler binaries before the options to compare
builds. All use the stage's source, dependencies, roots and provider. Every
reply must reproduce the stage's IR and interface. Only one request runs
at a time. Use --parallel-timeline on Linux for a separate instrumented run
with modular compiler binaries. The first interval's gap includes client
idle time, so report both request edges together as a residual.
"""
import argparse
from contextlib import ExitStack, contextmanager
import json
import os
from pathlib import Path
import re
import select
import statistics
import subprocess
import sys
import tempfile
import time

from bench_compiler_parsing import module_dir, probe_layers, source_closure, stage_sources
from bench_compiler_scaling import build_map_probe, positive, print_intervals


def request(stage, module, work):
    files = stage_sources(stage)
    key = module + ".cinch"
    if (not re.fullmatch(r"[a-zA-Z0-9_-]+(?:/[a-zA-Z0-9_-]+)*", module)
            or key not in files or module == "Main"):
        raise ValueError(f"{module} is not a library module in {stage}")
    sources = source_closure(files, key, files[key])
    source = work / key
    source.parent.mkdir(parents=True, exist_ok=True)
    source.write_bytes(sources.pop(key))
    folder = module_dir(stage, module)
    roots = folder / "roots.json"
    outputs = [work / "unit.ll", work / "layer.cpk"]
    expected = [(folder / path.name).read_bytes() for path in outputs]
    if not all(expected):
        raise ValueError(f"{module} has an empty reference artifact")
    data = dict(name=module, source=str(source), ir=str(outputs[0]), abi=str(outputs[1]),
                layers=probe_layers(stage, sources)[0], roots=str(roots) if roots.exists() else "")
    return (json.dumps(data, separators=(",", ":")) + "\n").encode(), outputs, expected


def reply(proc):
    if not select.select([proc.stdout], [], [], 180)[0]:
        raise TimeoutError("object server did not respond within 180 seconds")
    return proc.stdout.readline().strip()


@contextmanager
def server(stage, compiler, workers):
    env = dict(os.environ, CINCH_THREADS=str(workers), CINCH_LEAK_CHECK="1")
    env.pop("CINCH_ALLOC_STATS", None)
    with tempfile.TemporaryFile() as log, subprocess.Popen(
        [compiler, "--serve-object", "--jobs", str(workers), "--interfaces", stage / "base.cpk",
         "--objects", stage / "serve-base-objects.json"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log, env=env,
    ) as proc:
        try:
            if reply(proc) != b"ready":
                raise RuntimeError(f"{compiler} failed to start")
            yield proc, log
            proc.communicate(timeout=90)
            log.seek(0)
            report = log.read()
            if proc.returncode or not re.search(rb"^cinch-leak: .*leaked=0\b", report, re.M):
                raise RuntimeError(f"{compiler} did not shut down cleanly: {report[-500:]!r}")
        finally:
            if proc.poll() is None:
                proc.kill()


def measure(handle, data, outputs, expected):
    proc, log = handle
    for path in outputs:
        path.unlink(missing_ok=True)
    pos = os.fstat(log.fileno()).st_size
    start = time.monotonic_ns()
    proc.stdin.write(data)
    proc.stdin.flush()
    status = reply(proc)
    ms = (time.monotonic_ns() - start) / 1e6
    if not status or json.loads(status)["status"] != 0:
        diagnostics = outputs[0].with_suffix(".ll.diagnostics")
        detail = diagnostics.read_text() if diagnostics.exists() else ""
        raise RuntimeError(f"{proc.args} failed: {status!r} {detail}")
    for path, reference in zip(outputs, expected):
        if not path.exists() or path.read_bytes() != reference:
            raise RuntimeError(f"{proc.args} emitted a different or missing {path.name}")
    # The child shares the file offset. Read the new data without
    # repositioning the log underneath it.
    raw = os.pread(log.fileno(), os.fstat(log.fileno()).st_size - pos, pos)
    rows = re.findall(r"^cinch-interval: (\S+) (\d+) (\d+) (\d+) (\d+)$",
                      raw.decode(errors="replace"), re.M)
    if rows:
        rows[0] = (rows[0][0], "0", "0", *rows[0][3:])
    return ms, rows


def benchmark(args, work):
    inputs = request(args.stage, args.module, work)
    configs = [(c, n) for c in args.compilers for n in args.workers]
    if len(set(configs)) != len(configs):
        raise ValueError("provide distinct compiler paths and worker counts")
    builds = {c: build_map_probe(c, work / f"probe-{i}", parallel=True)
              if args.parallel_timeline else c for i, c in enumerate(args.compilers)}
    trials = {key: [] for key in configs}
    with ExitStack() as stack:
        servers = {(c, n): stack.enter_context(server(args.stage, builds[c], n)) for c, n in configs}
        for key in configs:
            measure(servers[key], *inputs)
        for i in range(args.samples):
            offset = (i // 2) % len(configs)
            order = configs[offset:] + configs[:offset]
            for key in reversed(order) if i % 2 else order:
                trials[key].append(measure(servers[key], *inputs))
    print(f"{args.module} --serve-object samples={args.samples} ir_bytes={len(inputs[2][0])}"
          f" cpk_bytes={len(inputs[2][1])}")
    for (compiler, workers), values in trials.items():
        times, samples = zip(*values)
        wall = statistics.median(times)
        label = f"{compiler} workers={workers} wall_ms={wall:.2f}"
        if (compiler, 1) in trials:
            single = statistics.median(ms for ms, _ in trials[compiler, 1])
            label += f" speedup={single / wall:.2f}x"
        if args.parallel_timeline:
            inside = statistics.median(sum(int(r[3]) for r in rows) / 1e6 for rows in samples)
            edges = statistics.median(ms - sum(int(r[1]) + int(r[3]) for r in rows) / 1e6
                                      for ms, rows in values)
            label += f" parallel_ms={inside:.2f} edges_ms={edges:.2f}"
        print(label + " trials_ms=" + ",".join(f"{ms:.2f}" for ms in times))
        print_intervals(samples, parallel=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compilers", nargs="*", type=Path)
    parser.add_argument("--stage", type=Path, default=Path("build/bootstrap/stage3"))
    parser.add_argument("--module", default="cinch/parse/expr")
    parser.add_argument("--workers", type=positive, nargs="+", default=[1, 4])
    parser.add_argument("--samples", type=positive, default=5)
    parser.add_argument("--parallel-timeline", action="store_true")
    args = parser.parse_args()
    args.stage = args.stage.resolve(strict=True)
    args.compilers = [c.resolve(strict=True) for c in args.compilers] or [args.stage / "cinch"]
    if args.parallel_timeline and sys.platform != "linux":
        parser.error("--parallel-timeline requires Linux with linker --wrap support")
    with tempfile.TemporaryDirectory() as work:
        benchmark(args, Path(work))


if __name__ == "__main__":
    main()
