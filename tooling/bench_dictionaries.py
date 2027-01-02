"""Measure dictionary specialization with two Stage 3 compilers and hand-written controls."""
import argparse
import json
from math import comb
import os
from pathlib import Path
import random
from statistics import median
import subprocess
import tempfile
import time

from callback_benchmark import CLANG, ROOT, digest, run, text_bytes


def algorithm(case, generic, n):
    # A non-linear recurrence keeps the monomorphic loop from collapsing to
    # a closed form. Check the full final word against an independent oracle.
    value = 0
    for _ in range(n):
        value = (value * value + 3) % (1 << 64)
    if value >= 1 << 63:
        value -= 1 << 64
    nested = case == "nested"
    ty = "Box (Box I64)" if nested else "I64"
    token = "(Wrap (Wrap (3: I64)))" if nested else "(3: I64)"
    param = "forall a. Step a => a" if generic else ty
    src = "import data/machine\n\n"
    if nested:
        src += "data Box a | Wrap a\n\n"
    if generic:
        src += """signature Step a
  step: a -> I64 -> I64

instance Step_I64: Step I64
  step k x = wrapping-add-i64 (wrapping-mul-i64 x x) k

"""
        if nested:
            src += """instance Step_Box: Step a => Step (Box a)
  step (Wrap inner) x = step inner x

"""
    else:
        arg = "(Wrap (Wrap k))" if nested else "k"
        src += f"""step: {ty} -> I64 -> I64
step {arg} x = wrapping-add-i64 (wrapping-mul-i64 x x) k

"""
    target = "step"
    if case == "chain":
        for i in range(10):
            src += f"""#[noinline]
link{i}: {param} -> I64 -> I64
link{i} token x = {target} token x

"""
            target = f"link{i}"
    workers = ["loop"]
    if case == "mutual":
        workers.append("alternate")
    elif case == "cycle":
        workers.extend(f"phase{i}" for i in range(1, 8))
    for name, successor in zip(workers, workers[1:] + workers[:1]):
        src += f"""#[noinline]
#[diverges]
{name}: {param} -> I64 -> I64 -> I64
{name} token n x =
  if n == 0 then x
  else {successor} token (wrapping-sub-i64 n 1) ({target} token x)

"""
    return src + f"""#[diverges]
main: Int
main = if loop {token} {n} 0 == ({value}: I64) then 0 else 1
"""


def atomic(generic, n, workers, mode="provider", window=None, module_path="effect/concurrent/atomic"):
    src = "import data/machine\n"
    if mode == "provider":
        src += f"import {module_path} as atomic\nimport {module_path} (Relaxed)\n"
    else:
        # Keep the library implementations verbatim, omitting only the
        # module declarations and imports already provided by this client.
        library = (ROOT / "packages/stdlib/effect/concurrent/atomic.cinch").read_text()
        if mode == "source":
            src += "\n".join(line for line in library.splitlines()
                             if not line.startswith(("import ", "export ")))
        else:
            # Isolate borrowing and instruction selection from wrapper layout.
            src += "\n".join(line for line in library.splitlines()
                             if line.startswith("foreign import ") and
                             any(op in line for op in ("atomicLoad", "atomicFetchAdd", "atomicNew")))
            if generic:
                src += """

signature Add a
  add: AtomicCell -> a -> I64 -> [MVar] I64

instance Add_I64: Add I64
  add cell delta order = cell-fetch-add cell delta order
"""
    module = "atomic/" if mode == "provider" else ""
    if mode == "cell":
        cell = param = "AtomicCell"
        prefix, order = "cell-", "0"
        update = "add" if generic else "cell-fetch-add"
        constraint = "Add"
    else:
        cell = module + ("Atomic I64" if generic else "AtomicI64")
        param = module + "Atomic a" if generic else cell
        prefix, order = module + ("" if generic else "i64-"), "Relaxed"
        update = prefix + "fetch-add"
        constraint = module + "Num"
    returned = window == "returned"
    value = "old" if returned else "_"
    previous = "old"
    if returned and generic and mode != "cell":
        src += """

signature Sample a
  as-word: a -> I64

instance Sample_I64: Sample I64
  as-word x = x
"""
        constraint = f"({constraint} a, Sample a)"
        previous = "(as-word old)"
    else:
        constraint += " a"
    ty = f"forall a. {constraint} => {param} -> a" if generic else f"{param} -> I64"
    total_ty = "I64 -> " if returned else ""
    total = " total" if returned else ""
    step = f" (wrapping-add-i64 total {previous})" if returned else ""
    call = f"bump cell (1: I64) {n}" + (" 0" if returned else "")
    src += f"""

#[decreases(n)]
bump: {ty} -> I64 -> {total_ty}[MVar] I64
bump cell delta n{total} =
  if n < 1 then {total.strip() or "0"}
  else do
    {value} <- {update} cell delta {order}
    bump cell delta (wrapping-sub-i64 n 1){step}

"""
    if window:
        src += f"""
foreign import ccall "window_enter" enter: I64 -> [IO] I64
foreign import ccall "window_leave" leave: I64 -> I64 -> [IO] I64
foreign import ccall "window_report" report: I64 -> [IO] I64

timed: {cell} -> [IO, MVar] I64
timed cell = do
  _ <- enter {workers}
  checksum <- {call}
  leave {workers} checksum

"""
        call = "timed cell"
    count = n * workers
    validation = f"actual == {count}"
    report = ""
    if window:
        expected = count * (count - 1) // 2 if returned else 0
        report = f"  verdict <- report {expected}\n"
        validation += " && verdict == 0"
    validation = f"if {validation} then 0 else 1"
    if workers == 1:
        effects = "IO, MVar" if window else "MVar"
        work = f"  _ <- {call}\n"
        check = validation
    else:
        effects = "Async r, Cancel r, IO, MVar"
        handles = "abcd"[:workers]
        result = ", ".join(["I64"] * workers)
        src += f"""#[diverges]
work: forall r. {cell} -> [{effects}] Result LoadError ({result})
work cell = withScope $ \\s -> do
"""
        for handle in handles:
            src += f"  {handle} <- spawn s (\\() -> Ok ({call}))\n"
        src += "  joinAllOrCancel s " + " ".join(handles) + "\n\n"
        work = "  result <- work cell\n"
        check = f"""case result of
    Ok _ -> {validation}
    Err _ -> 2"""
    src += f"""#[diverges]
main: [{effects}] Int
main = do
  cell <- {prefix}new (0: I64)
{work}  actual <- {prefix}load cell {order}
{report}  {check}
"""
    return src


