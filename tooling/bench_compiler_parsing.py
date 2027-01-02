#!/usr/bin/env python3
"""Measure the self-hosted parser in isolation with a bootstrapped compiler.

Run python3 tooling/bench_compiler_parsing.py --workers 1 2 4 --samples 3
after bootstrap. To compare revisions, save the first probe with --save-probe
and pass that executable to --baseline on the second run. Each pair reads
the same input. Times include process startup, file I/O and AST teardown.
--phase-times also reports wall time inside parse-program, process CPU
seconds across all threads and the return that releases the tree. Saved
probes leave columns empty for intervals they did not measure.
On Linux, --map-times includes --phase-times and breaks out wall time
before the first outermost parMap, across those calls (including joins)
and after the last. For multiple calls, intervening serial work is the
remaining parse time. A zero count leaves the two boundaries blank.
Use --alloc-stats for a separate, leak-checked run reporting process-wide
allocation counts. The runtime counters affect timings.
To test changes outside the pinned provider, use --lexer-root packages/stdlib,
--runtime-archive path/to/libcinchruntime.a or both. Use the same options,
stage and input for each revision. The lexer override recompiles the parser
entry point.
"""
import argparse
import csv
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def bundle(files):
    # Same framing and ordering as cinch_bootstrap::bootstrap::bundle.
    return b"\n\n".join(b"-- source: " + name.encode() + b"\n" + files[name]
                        for name in sorted(files)) + b"\n"


def probe_sources(files):
    source = Path(__file__).with_name("data").joinpath("parser-benchmark.cinch").read_bytes()
    return source_closure(files, "Main.cinch", source)


def source_closure(files, entry, source):
    # Only follow imports in the frozen source snapshot. The remaining
    # standard library modules come from the stage's base interfaces.
    sources = {entry: source}
    pending = list(sources.values())
    while pending:
        for module in re.findall(rb"^import ([a-zA-Z0-9_/-]+)", pending.pop(), re.MULTILINE):
            name = module.decode() + ".cinch"
            if name in files and name not in sources:
                sources[name] = files[name]
                pending.append(files[name])
    return sources


def module_dir(stage, name):
    return stage / "modules" / name.replace("/", "__")


def stage_sources(stage):
    # A modular build keeps each source with its compiled layer. Only use
    # entries in the stage manifest, never stale directories or the checkout.
    manifest = stage / "modules.json"
    if manifest.is_file():
        names = json.loads(manifest.read_text())["modules"]
        return {name + ".cinch": (module_dir(stage, name) / (name + ".cinch")).read_bytes()
                for name in [*names, "Main"]}
    frozen = stage / "sources"
    return {path.relative_to(frozen).as_posix(): path.read_bytes()
            for path in frozen.rglob("*.cinch")}


def probe_layers(stage, sources):
    # Use the linker's dependency order. A module can have multiple
    # object shards but must contribute exactly one interface layer.
    manifest = json.loads((stage / "modules.json").read_text())["modules"]
    needed = {module_dir(stage, name): manifest[name]["layer_sha256"]
              for name in manifest if name + ".cinch" in sources}
    layers = {}
    objects = []
    for relative in json.loads((stage / "link-objects.json").read_text())["objects"]:
        obj = stage / relative
        module = obj.parent.parent
        if module in needed:
            layers[module] = dict(cpk=str(module / "layer.cpk"), delta=str(module / "delta.json"),
                                  key=needed[module])
            objects.append(obj)
    if layers.keys() != needed.keys():
        raise RuntimeError(f"missing stage objects for {needed.keys() - layers.keys()}")
    return list(layers.values()), objects


