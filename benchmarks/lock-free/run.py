"""Measure identical single-word operations on shared and private cells."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import random
import shutil
from statistics import median
import subprocess

HERE = Path(__file__).resolve().parent
MODULES = HERE.parents[1] / "packages/lock-free/src/lock-free"
LANGUAGES = ("native", "rust", "cpp")
CASES = ("counter", "ready", "slots", "mailbox")
REGIMES = ((1, False), (2, False), (4, False), (2, True), (4, True))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def sample_times(out, key, env, rng, runs, count, unit):
    data = {exe: [] for exe in LANGUAGES}
    for trial in range(runs + 1):
        order = list(data)
        rng.shuffle(order)
        for exe in order:
            elapsed = int(subprocess.check_output([out / exe], cwd=out, env=env, timeout=120))
            if elapsed <= 0:
                raise ValueError(f"{exe}: invalid time {elapsed}")
            if trial:
                data[exe].append(elapsed)
    (out / f"{key}.json").write_text(json.dumps(data, indent=2) + "\n")
    for exe, times in data.items():
        print(key, exe, f"{count * 1000 / median(times):.2f} M {unit}/s", flush=True)


def build_rust(out, package, binary, extra=()):
    flags = [part for obj in extra for part in ("-C", f"link-arg={out / obj}")]
    subprocess.run(["cargo", "rustc", "--release", "--locked", "--manifest-path",
                    HERE / package / "Cargo.toml", "--target-dir", out / "target", "--",
                    "-C", f"link-arg={out / 'config.o'}", "-C", f"link-arg={out / 'window.o'}", *flags],
                   check=True, cwd=out, timeout=600)
    shutil.copy(out / "target/release" / binary, out / "rust")


DEPENDENCIES = {
    "word": (), "snapshot": (),
    "spsc": ("word",), "word-map": ("word",), "radix": ("word",), "deque": ("word",),
}


def source_hashes(name):
    return {m: digest(MODULES / f"{m}.cinch") for m in (*DEPENDENCIES[name], name)}


def build_provider(stage, out, name):
    """Compile each dependency and the public module into an interface pack."""
    (out / "lock-free").mkdir()
    manifest = stage / "base-objects.json"
    interfaces = stage / "base.cpk"
    cfg = json.loads(manifest.read_text())
    for module in (*DEPENDENCIES[name], name):
        source = f"lock-free/{module}.cinch"
        (out / source).write_bytes((MODULES / f"{module}.cinch").read_bytes())
        prefix = "library" if module == name else module
        subprocess.run([stage / "cinch", "--emit-object", "--release", "--interfaces", interfaces,
                        "--objects", manifest, source, f"{prefix}.ll", f"{prefix}.o", f"{module}.cpk"],
                       check=True, cwd=out, timeout=600)
        (out / source).unlink()
        interfaces = out / f"{module}.cpk"
        manifest = out / ("objects.json" if module == name else f"{prefix}-objects.json")
        for key, path in (("object", out / f"{prefix}.o"), ("metadata", interfaces)):
            cfg[key], cfg[key + "_sha256"] = str(path), digest(path)
        manifest.write_text(json.dumps(cfg) + "\n")
    return interfaces, manifest, cfg


def build_client(stage, out, provider, client, name, extra=()):
    interfaces, manifest, cfg = provider
    (out / "Main.cinch").write_bytes(client)
    subprocess.run([stage / "cinch", "--emit-ir", "--release", "--interfaces", interfaces,
                    "--objects", manifest, "Main.cinch", f"{name}.ll"], check=True, cwd=out, timeout=600)
    subprocess.run(["clang", "-O2", f"{name}.ll", cfg["object"], *extra, cfg["runtime_archive"],
                    "-ldl", "-lm", "-pthread", "-o", "native"], check=True, cwd=out, timeout=600)


def build_native(stage, out, name, extra=(), client=None):
    subprocess.run(["clang", "-O2", "-std=c11", "-c", HERE / "config.c", HERE.parent / "dictionaries/window.c"],
                   cwd=out, check=True, timeout=600)
    provider = build_provider(stage, out, name)
    if client is None:
        client = (HERE / f"{name}.cinch").read_bytes()
    build_client(stage, out, provider, client, name, ("config.o", "window.o", *extra))


def build(stage, out):
    build_native(stage, out, "word")

    def run(*cmd):
        subprocess.run(cmd, check=True, cwd=out, timeout=600)

    run("clang++", "-std=c++17", "-O3", "-pthread", HERE / "word.cpp", "config.o",
        "window.o", "-o", "cpp")
    run("rustc", "-O", HERE / "word.rs", "-C", "link-arg=config.o", "-C", "link-arg=window.o",
        "-o", "rust")


def samples(out, count, runs):
    rng = random.Random(675)
    for mode, name in enumerate(CASES):
        for threads, private in REGIMES:
            env = dict(os.environ, CINCH_THREADS=str(threads), WORD_CASE=str(mode),
                       WORD_THREADS=str(threads), WORD_COUNT=str(count), WORD_PRIVATE=str(int(private)))
            key = f"{name}-{threads}-{'private' if private else 'shared'}"
            data = {exe: [] for exe in ("native", "cpp", "rust")}
            for trial in range(runs + 1):
                order = list(data)
                rng.shuffle(order)
                for exe in order:
                    output = subprocess.check_output([out / exe], cwd=out, env=env, text=True, timeout=120)
                    successes, ns = map(int, output.split())
                    if not (0 < successes <= count * threads and ns > 0):
                        raise ValueError(f"{key} {exe}: invalid output {output}")
                    if trial:
                        data[exe].append(dict(successes=successes, ns=ns))
            (out / f"{key}.json").write_text(json.dumps(data, indent=2) + "\n")
            for exe, trials in data.items():
                attempts = median(count * threads * 1000 / t["ns"] for t in trials)
                wins = median(t["successes"] * 1000 / t["ns"] for t in trials)
                print(key, exe, f"{attempts:.2f} M attempts/s, {wins:.2f} M successes/s", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--count", type=int, default=1_000_000)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    if not 0 < args.count < 2**61 or args.runs < 1:
        parser.error("require positive runs and count in [1, 2^61)")
    out, stage = args.out.resolve(), args.stage.resolve()
    out.mkdir(parents=True, exist_ok=False)
    build(stage, out)
    receipt = dict(count=args.count, runs=args.runs, compiler=digest(stage / "cinch"),
                   source=source_hashes("word"), binaries={e: digest(out / e) for e in ("native", "cpp", "rust")})
    (out / "config.json").write_text(json.dumps(receipt, indent=2) + "\n")
    samples(out, args.count, args.runs)


if __name__ == "__main__":
    main()
