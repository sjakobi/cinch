#!/usr/bin/env python3
"""Compare self-hosted compiler builds on generated, standalone modules.

Example: python3 tooling/bench_compiler_scaling.py old/cinch new/cinch
To measure scaling through IR emission, run
python3 tooling/bench_compiler_scaling.py build/bootstrap/stage3/cinch --workers 1 2 4 --case ir
Use --case fanout --types 640 to make the typed functions independent
and call all of them directly from main.
Use --case layout --types 160 to vary the number of records passed by value.
The timed samples alternate configuration order. A separate instrumented run
counts allocations, checks for leaks and compares packed interfaces and IR.

With --map-times, timings come from a temporary relink of each Linux
bootstrap stage. Counts still come from the supplied compiler. The probe
must pass the same leak checks and emit identical artifacts. Its process
CPU time includes all workers, and its map wall time includes waiting.
The probe's allocation run counts backing store replacements and the
live elements moved or copied by cinch_slots_ensure_unique, including
capacity growth. It also reports how many times cinch_bytes_ensure_unique
copied a buffer and the cumulative bytes copied, excluding explicit growth.

Use --map-timeline for a per-module breakdown with objcopy. Before each
outer map the gap includes all time since the preceding map, which may
include other kinds of parallel work. The end row covers the final gap.
Use --map-times alone to avoid the cost of logging each interval.
Use --parallel-timeline to include parBoth and parTabulate alongside
parMap. Only outer calls on the initiating thread contribute to totals.
Each interval includes the join and any nested work.
"""
import argparse
import json
import os
from pathlib import Path
import re
import resource
import statistics
import subprocess
import sys
import tempfile
import time


def wide_module(count):
    # Reversed exports exercise insertion order. Use positions from both
    # ends of the environment, with sparse safety annotations.
    names = [f"f{i:06}" for i in range(count)]
    lines = ["module Main"]
    lines.extend(f"  export {name}" for name in reversed(names))
    for i, name in enumerate(names):
        if i % 8 == 0:
            lines.append("  #[no-alloc]")
        lines.append(f"  {name}: Int -> Int")
        body = "x" if i % 2 == 0 else f"{names[0]} ({names[i - 1]} x)"
        lines.append(f"  {name} x = {body}")
    lines.extend(["  main: Int", f"  main = {names[-1]} 0"])
    return "\n".join(lines) + "\n"


def array_module(count):
    return f"""module Main
  export Block
  #[repr(C, value)]
  data Block = {{
    payload: FixedArray {count} U8,
    stamp: U64,
    flag: U8,
  }}
  main: Int
  main = 0
"""


def backend_module(count, *, fanout=False):
    # Force reachable workers with distinct nominal argument types.
    lines = ["module Main"]
    for i in range(count):
        lines.extend([f"  data Tag{i}", f"    | Tag{i}: Int -> Tag{i}"])
    for i in range(count):
        if fanout:
            body = f"x + {i}"
        else:
            body = "x" if i == 0 else f"f{i-1} (Tag{i-1} x)"
        lines.extend(["  #[inline(never)]", f"  f{i}: Tag{i} -> Int",
                      f"  f{i} t = case t of", f"    Tag{i} x -> {body}"])
    if fanout:
        # Keep expression depth logarithmic. Each call reaches a different
        # noinline body, so one demand frontier can spread across workers.
        def total(start, end):
            if end - start == 1:
                return f"f{start} (Tag{start} {start})"
            mid = (start + end) // 2
            return f"({total(start, mid)} + {total(mid, end)})"

        root = total(0, count)
    else:
        root = f"f{count-1} (Tag{count-1} 1)"
    lines.extend(["  main: Int", f"  main = {root}"])
    return "\n".join(lines) + "\n"


def layout_module(count, values):
    # Hold the field types and call graph fixed while varying how many
    # declarations contribute a by-value layout.
    lines = ["module Main"]
    for i in range(count):
        if i < values:
            lines.append("  #[repr(value)]")
        lines.extend([f"  data Pair{i} = {{", "    left: U64,", "    right: U64,", "  }"])
    # Keep the aggregate ABI visible across worker specialization.
    for i in range(count):
        body = "x" if i == 0 else f"f{i-1} (make{i-1} y x)"
        lines.extend(["  #[inline(never)]", f"  make{i}: U64 -> U64 -> Pair{i}",
                      f"  make{i} x y = Pair{i} x y",
                      "  #[inline(never)]", f"  f{i}: Pair{i} -> U64",
                      f"  f{i} t = case t of", f"    Pair{i} x y -> {body}"])
    lines.extend(["  main: Int", f"  main = if f{count-1} (make{count-1} 1 2) == 1 then 1 else 2"])
    return "\n".join(lines) + "\n"


