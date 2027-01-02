"""Compare short FIFO, MPMC, stack and stealing workloads with matched job counts."""
import argparse
import json
import os
from pathlib import Path
import random
import subprocess

from run import HERE, LANGUAGES, REGIMES, build_native, build_rust, digest, sample_times, source_hashes


def plans(count):
    # Every ticket in [1,count] is sent and received once. Each worker
    # gets (role, first ticket, number of operations, local pop quota).
    fifo, send, receive, stack, owner, thief = range(6)
    for depth in (1, 2, 4, 8, 12):
        yield f"fifo-{depth}", depth, False, [(fifo, 1, count, 0)]
    for p, c in ((1, 2), (2, 1), (1, 3), (2, 2), (3, 1)):
        producers = [(send, i * (count // p) + 1, count // p, 0) for i in range(p)]
        consumers = [(receive, 0, count // c, 0)] * c
        yield f"mpmc-{p}p-{c}c", 8, False, producers + consumers
    for workers, private in REGIMES:
        size = count // workers
        jobs = [(stack, i * size + 1, size, 0) for i in range(workers)]
        yield f"stack-{workers}-{'private' if private else 'shared'}", 8, private, jobs
    for thieves, local in ((1, 0), (2, 0), (3, 0), (1, count // 2), (2, count // 2)):
        jobs = [(owner, 1, count, local)] + [(thief, 0, (count - local) // thieves, 0)] * thieves
        yield f"steal-{thieves}-{'mixed' if local else 'remote'}", 8, False, jobs


def build_references(out, rigtorp, boost, taskflow):
    subprocess.run(["clang++", "-std=c++20", "-O3", "-DNDEBUG", "-pthread",
                    "-I", rigtorp, "-I", boost, "-I", taskflow, HERE / "deque.cpp",
                    "config.o", "window.o", "deque.o", "-o", "cpp"],
                   check=True, cwd=out, timeout=600)
    build_rust(out, "deque", "deque-reference", extra=("deque.o",))


def samples(out, count, runs):
    rng = random.Random(675)
    for key, depth, private, jobs in plans(count):
        workers = str(len(jobs))
        env = dict(os.environ, CINCH_THREADS=workers, WORD_THREADS=workers,
                   WORD_CASE=str(depth), WORD_COUNT=str(count), WORD_PRIVATE=str(int(private)))
        for i, job in enumerate(jobs):
            env[f"JOB_{i}"] = " ".join(map(str, job))
        sample_times(out, key, env, rng, runs, count, "transfers")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("out", type=Path)
    for key in ("rigtorp", "boost", "taskflow"):
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--count", type=int, default=120_000)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    if not 0 < args.count < 2**32 or args.count % 24 or args.runs < 1:
        parser.error("require positive runs and count a positive multiple of 24 below 2^32")
    out, stage = args.out.resolve(), args.stage.resolve()
    out.mkdir(parents=True, exist_ok=False)
    subprocess.run(["clang", "-O2", "-std=c11", "-c", HERE / "deque.c"], cwd=out, check=True)
    build_native(stage, out, "deque", extra=("deque.o",))
    build_references(out, args.rigtorp.resolve(), args.boost.resolve(), args.taskflow.resolve())
    receipt = dict(count=args.count, runs=args.runs, compiler=digest(stage / "cinch"),
                   source=source_hashes("deque"),
                   references={"rust_lock": digest(HERE / "deque/Cargo.lock"),
                               "rigtorp": digest(args.rigtorp / "rigtorp/MPMCQueue.h"),
                               "boost": digest(args.boost / "boost/lockfree/stack.hpp"),
                               "taskflow": digest(args.taskflow / "taskflow/core/tsq.hpp")},
                   binaries={e: digest(out / e) for e in LANGUAGES})
    (out / "config.json").write_text(json.dumps(receipt, indent=2) + "\n")
    samples(out, args.count, args.runs)


if __name__ == "__main__":
    main()
