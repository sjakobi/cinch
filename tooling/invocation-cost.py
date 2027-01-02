"""Measure checked higher-order call graphs in fresh Stage 3 processes."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


SHAPES = ('chain', 'live', 'diamond', 'opaque-diamond', 'worker-diamond', 'worker-stuck',
          'fanout', 'fanout-live')


def worker_source(depth, stuck):
    # The pending graph has a back edge only in the stuck mutation.
    # Every layer doubles the number of paths to the same worker.
    when_cancelled = 'task0 n' if stuck else '0'
    pieces = ["#[diverges]\ntask0: Runtime r => Nat -> [Cancel r] Int\n"
              f"task0 n = if pollCancel () then {when_cancelled} else task0 n"]
    for i in range(1, depth + 1):
        pieces.append(f"task{i}: Runtime r => Nat -> [Cancel r] Int\n"
                      f"task{i} n = if n == 0 then task{i-1} 1 else task{i-1} 0")
    pieces.append("main: [Async r, Cancel r, IO r] Int\n"
                  f"main = with-background (do {{ _ <- task{depth} 0 ; () }}) 0")
    return "\n\n".join(pieces) + "\n"


def source(depth, shape):
    if shape in ('worker-diamond', 'worker-stuck'):
        return worker_source(depth, shape == 'worker-stuck')

    if shape in ('fanout', 'fanout-live'):
        # The same symbol receives exponentially many distinct actual
        # vectors. The mutation invokes it only at the last leaf.
        flags = [f"b{i}" for i in range(depth)]
        params = " ".join(flags)
        sig = "Bool -> " * depth + "Nat"
        seed = ["#[diverges]", "spin: Nat -> Nat", "spin n = spin n"]
        for i in range(depth + 1):
            rhs = "0"
            if i == 0 and shape == 'fanout-live':
                rhs = "".join(f"if {flag} then 0 else " for flag in flags) + "f 0"
            if i:
                def call(tag):
                    xs = flags[:i-1] + [tag] + flags[i:]
                    return f"step{i-1} f " + " ".join(xs)
                rhs = f"if b{i-1} then {call('True')} else {call('False')}"
            seed.extend([f"step{i}: (Nat -> Nat) -> {sig}", f"step{i} f {params} = {rhs}"])
        seed.extend(["#[deny(undeclared-diverges)]", f"probe: {sig}",
                     f"probe {params} = step{depth} spin {params}", "main: Int", "main = 0"])
        return "\n\n".join(seed) + "\n"

    # Both branches share a callee. The last definition ignores its
    # already evaluated argument. No recursive edge can cut this diamond.
    pattern = "Nat -> Nat"
    seed = ["#[diverges]", "spin: Nat -> Nat", "spin n = spin n",
            "step0: (Nat -> Nat) -> Bool -> Nat",
            "step0 f b = " + {"live": "f 0", "opaque-diamond": "case (b, b) of (x, y) -> 0"}.get(shape, "0")]
    for i in range(1, depth+1):
        call = f"step{i-1} f b"
        rhs = call if shape == 'chain' else f"if b then {call} else {call}"
        seed.extend([f"step{i}: ({pattern}) -> Bool -> Nat", f"step{i} f b = {rhs}"])
    seed.extend(["#[deny(undeclared-diverges)]", "probe: Bool -> Nat",
                 f"probe b = step{depth} spin b", "main: Int", "main = 0"])
    return "\n\n".join(seed) + "\n"


def bench(compiler, interfaces, shape, depth, timeout):
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"Main.cinch"
        path.write_text(source(depth, shape))
        start = time.monotonic()
        command = [compiler, "--check-types", "--interfaces", interfaces, "Main.cinch", "out.ll"]
        with subprocess.Popen(command, cwd=d, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as proc:
            expired = False
            while True:
                pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
                if pid:
                    proc.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() - start > timeout and not expired:
                    proc.kill()
                    expired = True
                time.sleep(.005)
        diag = Path(d) / 'out.ll.diagnostics'
        message = diag.read_text() if diag.exists() else ''
        refusal = {'live': 'undeclared-diverges', 'fanout-live': 'undeclared-diverges',
                   'worker-stuck': 'E-TASK-SHUTDOWN'}.get(shape)
        ok = (proc.returncode > 0 and refusal in message
              if refusal else proc.returncode == 0)
        return dict(shape=shape, depth=depth, success=ok, timeout=expired,
                    cpu=round(usage.ru_utime+usage.ru_stime, 3), rss_kib=usage.ru_maxrss,
                    diagnostic=message[:300] if not ok else '')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('interfaces', type=Path)
    parser.add_argument('--shapes', nargs='+', choices=SHAPES, default=SHAPES)
    parser.add_argument('--depths', type=int, nargs='+', default=[4, 8, 12, 16, 20])
    parser.add_argument('--timeout', type=float, default=30)
    args = parser.parse_args()
    if min(args.depths) < 1:
        parser.error('depths must be positive')
    failed = False
    for shape in args.shapes:
        for depth in args.depths:
            result = bench(args.compiler.resolve(), args.interfaces.resolve(), shape, depth, args.timeout)
            print(json.dumps(result), flush=True)
            failed |= not result['success']
            if result['timeout']:
                break
    if failed:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