def lexer_sources(parser, root, plain=None):
    """Rebuild the parser's scanner and layout with the stage's token types."""
    scanner = (root / "text/lex.cinch").read_bytes()
    layout = (root / "text/lex/layout.cinch").read_bytes()
    # Give the two modules private names to avoid shadowing the pinned
    # library. Other parser shards still import the original token API.
    parser, imports = re.subn(rb"(?m)^import text/lex ", b"import local/scan ", parser)
    scanner, layouts = re.subn(rb"(?m)^import text/lex/layout ", b"import local/lay ", scanner)
    if not imports or not layouts:
        raise RuntimeError("could not redirect the parser's lexer and layout imports")
    overrides = {"cinch/parse.cinch": parser, "local/scan.cinch": scanner, "local/lay.cinch": layout}
    # The independent range workers call the scanner directly. Older
    # snapshots have no separate module for this path.
    if plain is not None:
        worker, imports = re.subn(rb"(?m)^import text/lex ", b"import local/scan ", plain)
        if not imports:
            raise RuntimeError("could not redirect the range workers' lexer imports")
        overrides["cinch/parse/plain.cinch"] = worker
    return overrides


def build_probe(stage, directory, files, *, lexer_root=None, runtime_archive=None, map_times=False):
    stage = stage.resolve()
    sources = probe_sources(files)
    source = directory / "Main.cinch"
    ir = directory / "probe.ll"
    exe = directory / "probe"
    objects = stage / "base-objects.json"
    manifest = json.loads(objects.read_text())
    library = Path(manifest["object"])
    runtime = runtime_archive.resolve() if runtime_archive else Path(manifest["runtime_archive"])
    if not runtime.is_file():
        raise FileNotFoundError(f"missing runtime archive: {runtime}")
    overrides = {}
    if lexer_root:
        overrides = lexer_sources(sources.pop("cinch/parse.cinch"), lexer_root,
                                  sources.pop("cinch/parse/plain.cinch", None))
    shards = []
    try:
        if (stage / "modules.json").is_file():
            main = sources.pop("Main.cinch")
            source.write_bytes(bundle({"Main.cinch": main, **overrides}) if overrides else main)
            layers, shards = probe_layers(stage, sources)
            request = dict(name=source.name, source=str(source), ir=str(ir), layers=layers,
                           client="release-ir")
            response = subprocess.run(
                [stage / "cinch", "--serve-object", "--interfaces", stage / "base.cpk",
                 "--objects", stage / "serve-base-objects.json"], check=True,
                input=json.dumps(request, separators=(",", ":")) + "\n", text=True,
                stdout=subprocess.PIPE)
            ready, status = response.stdout.splitlines()
            if ready != "ready" or json.loads(status)["status"] != 0:
                raise RuntimeError(f"stage refused parser probe: {status}")
        else:
            source.write_bytes(bundle({**sources, **overrides}))
            subprocess.run([stage / "cinch", "--emit-ir-only", "--interfaces", stage / "base.cpk",
                            "--objects", objects, source, ir], check=True)
    except (subprocess.CalledProcessError, RuntimeError, ValueError):
        diagnostics = ir.with_suffix(".ll.diagnostics")
        if diagnostics.exists():
            print(diagnostics.read_text(), file=sys.stderr)
        raise
    link = ["-no-pie", "-ldl", "-lpthread", "-lm"] if sys.platform == "linux" else []
    if map_times:
        link.extend([Path(__file__).with_name("data") / "parser-map-times.c",
                     "-Wl,--wrap=cinch_clock_monotonic_ns", "-Wl,--wrap=cinch_par_map_array"])
    subprocess.run([os.environ.get("CINCH_CLANG", "clang"), "-O2", "-Wno-override-module",
                    ir, *shards, library, runtime, "-o", exe, *link], check=True)
    return exe


def generated(count, size):
    prefix = "worker" if count == 1 else "f"
    body = "".join(f"  {prefix}{i}: Int -> Int\n  {prefix}{i} x = if x == 0 then x else x + 1\n"
                   for i in range(size))
    if count == 1:
        return "".join(line[2:] for line in body.splitlines(keepends=True)).encode()
    names = [f"Bench{i}" for i in range(count)]
    return "".join(f"module {name}\n{body}" for name in names).encode()


def skewed_bundle():
    # Eight batches of 32 files used to leave one task with nearly all
    # the declarations. Keep the heavy files contiguous in bundle order.
    heavy, light = generated(1, 2600), generated(1, 30)
    return bundle({f"src/file{i:03d}.cinch": heavy if i < 32 else light for i in range(256)})


