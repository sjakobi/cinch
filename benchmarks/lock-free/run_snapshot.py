"""Compare immutable snapshot reads and publication with ArcSwap and atomic shared_ptr."""
import argparse
import json
import os
from pathlib import Path
import random
import subprocess

from run import HERE, LANGUAGES, build_native, build_rust, digest, sample_times, source_hashes


def build_references(out):
    subprocess.run(["clang++", "-std=c++20", "-O3", "-pthread", HERE / "snapshot.cpp",
                    "config.o", "window.o", "-o", "cpp"], cwd=out, check=True, timeout=600)
    build_rust(out, "snapshot", "snapshot-reference")


def samples(out, count, runs):
    rng = random.Random(675)
    for readers, writers in [(1, 0), (2, 0), (4, 0), (1, 1), (3, 1)]:
        workers = readers + writers
        env = dict(os.environ, CINCH_THREADS=str(workers), WORD_THREADS=str(workers),
                   WORD_CASE=str(writers), WORD_COUNT=str(count))
        key = f"snapshot-{readers}r-{writers}w"
        sample_times(out, key, env, rng, runs, workers * count, "operations")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--count", type=int, default=100_000)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    if not 0 < args.count < 2**63 or args.runs < 1:
        parser.error("require positive runs and count in [1, 2^63)")
    out, stage = args.out.resolve(), args.stage.resolve()
    out.mkdir(parents=True, exist_ok=False)
    build_native(stage, out, "snapshot")
    build_references(out)
    receipt = dict(count=args.count, runs=args.runs, compiler=digest(stage / "cinch"),
                   source=source_hashes("snapshot"),
                   references={"arc_swap_lock": digest(HERE / "snapshot/Cargo.lock")},
                   binaries={e: digest(out / e) for e in LANGUAGES})
    (out / "config.json").write_text(json.dumps(receipt, indent=2) + "\n")
    samples(out, args.count, args.runs)


if __name__ == "__main__":
    main()