def representation_module(families):
    # Hold the worker graph and reduced argument types constant. Only P0
    # applies, so increasing the rule count measures unrelated lookups too.
    lines = ["module Main", "  data Boxed a", "    | Wrap: a -> Boxed a"]
    for i in range(families):
        lines.extend([f"  type family P{i} a where {{", f"    P{i} Int = Int;", f"    P{i} _ = Bool;", "  }"])
    ty = "P0 Int" if families else "Int"
    value, pattern = "42", "x"
    for _ in range(8):
        ty = f"Boxed ({ty})"
        value, pattern = f"Wrap ({value})", f"Wrap ({pattern})"
    for i in range(64):
        body = "x" if i == 0 else f"f{i-1} x"
        lines.extend(["  #[inline(never)]", f"  f{i}: {ty} -> {ty}", f"  f{i} x = {body}"])
    lines.extend(["  main: Int", f"  main = case f63 ({value}) of", f"    {pattern} -> x"])
    return "\n".join(lines) + "\n"


def forwarding_module(branches, eligible):
    # Four calls exhaust the backend's forwarding budget. Vary the arguments
    # to keep the branches distinct without specializing away the workers.
    lines = ["module Main", "  data Choice",
             "    | Yes: Int -> Choice", "    | No: Int -> Choice"]
    for i in range(5):
        if i == 0:
            body = "if x < 0 then Yes x else " + ("No x" if eligible else "Yes (x + 1)")
        else:
            body = "".join(f"if x < {j} then f{i-1} (x + {j+1}) else "
                           for j in range(branches - 1)) + f"f{i-1} (x - 1)"
        lines.extend(["  #[inline(never)]", f"  f{i}: Int -> Choice", f"  f{i} x = {body}"])
    lines.extend(["  #[inline(never)]", "  input: Int -> Int", "  input x = x + 1",
                  "  main: Int", "  main = case f4 (input 14) of",
                  "    Yes x -> x", "    No y -> y"])
    return "\n".join(lines) + "\n"


def seed_inputs(root):
    """Write standalone seed workloads for phase tracing or allocator profiling."""
    workers, folds = root / "workers", root / "folds"
    root.mkdir()
    workers.mkdir()
    folds.mkdir()
    lines = ["module Main", "  data Pair", "    | Pair: Int -> Int -> Pair"]
    for i in range(1024):
        body = "x" if i == 0 else f"f{i-1} (Pair y x)"
        lines.extend(["  #[inline(never)]", f"  f{i}: Pair -> Int",
                      f"  f{i} p = case p of", f"    Pair x y -> {body}"])
    lines.extend(["  main: Int", "  main = f1023 (Pair 1 2)"])
    (workers / "Main.cinch").write_text("\n".join(lines) + "\n")

    lines = ["module Main", "  import data/list (List)"]
    for i in range(32):
        lines.append(f"  import M{i}")
        (folds / f"M{i}.cinch").write_text(
            f"module M{i}\n  export c{i}\n  c{i}: Int\n  c{i} = {i}\n"
        )
    for i in range(256):
        lines.extend([f"  f{i}: List Int", f"  f{i} = [1, 2, 3]"])
    lines.extend(["  main: Int", "  main = 0"])
    (folds / "Main.cinch").write_text("\n".join(lines) + "\n")


def tag_map_sites(objects, directory, *, parallel=False):
    # Tag all the requested entries in a shard in one objcopy invocation.
    entries = [("cinch_par_map_array", "parMap")]
    if parallel:
        entries.extend([("cinch_par_both", "parBoth"), ("cinch_par_tabulate", "parTabulate")])
    sites = []
    for i, obj in enumerate(objects):
        data = obj.read_bytes()
        module = obj.parent.parent.name.replace("__", "/") if obj.parent.name.startswith("objects.") else "other"
        flags = []
        for symbol, label in entries:
            if symbol.encode() + b"\0" not in data:
                continue
            tag = f"{i}_{label}" if parallel else str(i)
            site = json.dumps(f"{module}/{label}" if parallel else module)
            flags.extend(["--redefine-sym", f"{symbol}=cinch_map_site_{tag}"])
            if symbol == "cinch_par_map_array":
                sites.append(f"MAP_SITE({tag}, {site})\n")
            else:
                sites.append(f"PAR_SITE({tag}, {site}, {symbol})\n")
        if flags:
            tagged = directory / f"site-{i}.o"
            subprocess.run(["objcopy", *flags, obj, tagged], check=True)
            objects[i] = tagged
    (directory / "map-sites.h").write_text("".join(sites))