def short_range_bundle():
    # Four workers get eight individual files, with all the slow callbacks
    # in the lower half. Keep the input fixed across worker counts.
    heavy, light = generated(1, 11000), generated(1, 30)
    return bundle({f"src/file{i:03d}.cinch": heavy if i < 4 else light for i in range(8)})


def shape_bundle():
    # Keep the modules import-free so the parser lowers their shapes locally.
    # The first 15 of 64 ten-label windows fit every 24-field record.
    fields = ", ".join(f"label{i}: Int" for i in reversed(range(24)))
    records = "".join(f"data Config{i} = {{ {fields} }}\n" for i in range(96))
    views = []
    for i in range(64):
        labels = ", ".join(f"label{j}: Int" for j in range(i, i + 10))
        views.append(f"read{i}: {{ {labels} }} -> Int\nread{i} cfg = cfg.label{i}\n")
    source = (records + "".join(views)).encode()
    return bundle({f"src/shape{i}.cinch": source for i in range(8)})


def child_cpu_seconds():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def read_interval(path, label, phase):
    if path.exists():
        return f"{int(path.read_text()) / 1e9:.6f}"
    if label == "current":
        raise RuntimeError(f"current probe did not record {phase} time")
    return ""


def map_intervals(path, timing, label):
    if not path.exists():
        if label == "current":
            raise RuntimeError("current probe did not record map times")
        return [""] * 4
    elapsed, count, before, total, after = map(int, path.read_text().split())
    if (elapsed != int(timing.read_text()) or min(count, before, total, after) < 0
            or before + total + after > elapsed or (count == 0 and before + total + after)):
        raise RuntimeError(f"{label} map times disagree with parse interval")
    if count == 0:
        return [0, "", "0.000000", ""]
    return [count, *(f"{value / 1e9:.6f}" for value in (before, total, after))]


def allocations(directory, probe, env):
    run = subprocess.run([probe], cwd=directory, env=dict(env, CINCH_ALLOC_STATS="1", CINCH_LEAK_CHECK="1"),
                         stderr=subprocess.PIPE, text=True)
    stats = re.search(r"^cinch-alloc: blocks=(\d+) bytes=(\d+) peak=(\d+) header-blocks=(\d+) ", run.stderr, re.M)
    clean = re.search(r"^cinch-leak: live=\d+ immortal=\d+ leaked=0$", run.stderr, re.M)
    if run.returncode or not stats or not clean:
        raise RuntimeError(f"expected allocation counts and zero leaks from {probe} (exit {run.returncode})\n"
                           f"{run.stderr}")
    return stats.groups()


def measure(directory, args, probes, case, data, writer):
    (directory / "input.cinch").write_bytes(data)
    report = directory / "result.txt"
    timing = directory / "parse-ns.txt"
    teardown = directory / "teardown-ns.txt"
    maps = directory / "map-ns.txt"
    expected = None
    env = os.environ.copy()
    for key in ("CINCH_ALLOC_STATS", "CINCH_LEAK_CHECK"):
        env.pop(key, None)
    for trial in range(args.samples):
        counts = reversed(args.workers) if trial % 2 else args.workers
        for i, workers in enumerate(counts):
            env["CINCH_THREADS"] = str(workers)
            order = reversed(probes) if (trial + i) % 2 else probes
            for label, probe in order:
                report.unlink(missing_ok=True)
                if args.phase_times:
                    timing.unlink(missing_ok=True)
                    teardown.unlink(missing_ok=True)
                    if args.map_times:
                        maps.unlink(missing_ok=True)
                    cpu_start = child_cpu_seconds()
                row = [label, workers, trial + 1]
                if args.alloc_stats:
                    row.extend(allocations(directory, probe, env))
                else:
                    start = time.monotonic()
                    subprocess.run([probe], cwd=directory, env=env, check=True)
                    row.append(f"{time.monotonic() - start:.6f}")
                if args.phase_times:
                    cpu = child_cpu_seconds() - cpu_start
                    parse = read_interval(timing, label, "parse")
                    release = read_interval(teardown, label, "teardown")
                    row.extend([parse, f"{cpu:.6f}", release])
                    if args.map_times:
                        row.extend(map_intervals(maps, timing, label))
                result = report.read_bytes()
                if not result or (expected is not None and result != expected):
                    raise RuntimeError(f"{case} module names or spans differ with {label} at {workers} workers")
                expected = result
                writer.writerow([case, len(data), len(result.splitlines()), *row])
                sys.stdout.flush()


