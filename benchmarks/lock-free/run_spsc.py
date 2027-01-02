"""Compare one producer and one consumer at identical usable capacities."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess

from run import HERE, LANGUAGES, build_native, digest, sample_times, source_hashes

CAPACITIES = (1, 8, 64, 1024, 4096)


def source_digest(src):
    h = hashlib.sha256()
    for path in sorted(src.rglob("*.rs")):
        h.update(path.relative_to(src).as_posix().encode() + b"\0")
        h.update(path.read_bytes() + b"\0")
    return h.hexdigest()


def build(stage, out, rtrb, rigtorp):
    def run(*cmd):
        subprocess.run(cmd, check=True, cwd=out, timeout=600)

    header = rigtorp / "rigtorp/SPSCQueue.h"
    sources = {"rtrb": source_digest(rtrb / "src"), "rigtorp": digest(header)}
    build_native(stage, out, "spsc")
    run("clang++", "-std=c++20", "-O3", "-DNDEBUG", "-pthread", "-I", rigtorp,
        HERE / "spsc.cpp", "config.o", "window.o", "-o", "cpp")
    run("rustc", "-O", "--edition=2018", "--crate-name", "rtrb", "--crate-type", "rlib",
        "--cfg", 'feature="std"', rtrb / "src/lib.rs", "-o", "librtrb.rlib")
    run("rustc", "-O", "--edition=2021", "--extern", "rtrb=librtrb.rlib", HERE / "spsc.rs",
        "-C", "link-arg=config.o", "-C", "link-arg=window.o", "-o", "rust")
    return sources


def samples(out, count, runs):
    rng = random.Random(675)
    for capacity in CAPACITIES:
        env = dict(os.environ, CINCH_THREADS="2", WORD_CASE=str(capacity), WORD_COUNT=str(count))
        sample_times(out, f"spsc-{capacity}", env, rng, runs, count, "transfers")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--rtrb", type=Path, required=True, help="unpacked rtrb source directory")
    parser.add_argument("--rigtorp", type=Path, required=True, help="SPSCQueue include directory")
    parser.add_argument("--count", type=int, default=1_000_000)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    if not 0 < args.count < 2**63 or args.runs < 1:
        parser.error("require positive runs and count in [1, 2^63)")
    out, stage = args.out.resolve(), args.stage.resolve()
    out.mkdir(parents=True, exist_ok=False)
    sources = build(stage, out, args.rtrb.resolve(), args.rigtorp.resolve())
    receipt = dict(count=args.count, runs=args.runs, compiler=digest(stage / "cinch"),
                   source=source_hashes("spsc"), references=sources,
                   binaries={e: digest(out / e) for e in LANGUAGES})
    (out / "config.json").write_text(json.dumps(receipt, indent=2) + "\n")
    samples(out, args.count, args.runs)


if __name__ == "__main__":
    main()
