"""Reproduce the differential probes with a source seed or a packed Stage 3.

Each row runs in its own process. Pass --record for historical compilers.
"""
import argparse
import sys
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from termination_model import worker_progress

CORPUS = Path(__file__).resolve().parents[1] / 'seed/tests/cinch/effect_refinements'
CALLS = {
    'ignore': ('ignore spin 0', True),
    'strict': ('ignore spin (spin 1 1)', False),
    'empty': ('list/foldl spin 0 Nil', True),
    'unknown': ('list/foldl spin 0 xs', False),
    'forward-empty': ('forward spin Nil', True),
    'forward': ('forward spin xs', False),
    'total': ('forward plus xs', True),
    'lambda': ('(\\f -> 0) spin', True),
    'unused': ('let unused = spin in 0', True),
}
UNTIL = {
    'until-empty': (r'fold-until (\a x -> More (spin a x)) 0 Nil', True),
    'until-forward-empty': ('forward spin Nil', True),
    'until-unknown': ('forward spin xs', False),
    'until-strict': ('ignore spin (spin 1 1)', False),
    'until-halt': (r'fold-until (\a x -> if x then Halt a else More (spin a 1)) 0 (Cons True (Cons False Nil))', True),
    'until-discard': (r'fold-until (\a x -> let ignored = spin a 1 in Halt a) 0 (Cons True Nil)', False),
}

# Control graphs for the physical fixtures. Use the independent finite
# oracle to derive the required decisions, including late delivery.
LOOP = ((0,), (0,))
OBSERVED = ((0,), ())
WORKERS = {
    'exit': ([OBSERVED], {0}),
    'discard': ([LOOP], {0}),
    'both': ([LOOP], {0}),
    'absent': ([LOOP], set()),
    'alias': ([((1,), ()), ((0,), (0,))], {0}),
    'hidden': ([((1,), ()), ((1,), (1,))], {0}),
    'cleanup': ([((0,), (1,)), ((), ())], {0}),
    'inverted': ([((), (0,))], {0}),
    'stuck': ([((0,), (1,)), ((1,), (1,))], {0}),
    'unrelated': ([LOOP], set()),
}


def fixture(name):
    return (CORPUS / (name + '.cinch')).read_text()


def run(args, name, body):
    stage = bool(args.interfaces)
    if name in WORKERS:
        worker, poll = fixture('worker_stage' if stage else 'worker_seed').split('-- poll')
        worker = worker.replace('{{launch}}', fixture('scope_background').strip())
        source = worker.replace('{{body}}', fixture('poll_' + name).replace('{{poll}}', poll.strip()))
    elif name in UNTIL:
        source = fixture('until').replace('{{body}}', body)
    else:
        source = fixture('callback').replace('{{body}}', body)
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / 'Main.cinch'
        path.write_text(source)
        cmd = [args.compiler.resolve()]
        if stage:
            cmd.extend(['--check-types', '--interfaces', args.interfaces.resolve(), path, 'out.ll'])
        else:
            cmd.extend(['check', path])
        start = time.monotonic()
        with (path.parent / 'output').open('w+') as out:
            with subprocess.Popen(cmd, cwd=t, stdout=out, stderr=out) as proc:
                while True:
                    pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
                    if pid:
                        proc.returncode = os.waitstatus_to_exitcode(status)
                        break
                    if time.monotonic() - start > 600:
                        proc.kill()
                        raise TimeoutError(name)
                    time.sleep(.005)
            out.seek(0)
            diag = Path(t) / 'out.ll.diagnostics'
            message = diag.read_text() if diag.exists() else out.read()
        return dict(case=name, frontend='stage' if stage else 'seed',
                    status=proc.returncode, elapsed=round(time.monotonic()-start, 3),
                    cpu=round(usage.ru_utime+usage.ru_stime, 3),
                    rss_kib=usage.ru_maxrss, diagnostic=message.strip()[:600])