def positive(value):
    if int(value) <= 0:
        raise argparse.ArgumentTypeError("must be positive")
    return int(value)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", type=Path, default=ROOT / "build/bootstrap/stage3")
    parser.add_argument("--workers", type=positive, nargs="+", default=[1, 2, 4])
    parser.add_argument("--samples", type=positive, default=3)
    parser.add_argument("--baseline", type=Path, help="previously built parser probe")
    parser.add_argument("--save-probe", type=Path, help="keep the executable for later comparisons")
    parser.add_argument("--lexer-root", type=Path, help="stdlib tree providing text/lex.cinch and text/lex/layout.cinch")
    parser.add_argument("--runtime-archive", type=Path, help="link the probe with this runtime archive")
    workload = parser.add_mutually_exclusive_group()
    workload.add_argument("--source", type=Path, help="measure only this source file")
    workload.add_argument("--skewed", action="store_true", help="measure a bundle with clustered large files")
    workload.add_argument("--shapes", action="store_true", help="measure structural adapters across eight files")
    workload.add_argument("--short-range", action="store_true",
                          help="measure stealing across four large files followed by four small files")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--phase-times", action="store_true", help="include parse, process CPU and tree teardown times")
    mode.add_argument("--alloc-stats", action="store_true", help="measure process allocations and check leaks without timing")
    parser.add_argument("--map-times", action="store_true",
                        help="include phase times and outermost parMap wall times (Linux linker wrapping)")
    args = parser.parse_args()
    if args.map_times:
        if sys.platform != "linux" or args.alloc_stats:
            parser.error("--map-times requires Linux and cannot be combined with --alloc-stats")
        args.phase_times = True
    soft, hard = resource.getrlimit(resource.RLIMIT_STACK)
    stack = 256 << 20
    if soft != resource.RLIM_INFINITY and soft < stack:
        limit = stack if hard == resource.RLIM_INFINITY else min(hard, stack)
        resource.setrlimit(resource.RLIMIT_STACK, (limit, hard))
    files = stage_sources(args.stage)
    if "cinch/parse.cinch" not in files:
        parser.error(f"missing compiler snapshot in {args.stage}. Build the selected stage first")
    with tempfile.TemporaryDirectory() as tmp:
        directory = Path(tmp)
        probe = build_probe(args.stage, directory, files, lexer_root=args.lexer_root,
                            runtime_archive=args.runtime_archive, map_times=args.map_times)
        probes = [("current", probe)]
        if args.baseline:
            probes.insert(0, ("baseline", args.baseline.resolve()))
        if args.save_probe:
            with args.save_probe.open("xb") as out:
                out.write(probe.read_bytes())
            args.save_probe.chmod(0o755)
        writer = csv.writer(sys.stdout)
        columns = ["case", "bytes", "modules", "revision", "workers", "trial"]
        if args.alloc_stats:
            columns.extend(["blocks", "allocated_bytes", "peak_bytes", "header_blocks"])
        else:
            columns.append("seconds")
        if args.phase_times:
            columns.extend(["parse_seconds", "cpu_seconds", "teardown_seconds"])
        if args.map_times:
            columns.extend(["map_calls", "before_first_map_seconds", "map_seconds", "after_last_map_seconds"])
        writer.writerow(columns)
        if args.source:
            measure(directory, args, probes, args.source.name, args.source.read_bytes(), writer)
        elif args.skewed:
            measure(directory, args, probes, "skewed", skewed_bundle(), writer)
        elif args.shapes:
            measure(directory, args, probes, "shapes", shape_bundle(), writer)
        elif args.short_range:
            measure(directory, args, probes, "short-range", short_range_bundle(), writer)
        else:
            measure(directory, args, probes, "balanced", generated(128, 120), writer)
            measure(directory, args, probes, "single", generated(1, 12000), writer)
            measure(directory, args, probes, "compiler", bundle(files), writer)


if __name__ == "__main__":
    main()
