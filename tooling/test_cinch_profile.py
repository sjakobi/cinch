"""Small deterministic tests for profiler attribution and the local sink."""

import json
import tempfile
import unittest
from pathlib import Path

from cinch_profile import analyze, costs, report
from cinch_samply import TaskIndex, add_cpu, cpu_only, tail_targets
from profile_compiler import select_cpu_stacks


def event(name, ms, tid=None):
    attrs = [{"key": "thread.id", "value": {"intValue": str(tid)}}] if tid else []
    return {
        "name": "cinch.task." + name,
        "timeUnixNano": str(ms * 1_000_000),
        "attributes": attrs,
    }


def task():
    return {
        "name": "test",
        "traceId": "aa",
        "spanId": "bb",
        "droppedEventsCount": 0,
        "startTimeUnixNano": "0",
        "endTimeUnixNano": "10000000",
        "events": [event("start", 1, 10), event("park", 4), event("resume", 6, 12)],
    }


class CompilerProfileTest(unittest.TestCase):
    def test_partition_by_parallel_runtime_frames(self):
        ordinary = ("entry", "cinch/parse.parse", "allocate")
        initiator = ("entry", "cinch_par_map_array", "cinch/parse.parse")
        worker = ("cinchruntime::par::worker", "cinchruntime::par::run_range", "allocate")
        stacks = {ordinary: 7, initiator: 3, worker: 5}
        self.assertEqual(select_cpu_stacks(stacks, "outside"), {ordinary: 7})
        self.assertEqual(select_cpu_stacks(stacks, "inside"), {initiator: 3, worker: 5})
        self.assertEqual(select_cpu_stacks(stacks, "all"), stacks)


class AttributionTest(unittest.TestCase):
    def index(self, *spans):
        return TaskIndex(spans, [{}, {"traceId": "aa", "spanId": "bb"}])

    def test_migration_and_ambiguous_intervals(self):
        index = self.index(task())
        self.assertEqual(index.lookup(10, 2000000, 3000000), 1)
        self.assertEqual(index.lookup(10, 3000000, 5000000), 0)
        self.assertEqual(index.lookup(10, 7000000, 8000000), 0)
        self.assertEqual(index.lookup(12, 7000000, 8000000), 1)
        self.assertEqual(index.lookup(12, 5999999, 8000000), 0)
        self.assertEqual(index.lookup(12, None, 8000000), 0)
        self.assertEqual(self.index(task(), task()).lookup(10, 2000000, 3000000), 0)

    def test_lost_event_does_not_extend_task_until_exit(self):
        span = task()
        span["droppedEventsCount"] = 1
        self.assertEqual(self.index(span).lookup("12", 7000000, 8000000), 0)

    def test_tail_alias_requires_an_unambiguous_immediate_jump(self):
        source = "_cinch.typed.m.Main.a:\n100 b 0x104\n_cinch.typed.m.Main.b:\n104 add x8, x8, x9\n108 b 0x110\n"
        self.assertEqual(
            tail_targets(source.splitlines(True), 256), {4: "cinch.typed.m.Main.a"}
        )
        shared = source + "_cinch.typed.m.Main.c:\n120 b 0x104\n"
        self.assertIsNone(tail_targets(shared.splitlines(True), 256)[4])

    def test_cpu_only_window_excludes_sampler_startup_even_when_no_sample_lands(self):
        raw = {
            "meta": {
                "startTime": 1000,
                "interval": 1,
                "sampleUnits": {"time": "ms", "threadCPUDelta": "µs"},
            },
            "libs": [],
            "threads": [
                {
                    "pid": "1",
                    "tid": "1",
                    "processStartupTime": 300,
                    "processShutdownTime": 302,
                    "samples": {"time": []},
                }
            ],
        }
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            (directory / "native.json").write_text(json.dumps(raw))
            profile = cpu_only(directory)
            add_cpu(profile, [], directory, None)
            view = analyze(profile, [])
            self.assertEqual(view["duration"], 2000001)
            self.assertFalse(view["signals"]["cpu"]["rows"])

    def test_cpu_uses_deltas_not_wall_weights_and_counts_recursion_once(self):
        raw = {
            "meta": {
                "startTime": 0,
                "interval": 1,
                "sampleUnits": {"time": "ms", "threadCPUDelta": "µs"},
            },
            "libs": [],
        }
        thread = {
            "pid": "1",
            "tid": "10",
            "samples": {
                "time": [2, 3, 5, 6],
                "weight": [9, 2, 1, 7],
                "threadCPUDelta": [0, 800, 200, 0],
                "stack": [1, 1, 1, 1],
            },
            "stackTable": {"frame": [0, 0], "prefix": [None, 0]},
            "frameTable": {"func": [0], "address": [-1]},
            "funcTable": {"resource": [-1], "name": [0]},
            "stringArray": ["Main.spin"],
        }
        raw["threads"] = [thread, dict(thread, pid="2")]
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            (directory / "native.json").write_text(json.dumps(raw))
            profile = cpu_only(directory)
            profile["dictionary"]["linkTable"].append({"traceId": "aa", "spanId": "bb"})
            add_cpu(profile, [task()], directory, None)
            view = analyze(profile, [task()])
            rows = view["signals"]["cpu"]["rows"]
            self.assertEqual([(r[1], r[3]) for r in rows], [(800000, 0), (200000, -1)])
            direct, inclusive = costs(view, "cpu")
            self.assertEqual(direct["Main.spin"], 1000000)
            self.assertEqual(direct, inclusive)

    def test_html_escapes_program_text_and_never_overwrites(self):
        with tempfile.TemporaryDirectory() as root:
            dest = Path(root) / "report.html"
            view = {"service": "</script><script>unexpected()"}
            report(view, dest)
            self.assertNotIn(view["service"], dest.read_text())
            with self.assertRaises(FileExistsError):
                report(view, dest)


if __name__ == "__main__":
    unittest.main()