def _is_bitcode(path):
    try:
        with open(path, "rb") as f:
            return f.read(4) == b"BC\xc0\xde"
    except OSError:
        return False


def build_map_probe(compiler, directory, *, timeline=False, parallel=False):
    """Relink a modular bootstrap stage temporarily, keeping the stage untouched."""
    import shutil
    stage = compiler.parent
    if compiler.name != "cinch" or not (stage / "link-objects.json").is_file():
        raise ValueError(f"--map-times requires a modular bootstrap stage: {compiler}")
    link = json.loads((stage / "link-objects.json").read_text())
    base = json.loads((stage / "base-objects.json").read_text())
    directory.mkdir()
    objects = [stage / obj for obj in link["objects"]]
    uses_lto = any(_is_bitcode(o) for o in objects[:16])
    flags = []
    if timeline or parallel:
        if uses_lto:
            (directory / "map-sites.h").write_text("")
        else:
            tag_map_sites(objects, directory, parallel=parallel)
        flags = ["-DCINCH_MAP_TIMELINE", "-I", directory]
    lto_flags = []
    if uses_lto:
        lto_flags.append("-flto=thin")
        if shutil.which("ld.lld"):
            lto_flags.append("-fuse-ld=lld")
    probe = directory / "cinch"
    (directory / "base.cpk").symlink_to(stage / "base.cpk")
    subprocess.run([
        os.environ.get("CINCH_CLANG", "clang"), "-O2", *lto_flags, "-no-pie", "-Wl,--gc-sections",
        *flags, *objects,
        Path(__file__).with_name("data") / "compiler-map-times.c",
        "-Wl,--wrap=cinch_par_map_array", "-Wl,--wrap=cinch_slots_ensure_unique",
        "-Wl,--wrap=cinch_bytes_ensure_unique",
        base["object"], base["runtime_archive"],
        "-o", probe, "-ldl", "-lpthread", "-lm",
    ], check=True)
    return probe


def run(compiler, directory, mode, instrument, workers=None, *, map_times=False, intervals=None):
    env = os.environ.copy()
    options = []
    if workers is not None:
        env["CINCH_THREADS"] = str(workers)
        options = ["--jobs", str(workers)]
    for flag in ("CINCH_ALLOC_STATS", "CINCH_LEAK_CHECK"):
        if instrument:
            env[flag] = "1"
        else:
            env.pop(flag, None)
    artifact = directory / ("out.cpk" if mode == "--emit-interfaces" else "out")
    artifact.unlink(missing_ok=True)
    diagnostics = directory / "out.diagnostics"
    diagnostics.unlink(missing_ok=True)
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.perf_counter()
    result = subprocess.run(
        [compiler, mode, *options, "Main.cinch", "out"], cwd=directory, env=env,
        capture_output=True, text=True,
    )
    wall = time.perf_counter() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    cpu = after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime
    if result.returncode:
        detail = diagnostics.read_text() if diagnostics.exists() else ""
        raise RuntimeError(f"{compiler} {mode} exited {result.returncode}\n"
                           f"{result.stdout}{result.stderr}{detail}")
    if not instrument:
        elapsed = wall * 1000, cpu * 1000
        if not map_times:
            return elapsed
        match = re.search(r"^cinch-maps: (\d+) (\d+) (\d+)$", result.stderr, re.MULTILINE)
        if not match:
            raise RuntimeError(f"missing parallel timing report from {compiler}")
        calls, map_ns, cpu_ns = map(int, match.groups())
        if intervals is not None:
            rows = re.findall(r"^cinch-interval: (\S+) (\d+) (\d+) (\d+) (\d+)$",
                              result.stderr, re.MULTILINE)
            if rows and (len(rows) != calls + 1 or rows[-1][0] != "end"):
                raise RuntimeError(f"incomplete parallel timeline from {compiler}")
            intervals.append(rows)
        # Subtract within each sample before taking medians. Outside time
        # includes process startup, teardown and other forms of parallelism.
        return (*elapsed, calls, map_ns / 1e6, cpu_ns / 1e6,
                elapsed[0] - map_ns / 1e6, elapsed[1] - cpu_ns / 1e6)
    if not re.search(r"cinch-leak: .*leaked=0\b", result.stderr):
        raise RuntimeError(f"missing clean leak report from {compiler}\n{result.stderr}")
    stats = re.search(r"cinch-alloc: blocks=(\d+) bytes=(\d+) peak=(\d+)", result.stderr)
    if not stats:
        raise RuntimeError(f"missing allocation statistics from {compiler}")
    output = artifact.read_bytes() if mode != "--check" else None
    if output == b"":
        raise RuntimeError(f"empty output from {compiler}")
    if map_times:
        slots = re.search(r"^cinch-slots: (\d+) (\d+)$", result.stderr, re.MULTILINE)
        if not slots:
            raise RuntimeError(f"missing slot replacement report from {compiler}")
        copies = re.search(r"^cinch-bytes: (\d+) (\d+)$", result.stderr, re.MULTILINE)
        if not copies:
            raise RuntimeError(f"missing buffer copy report from {compiler}")
        return slots.groups() + copies.groups(), output
    return stats.groups(), output