def incremental(work, compiler, flags, source):
    # A real body edit on every timed request, excluding session startup.
    src = work / "Main.cinch"
    edit = source.replace("then 0 else 1", "then 0 else 9")
    assert edit != source
    times = []
    previous = None
    with subprocess.Popen([compiler, "--serve-ir", *flags, src, "edit.ll"], cwd=work,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as proc:
        try:
            if proc.stdout.readline() != "ready\n":
                raise RuntimeError("no --serve-ir handshake")
            for i in range(2):
                src.write_text(edit if i % 2 else source)
                start = time.perf_counter_ns()
                proc.stdin.write("\n")
                proc.stdin.flush()
                if proc.stdout.readline() != "0\n":
                    raise RuntimeError(f"resident compile failed in {work}")
                times.append(time.perf_counter_ns() - start)
                current = (work / "edit.ll").read_bytes()
                if current == previous:
                    raise RuntimeError(f"resident compile ignored body edit in {work}")
                previous = current
        finally:
            proc.stdin.close()
            src.write_text(source)
    if proc.returncode:
        raise RuntimeError("session failed")
    return times[1]


def provider(stage):
    manifest = stage / "base-objects.json"
    cfg = json.loads(manifest.read_text())
    for name in ("object", "metadata"):
        path = stage / "base.cpk" if name == "metadata" else Path(cfg[name])
        if digest(path) != cfg[name + "_sha256"]:
            raise ValueError(f"{path} differs from {manifest}")
    return cfg, ["--interfaces", stage / "base.cpk", "--objects", manifest]


def rebuild_atomic(stage, work):
    # A fresh identity avoids accidentally calling the version in the pin.
    # The compiler produces a complete linked provider and interface pack.
    cfg, flags = provider(stage)
    source = ROOT / "packages/stdlib/effect/concurrent/atomic.cinch"
    module = work / "bench/atomic.cinch"
    module.parent.mkdir(parents=True, exist_ok=True)
    module.write_bytes(source.read_bytes())
    for name in ("library.ll", "library.o", "base.cpk"):
        (work / name).unlink(missing_ok=True)
    start = time.perf_counter_ns()
    run(work, stage / "cinch", "--emit-object", *flags, "bench/atomic.cinch",
        "library.ll", "library.o", "base.cpk")
    elapsed = time.perf_counter_ns() - start
    for name, path in (("object", work / "library.o"), ("metadata", work / "base.cpk")):
        cfg[name], cfg[name + "_sha256"] = str(path), digest(path)
    (work / "base-objects.json").write_text(json.dumps(cfg) + "\n")
    receipt = dict(build_ns=elapsed, compiler=digest(stage / "cinch"),
                   source=digest(module), provider=cfg["object_sha256"])
    (work / "rebuild.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return provider(work)


def build(work, compiler, library, source, extra, row):
    # Keep compiler side outputs (including build/Main.cpk) out of
    # subsequent trials. Move the measured products after both timers stop.
    work.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=work) as trial:
        fresh = Path(trial)
        (fresh / "Main.cinch").write_text(source)
        measure_build(fresh, compiler, library, source, extra, row)
        for name in ("Main.cinch", "bench.ll", "bench.o", "bench", "edit.ll"):
            (fresh / name).replace(work / name)


def measure_build(work, compiler, library, source, extra, row):
    cfg, flags = library
    start = time.perf_counter_ns()
    run(work, compiler, "--emit-ir", "--release", *flags, "Main.cinch", "bench.ll")
    row["emit_ns"].append(time.perf_counter_ns() - start)
    run(work, CLANG, "-O2", "-c", "bench.ll", "-o", "bench.o")
    run(work, CLANG, "bench.o", *extra, cfg["object"], cfg["runtime_archive"],
        "-ldl", "-lpthread", "-lm", "-o", "bench")
    row["clean_ns"].append(time.perf_counter_ns() - start)
    row["edit_ns"].append(incremental(work, compiler, flags, source))


def compile_case(args, case, workers, stages, extra, rng):
    jobs = {}
    items = {}
    path = "bench/atomic" if args.rebuild_atomic else "effect/concurrent/atomic"
    for generic in (True, False):
        source = (atomic(generic, args.count, workers, args.atomic_mode, args.window, path)
                  if case.startswith("atomic") else algorithm(case, generic, args.count))
        for label, (compiler, library) in stages.items():
            key = label + ("-generic" if generic else "-mono")
            jobs[key] = (args.out.resolve() / case / key, compiler, library, source)
            items[key] = dict(clean_ns=[], emit_ns=[], edit_ns=[], samples_ns=[])
    # Each block contains each variant once. Pair raw samples by block.
    for _ in range(args.builds):
        order = list(jobs)
        rng.shuffle(order)
        for key in order:
            build(*jobs[key], extra, items[key])
    for key, (work, compiler, (cfg, _), _) in jobs.items():
        (work / "bench.asm").write_text(run(work, "llvm-objdump", "-d", "bench.o").stdout)
        items[key].update(text_bytes=text_bytes(work), exe_bytes=(work / "bench").stat().st_size,
                          exe_sha256=digest(work / "bench"), client_sha256=digest(work / "bench.o"),
                          provider_sha256=cfg["object_sha256"], metadata_sha256=cfg["metadata_sha256"])
    return items


def paired_change(before, after):
    """Median relative change and a two-sided sign-test interval by round."""
    if len(before) != len(after) or not before or min(before + after) <= 0:
        raise ValueError("paired measurements need equal numbers of positive samples")
    changes = sorted(100 * (y / x - 1) for x, y in zip(before, after))
    result = {"median_pct": median(changes), "n": len(changes)}
    # Under a continuous distribution the number of observations below
    # the true median is Binomial(n, 1/2). Trim symmetric tails only while
    # total excluded mass stays <= 5%. Six pairs is the minimum for a
    # finite interval. Ties give conservative coverage.
    n, tail = len(changes), 0
    for i in range(n // 2):
        tail += comb(n, i)
        if 40 * tail > 2**n:
            break
        result.update(interval_pct=[changes[i], changes[-i - 1]],
                      coverage=1 - 2 * tail / 2**n)
    return result


def compare(items):
    result = {}
    for kind in ("generic", "mono"):
        base, new = items["base-" + kind], items["new-" + kind]
        row = {metric: paired_change(base[metric], new[metric])
               for metric in ("emit_ns", "clean_ns", "edit_ns")}
        row["throughput"] = paired_change(new["samples_ns"], base["samples_ns"])
        row.update({metric: new[metric] - base[metric] for metric in ("text_bytes", "exe_bytes")})
        result[kind] = row
    generic = items["new-generic"]["samples_ns"]
    result["generic_throughput_vs"] = {
        label: paired_change(generic, items[label]["samples_ns"])
        for label in ("new-mono", "rust", "cpp") if label in items
    }
    return result


def main():
    cases = ["recursive", "nested", "chain", "mutual", "cycle", "atomic1", "atomic2", "atomic4"]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--atomic-mode", choices=["provider", "source", "cell"], default="provider")
    parser.add_argument("--window", choices=["discarded", "returned"],
                        help="time synchronized workers using the same clock in all languages")
    providers = parser.add_mutually_exclusive_group()
    providers.add_argument("--own-provider", action="store_true",
                           help="use each compiler's own interfaces, object and runtime")
    providers.add_argument("--rebuild-atomic", action="store_true",
                           help="build a fresh atomic provider with each compiler")
    parser.add_argument("--cases", nargs="+", choices=cases, default=cases)
    parser.add_argument("baseline", type=Path, help="Stage 3 directory with provider")
    parser.add_argument("candidate", type=Path, help="Stage 3 directory")
    parser.add_argument("out", type=Path)
    parser.add_argument("--discard-executables", action="store_true",
                        help="remove each generated client binary after sampling, keeping IR and objects")
    parser.add_argument("--count", type=int, default=2_000_000)
    parser.add_argument("--builds", type=int, default=3)
    parser.add_argument("--runs", type=int, default=7)
    args = parser.parse_args()
    out, base = args.out.resolve(), args.baseline.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if min(args.runs, args.count, args.builds) <= 0:
        parser.error("counts must be positive")
    if args.rebuild_atomic and (args.atomic_mode != "provider" or
                                any(not c.startswith("atomic") for c in args.cases)):
        parser.error("--rebuild-atomic requires provider mode with only atomic cases")
    refs = ROOT / "benchmarks/dictionaries"
    rust_flags, cpp_flags, extra = [], [], []
    if args.window:
        if any(not c.startswith("atomic") for c in args.cases):
            parser.error("--window requires only atomic cases")
        if args.count * max(int(c[-1]) for c in args.cases) > 2**32:
            parser.error("checksum would exceed a signed 64-bit word")
        extra = [out / "window.o"]
        run(out, CLANG, "-std=c11", "-O2", "-c", refs / "window.c", "-o", *extra)
        rust_flags = ["--cfg", "window", "-C", "link-arg=window.o"]
        cpp_flags = ["-DWINDOW", *extra]
        if args.window == "returned":
            rust_flags += ["--cfg", "returned"]
            cpp_flags += ["-DRETURNED"]
    run(out, "rustc", "-O", refs / "atomic.rs", *rust_flags, "-o", "rust")
    run(out, "clang++", "-std=c++17", "-O3", "-pthread", refs / "atomic.cpp", *cpp_flags, "-o", "cpp")
    rng = random.Random(675)
    candidate = args.candidate.resolve()
    stages = {}
    for key, stage in (("base", base), ("new", candidate)):
        if args.rebuild_atomic:
            library = rebuild_atomic(stage, out / "providers" / key)
        else:
            library = provider(stage if args.own_provider else base)
        stages[key] = (stage / "cinch", library)
    config = {key: str(value) if isinstance(value, Path) else value
              for key, value in vars(args).items()}
    config["artifacts"] = {
        label: dict(compiler=digest(compiler), runtime=digest(Path(cfg["runtime_archive"])),
                    provider=cfg["object_sha256"], metadata=cfg["metadata_sha256"],
                    target=cfg["target"])
        for label, (compiler, (cfg, _)) in stages.items()
    }
    config["tools"] = {tool: run(out, tool, "--version").stdout.splitlines()[0]
                       for tool in (CLANG, "clang++", "rustc", "llvm-objdump")}
    (out / "config.json").write_text(json.dumps(config, indent=2) + "\n")
    for case in args.cases:
        workers = int(case[-1]) if case.startswith("atomic") else 1
        items = compile_case(args, case, workers, stages, extra, rng)
        commands = {key: (out / case / key, "./bench") for key in items}
        if case.startswith("atomic"):
            for key in ["rust", "cpp"]:
                items[key] = dict(samples_ns=[])
                commands[key] = (out, "./" + key, str(args.count), str(workers))
        env = dict(os.environ, CINCH_THREADS=str(workers))
        for i in range(args.runs + 1):
            order = list(items)
            rng.shuffle(order)
            for key in order:
                start = time.perf_counter_ns()
                proc = run(*commands[key], env=env)
                elapsed = int(proc.stdout) if args.window else time.perf_counter_ns() - start
                if i:
                    items[key]["samples_ns"].append(elapsed)
        for key, row in items.items():
            row["mops"] = args.count * workers * 1000 / median(row["samples_ns"])
            print(case, key, round(row["mops"], 2), flush=True)
        (out / case / "results.json").write_text(json.dumps(items, indent=2) + "\n")
        (out / case / "comparisons.json").write_text(json.dumps(compare(items), indent=2) + "\n")
        if args.discard_executables:
            for work, exe, *_ in commands.values():
                if exe == "./bench":
                    (work / exe).unlink()


if __name__ == "__main__":
    main()
