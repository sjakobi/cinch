from collections import Counter
from contextlib import contextmanager, redirect_stdout
import io
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench_compiler_throughput as bench


class ThroughputTests(unittest.TestCase):
    def test_rejects_transitive_dependencies_before_starting_servers(self):
        files = {"first.cinch": b"import bridge", "bridge.cinch": b"import other",
                 "other.cinch": b""}
        with patch.object(bench, "MODULES", ["first", "other"]), \
                patch.object(bench, "stage_sources", return_value=files), \
                patch.object(bench, "server") as server:
            with self.assertRaisesRegex(RuntimeError, "first.cinch depends"):
                bench.benchmark(Path("."), [1, 2], 1)
            server.assert_not_called()

    def test_warms_each_process_then_issues_each_module_once_per_round(self):
        names = ["a", "b", "c", "d", "e"]
        files = {name + ".cinch": b"" for name in names}
        calls = []

        @contextmanager
        def server(stage, compiler, workers):
            self.assertEqual(workers, 1)
            log = []
            calls.append(log)
            yield log

        output = io.StringIO()
        with patch.object(bench, "MODULES", names), \
                patch.object(bench, "stage_sources", return_value=files), \
                patch.object(bench, "server", server), \
                patch.object(bench, "request", lambda stage, name, path: (name,)), \
                patch.object(bench, "measure", lambda log, name: log.append(name)), \
                redirect_stdout(output):
            bench.benchmark(Path("."), [1, 3], 3)
        self.assertEqual(len(calls), 3)
        for log in calls:
            self.assertCountEqual(log[:len(names)], names)
        counts = Counter(name for log in calls for name in log[len(names):])
        self.assertEqual(counts, {name: 6 for name in names})
        self.assertIn("servers=3", output.getvalue())

    def test_baseline_pairs_like_counts_and_reverses_the_build_order(self):
        old, new = Path("old"), Path("stage/cinch")
        rounds = []

        @contextmanager
        def server(stage, compiler, workers):
            yield compiler

        def timed(pool, handles, inputs):
            self.assertEqual(len(set(handles)), 1)
            rounds.append((handles[0], len(handles)))
            return 1.0

        with patch.object(bench, "MODULES", ["a", "b"]), \
                patch.object(bench, "stage_sources", return_value={"a.cinch": b"", "b.cinch": b""}), \
                patch.object(bench, "server", server), \
                patch.object(bench, "request", return_value=()), \
                patch.object(bench, "measure"), \
                patch.object(bench, "timed_round", timed), redirect_stdout(io.StringIO()):
            bench.benchmark(Path("stage"), [1, 2], 2, baseline=old)
        self.assertEqual(rounds, [(old, 1), (new, 1), (old, 2), (new, 2),
                                  (new, 2), (old, 2), (new, 1), (old, 1)])