def print_intervals(samples, *, parallel=False):
    metric = "parallel" if parallel else "map"
    if not any(samples):
        return
    sites = [row[0] for row in samples[0]]
    if any([row[0] for row in sample] != sites for sample in samples[1:]):
        print(f"    {metric} order varied across samples, skipping interval medians")
        return
    for site, rows in zip(sites, zip(*samples)):
        _, *columns = zip(*rows)
        gap, gap_cpu, wall, cpu = (statistics.median(map(int, col)) / 1e6 for col in columns)
        detail = "" if site == "end" else f" {metric}_ms={wall:.2f} {metric}_cpu_ms={cpu:.2f}"
        print(f"    {site} gap_ms={gap:.2f} gap_cpu_ms={gap_cpu:.2f}{detail}", flush=True)


def compare(configs, directory, mode, samples, probes, *, parallel=False):
    counts = {}
    copy_counts = {}
    for compiler, workers in configs:
        stats, output = run(compiler, directory, mode, True, workers)
        if compiler in probes:
            copies, probe_output = run(probes[compiler], directory, mode, True, workers,
                                       map_times=True)
            copy_counts[compiler, workers] = copies
            if probe_output != output:
                raise RuntimeError(f"{mode} probe output differs for {compiler} workers={workers}")
        if not counts:
            reference = output
        elif output != reference:
            raise RuntimeError(f"{mode} output differs for {compiler} workers={workers} "
                               f"compared with {configs[0]}")
        counts[compiler, workers] = stats
    timings = {config: [] for config in configs}
    intervals = {config: [] for config in configs}
    for i in range(samples):
        # Reverse each pair and rotate its starting point so three or more
        # configurations don't always leave the same worker count in the middle.
        offset = (i // 2) % len(configs) if len(configs) > 2 else 0
        order = configs[offset:] + configs[:offset]
        for compiler, workers in (order if i % 2 == 0 else reversed(order)):
            timings[compiler, workers].append(run(
                probes.get(compiler, compiler), directory, mode, False, workers,
                map_times=compiler in probes, intervals=intervals[compiler, workers]))
    medians = {k: tuple(map(statistics.median, zip(*v))) for k, v in timings.items()}
    for compiler, workers in configs:
        blocks, size, peak = counts[compiler, workers]
        wall, cpu, *maps = medians[compiler, workers]
        detail = ""
        if maps:
            calls, inside, inside_cpu, outside, outside_cpu = maps
            replacements, elements, buffers, copied = copy_counts[compiler, workers]
            metric = "parallel" if parallel else "map"
            count = "parallel_calls" if parallel else "maps"
            detail = (f" {count}={calls:g} {metric}_ms={inside:.2f} {metric}_cpu_ms={inside_cpu:.2f}"
                      f" outside_ms={outside:.2f} outside_cpu_ms={outside_cpu:.2f}"
                      f" slot_replacements={replacements} slot_elements={elements}"
                      f" cow_buffers={buffers} cow_bytes={copied}")
        label = "" if workers is None else f" workers={workers}"
        if workers is not None and (compiler, 1) in medians:
            label += f" speedup={medians[compiler, 1][0] / wall:.2f}x"
        print(f"  {compiler}{label} wall_ms={wall:.2f} cpu_ms={cpu:.2f} "
              f"blocks={blocks} bytes={size} peak={peak}{detail}", flush=True)
        print_intervals(intervals[compiler, workers], parallel=parallel)


def positive(value):
    number = int(value)
    if number <= 0:
        raise argparse.ArgumentTypeError("expected a positive integer")
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compilers", nargs="*", type=Path)
    parser.add_argument("--write-seed-inputs", type=Path, metavar="NEW_DIRECTORY",
                        help="generate seed workloads for separate profiling")
    parser.add_argument("--map-times", action="store_true",
                        help="time a relinked Linux stage inside and outside outer parMap calls")
    timelines = parser.add_mutually_exclusive_group()
    timelines.add_argument("--parallel-timeline", action="store_true",
                           help="include outer parMap, parBoth and parTabulate sites and gaps (Linux, needs objcopy)")
    timelines.add_argument("--map-timeline", action="store_true",
                           help="include outer map sites and intervening gaps (implies --map-times, needs objcopy)")
    parser.add_argument("--workers", nargs="+", type=positive,
                        help="set both --jobs and CINCH_THREADS for each worker count")
    parser.add_argument("--case", choices=["all", "ir", "fanout", "layout", "nested"], default="all",
                        help="select the full suite, wide and typed IR, independent calls, record layouts, or nested Boxed chains")
    parser.add_argument("--samples", type=positive, default=5)
    parser.add_argument("--widths", nargs="+", type=positive, default=[256, 512, 1024])
    parser.add_argument("--array-size", type=positive, default=67108865)
    parser.add_argument("--types", type=positive, default=256)
    parser.add_argument("--branches", type=positive, default=8)
    parser.add_argument("--families", type=positive, default=32)
    args = parser.parse_args()
    if args.write_seed_inputs:
        seed_inputs(args.write_seed_inputs)
        if not args.compilers:
            return
    if not args.compilers:
        parser.error("provide a self-hosted compiler or --write-seed-inputs")
    if args.map_timeline or args.parallel_timeline:
        args.map_times = True
    if args.map_times and sys.platform != "linux":
        parser.error("--map-times requires Linux with linker --wrap support")
    compilers = [path.resolve(strict=True) for path in args.compilers]
    configs = [(c, n) for c in compilers for n in (args.workers or [None])]
    if len(set(configs)) != len(configs):
        parser.error("provide distinct compiler paths and worker counts")
    with tempfile.TemporaryDirectory() as work:
        directory = Path(work)
        source = directory / "Main.cinch"
        probes = {}
        if args.map_times:
            for i, compiler in enumerate(compilers):
                probes[compiler] = build_map_probe(compiler, directory / f"probe-{i}", timeline=args.map_timeline,
                                                   parallel=args.parallel_timeline)

        def measure(mode):
            compare(configs, directory, mode, args.samples, probes, parallel=args.parallel_timeline)

        def layouts():
            for values in sorted({0, 1, args.types // 2, args.types}):
                source.write_text(layout_module(args.types, values))
                print(f"{values} of {args.types} records by value --emit-ir-only", flush=True)
                measure("--emit-ir-only")

        def nested():
            for families in (0, args.families):
                source.write_text(representation_module(families))
                print(f"{families} type families, 64 functions --emit-ir-only", flush=True)
                measure("--emit-ir-only")

        if args.case == "layout":
            layouts()
            return
        if args.case == "nested":
            nested()
            return
        if args.case in ("fanout", "all"):
            source.write_text(backend_module(args.types, fanout=True))
            print(f"{args.types} independent calls --emit-ir-only", flush=True)
            measure("--emit-ir-only")
            workers = set(re.findall(rb'^define .*@"cinch\.typed\.m\.Main\.f(\d+)[#"]',
                                     (directory / "out").read_bytes(), re.MULTILINE))
            if len(workers) != args.types:
                raise RuntimeError(f"expected {args.types} distinct functions, got {len(workers)}")
            if args.case == "fanout":
                return
        for count in args.widths:
            source.write_text(wide_module(count))
            for mode in (["--emit-ir-only"] if args.case == "ir" else ["--check", "--emit-interfaces"]):
                print(f"{count} exported functions {mode}", flush=True)
                measure(mode)
        source.write_text(backend_module(args.types))
        print(f"{args.types} functions in a typed call chain --emit-ir-only", flush=True)
        measure("--emit-ir-only")
        if args.case == "ir":
            return
        layouts()
        nested()
        for eligible in (True, False):
            source.write_text(forwarding_module(args.branches, eligible))
            print(f"{args.branches} branches, CSR eligible={eligible} --emit-ir-only", flush=True)
            measure("--emit-ir-only")
            if (b"Main.f4#csr" in (directory / "out").read_bytes()) != eligible:
                raise RuntimeError("unexpected register return for forwarding workload")
        source.write_text(array_module(args.array_size))
        print(f"{args.array_size} array elements --emit-interfaces", flush=True)
        measure("--emit-interfaces")


if __name__ == "__main__":
    main()