def runtime(args):
    """Run the actual linked callbacks and cleanup with an external watchdog."""
    config = args.objects.resolve()
    objects = json.loads(config.read_text())
    root = CORPUS.parents[3]
    fold = root / 'packages/stdlib/stream/fold.cinch'
    callbacks = CORPUS.parent / 'fold_loops/row_polymorphic.cinch'
    cleanup = CORPUS.parent / 'using_resources/using_releases_before_cancelled_task_is_joined.cinch'
    programs = {
        'callbacks': (f'-- source: stream/fold.cinch\n{fold.read_text()}\n-- source: Main.cinch\n'
                      + callbacks.read_text(), 0, 'xyxxxyxx'),
        'cleanup': (cleanup.read_text(), 7, ''),
    }
    for name, (source, status, stdout) in programs.items():
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            (folder / 'Main.cinch').write_text(source)
            command = [args.compiler.resolve(), '--emit-ir', '--interfaces', args.interfaces.resolve(),
                       '--objects', config, 'Main.cinch', 'out.ll']
            emitted = subprocess.run(command, cwd=work, timeout=300)
            if emitted.returncode:
                diagnostics = folder / 'out.ll.diagnostics'
                raise RuntimeError(diagnostics.read_text() if diagnostics.exists() else name)
            for opt in ('-O0', '-O2'):
                subprocess.run(['clang', opt, 'out.ll', objects['object'], objects['runtime_archive'],
                                '-lm', '-ldl', '-lpthread', '-o', 'run'], check=True, cwd=work, timeout=120)
                for threads in (1, 4):
                    result = subprocess.run(['./run'], cwd=work, text=True, capture_output=True,
                                            env=dict(os.environ, CINCH_THREADS=str(threads)), timeout=20)
                    print(json.dumps(dict(case=name, opt=opt, threads=threads, status=result.returncode,
                                          stdout=result.stdout)), flush=True)
                    if (result.returncode, result.stdout) != (status, stdout):
                        raise RuntimeError(f'{name} {opt} {threads} threads: {result.stderr}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('--interfaces', type=Path)
    parser.add_argument('--record', action='store_true')
    parser.add_argument('--case', action='append')
    parser.add_argument('--compare', type=Path, help='JSONL from --record on the same frontend')
    parser.add_argument('--objects', type=Path, help='run the Linux runtime matrix using base-objects.json')
    args = parser.parse_args()
    if args.objects:
        if not args.interfaces:
            parser.error('--objects needs --interfaces')
        return runtime(args)
    prior = {}
    if args.compare:
        prior = {row['case']: row for row in map(json.loads, args.compare.read_text().splitlines())}
    reports = []
    failed = []
    cases = {**CALLS, **UNTIL}
    for name, (graph, yields) in WORKERS.items():
        _, cooperates, stops = worker_progress(graph, yields)
        cases[name] = (None, cooperates and stops)
    for name in args.case or cases:
        body, expect = cases[name]
        report = run(args, name, body)
        if name in WORKERS:
            report['total'], report['cooperates'], report['shutdown'] = worker_progress(*WORKERS[name])
        report['expected'] = 'accept' if expect else 'refuse'
        if name in prior:
            old = prior[name]
            if old['frontend'] != report['frontend']:
                parser.error('reference and candidate use different frontends')
            report['baseline_status'] = old['status']
            report['decision_changed'] = (old['status'] == 0) != (report['status'] == 0)
        reports.append(report)
        print(json.dumps(report), flush=True)
        needle = 'shutdown' if name in WORKERS else 'undeclared-diverges'
        if expect != (report['status'] == 0) or (not expect and needle not in report['diagnostic']):
            failed.append(name)
    paired = [r for r in reports if 'baseline_status' in r]
    if paired:
        def metrics(rows):
            return dict(cpu=round(sum(r['cpu'] for r in rows), 3),
                        peak_rss_kib=max(r['rss_kib'] for r in rows),
                        refused=sum(r['status'] != 0 for r in rows))
        print(json.dumps(dict(cases=len(paired), baseline=metrics([prior[r['case']] for r in paired]),
                              candidate=metrics(paired),
                              changed=[r['case'] for r in paired if r['decision_changed']])),
              file=sys.stderr)
    if failed and not args.record:
        raise SystemExit('unexpected decisions or diagnostics for ' + ', '.join(failed))


if __name__ == '__main__':
    main()
