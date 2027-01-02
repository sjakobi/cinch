"""Build and leak-check the package tests with a self-hosted compiler on Linux."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from run import DEPENDENCIES, MODULES, build_client, build_provider

TESTS = MODULES.parents[1] / "tests"
SUITES = {
    "word": ("word", "contention", "mailbox"),
    "spsc": ("spsc",),
    "word-map": ("word_map",),
    "deque": ("deque",),
    "radix": ("radix",),
    "snapshot": ("snapshot",),
}


def check(stage, module, repeats):
    tests = SUITES[module]
    with tempfile.TemporaryDirectory() as work:
        root = Path(work).resolve()
        provider = build_provider(stage, root, module)
        for test in tests:
            client = (TESTS / f"{test}_test.cinch").read_bytes()
            out = root / test
            out.mkdir()
            build_client(stage, out, provider, client, "test")
            for workers in (1, 4):
                env = dict(os.environ, CINCH_LEAK_CHECK="1", CINCH_RC_DEBUG="1",
                           CINCH_THREADS=str(workers))
                for _ in range(repeats):
                    trial = subprocess.run([out / "native"], cwd=out, env=env, text=True,
                                           stderr=subprocess.PIPE, timeout=120)
                    if trial.returncode or "leaked=0" not in trial.stderr:
                        raise RuntimeError(f"{test} {workers} workers: {trial.returncode} {trial.stderr}")
            print(f"{test} passed with 1 and 4 workers ({repeats} runs each)", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("--repeats", type=int, default=1)
    parser.add_argument("--modules", nargs="+", choices=list(SUITES), default=list(SUITES))
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("repeats must be positive")
    covered = {f"{test}_test.cinch" for tests in SUITES.values() for test in tests}
    if SUITES.keys() != DEPENDENCIES.keys() or covered != {p.name for p in TESTS.glob("*_test.cinch")}:
        raise ValueError(f"update SUITES for tests under {TESTS}")
    for module in args.modules:
        check(args.stage.resolve(), module, args.repeats)


if __name__ == "__main__":
    main()
