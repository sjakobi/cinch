import csv
import io
import json
import sys
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench_compiler_parsing as bench


class ParserStage(unittest.TestCase):
    def test_missing_local_runtime_never_falls_back_to_the_pin(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            pinned = stage / "pinned.a"
            pinned.touch()
            (stage / "base-objects.json").write_text(json.dumps({
                "object": "base.o", "runtime_archive": str(pinned),
            }))
            with self.assertRaisesRegex(FileNotFoundError, "missing.a"):
                bench.build_probe(stage, stage, {}, runtime_archive=stage / "missing.a")

    def test_local_lexer_preserves_the_pinned_token_module(self):
        source = (bench.ROOT / "compiler/cinch/parse.cinch").read_bytes()
        overrides = bench.lexer_sources(source, bench.ROOT / "packages/stdlib")
        self.assertNotIn("cinch/parse/plain.cinch", overrides)
        plain = (bench.ROOT / "compiler/cinch/parse/plain.cinch").read_bytes()
        overrides = bench.lexer_sources(source, bench.ROOT / "packages/stdlib", plain)
        worker = overrides["cinch/parse/plain.cinch"]
        self.assertIn(b"import local/scan (", worker)
        self.assertIn(b"import text/lex/token (Span)", worker)
        self.assertNotIn(b"import text/lex ", worker)
        parser = overrides["cinch/parse.cinch"]
        self.assertIn(b"import local/scan (", parser)
        self.assertIn(b"import local/scan as lex", parser)
        self.assertIn(b"import text/lex/token (Span)", parser)
        self.assertIn(b"import local/lay as layout", overrides["local/scan.cinch"])
        self.assertIn(b"import text/lex/token ", overrides["local/lay.cinch"])
        with self.assertRaisesRegex(RuntimeError, "could not redirect"):
            bench.lexer_sources(b"", bench.ROOT / "packages/stdlib")

    def test_modular_snapshot_uses_only_manifest_sources_and_orders_shards(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            modules = {"cinch/parse": {"layer_sha256": "p"}, "cinch/ast": {"layer_sha256": "a"}}
            (stage / "modules.json").write_text(json.dumps({"modules": modules}))
            for name in [*modules, "Main", "obsolete"]:
                path = stage / "modules" / name.replace("/", "__") / (name + ".cinch")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(name.encode())
            files = bench.stage_sources(stage)
            self.assertEqual(set(files), {"Main.cinch", "cinch/ast.cinch", "cinch/parse.cinch"})
            self.assertEqual(files["cinch/parse.cinch"], b"cinch/parse")
            objects = ["modules/Main/main.o", "modules/cinch__ast/objects.1/a.o",
                       "modules/cinch__ast/objects.1/b.o", "modules/cinch__parse/objects.1/c.o"]
            link = stage / "link-objects.json"
            link.write_text(json.dumps({"objects": objects}))
            layers, shards = bench.probe_layers(stage, files)
            self.assertEqual([layer["key"] for layer in layers], ["a", "p"])
            self.assertEqual(shards, [stage / name for name in objects[1:]])
            link.write_text(json.dumps({"objects": objects[:-1]}))
            with self.assertRaisesRegex(RuntimeError, "missing stage objects"):
                bench.probe_layers(stage, files)

    def test_missing_stage_reports_requested_path(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(sys, "argv", ["bench", "--stage", tmp]), \
                patch.object(sys, "stderr", io.StringIO()) as errors:
            with self.assertRaises(SystemExit) as result:
                bench.main()
            self.assertEqual(result.exception.code, 2)
            self.assertIn(f"missing compiler snapshot in {tmp}", errors.getvalue())

    def test_legacy_snapshot(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            (stage / "sources/cinch").mkdir(parents=True)
            (stage / "sources/cinch/parse.cinch").write_bytes(b"parser")
            self.assertEqual(bench.stage_sources(stage), {"cinch/parse.cinch": b"parser"})


class ParserTimings(unittest.TestCase):
    def test_shape_bundle_has_matching_and_missing_fields(self):
        sections = bench.shape_bundle().split(b"-- source: ")[1:]
        self.assertEqual(len(sections), 8)
        for section in sections:
            lines = section.splitlines()
            self.assertNotIn(b"import ", section)
            records = [line for line in lines if line.startswith(b"data Config")]
            views = [line for line in lines if b"} -> Int" in line]
            self.assertEqual(len(records), 96)
            self.assertEqual(len(views), 64)
            fields = set(records[0].split(b"{ ")[1].split(b" }")[0].split(b", "))
            requests = [set(line.split(b"{ ")[1].split(b" }")[0].split(b", ")) for line in views]
            self.assertEqual(len(fields), 24)
            self.assertTrue(all(len(view) == 10 for view in requests))
            self.assertEqual(sum(view <= fields for view in requests), 15)

    def test_short_range_exposes_the_expensive_half_to_stealing(self):
        sections = bench.short_range_bundle().split(b"-- source: ")[1:]
        self.assertEqual(len(sections), 8)
        self.assertEqual([s.count(b": Int -> Int") for s in sections], [11000] * 4 + [30] * 4)

    def test_skewed_bundle_keeps_large_files_in_one_count_based_batch(self):
        sections = bench.skewed_bundle().split(b"-- source: ")[1:]
        self.assertEqual(len(sections), 256)
        self.assertEqual([s.splitlines()[0] for s in sections],
                         [f"src/file{i:03d}.cinch".encode() for i in range(256)])
        self.assertGreater(sum(map(len, sections[:32])), 10 * sum(map(len, sections[32:])))

    def measure(self, phases, timed_probe="new", teardown_probe="new", stats=None, maps=None):
        def run(command, *, cwd, **kwargs):
            (cwd / "result.txt").write_text("M 0 15 1\n")
            for key in ("CINCH_ALLOC_STATS", "CINCH_LEAK_CHECK"):
                self.assertEqual(kwargs["env"].get(key), "1" if stats is not None else None)
            if stats is not None:
                return bench.subprocess.CompletedProcess(command, 0, stderr=stats)
            if command == [timed_probe]:
                (cwd / "parse-ns.txt").write_text("125000000")
            if maps and command == ["new"]:
                (cwd / "map-ns.txt").write_text(maps)
            if command == [teardown_probe]:
                (cwd / "teardown-ns.txt").write_text("10000000")

        out = io.StringIO()
        args = Namespace(workers=[1], samples=2, phase_times=phases, alloc_stats=stats is not None,
                         map_times=maps is not None)
        probes = [("baseline", "old"), ("current", "new")]
        with tempfile.TemporaryDirectory() as tmp, patch.object(bench.subprocess, "run", run):
            bench.measure(Path(tmp), args, probes, "test", b"module M where\n", csv.writer(out))
        return list(csv.reader(io.StringIO(out.getvalue())))

    def test_alternating_order_never_reuses_a_timestamp_for_an_old_probe(self):
        rows = self.measure(True)
        self.assertEqual([r[7] for r in rows], ["", "0.125000", "0.125000", ""])
        self.assertTrue(all(float(r[8]) >= 0 for r in rows))
        self.assertEqual([r[9] for r in rows], ["", "0.010000", "0.010000", ""])

    def test_missing_current_teardown_cannot_borrow_the_baseline_time(self):
        with self.assertRaisesRegex(RuntimeError, "teardown"):
            self.measure(True, teardown_probe="old")

    def test_missing_current_timestamp_cannot_borrow_the_baseline_time(self):
        with self.assertRaisesRegex(RuntimeError, "current probe"):
            self.measure(True, timed_probe="old")

    def test_map_times_keep_serial_gaps_and_ignore_old_baselines(self):
        rows = self.measure(True, maps="125000000 2 5000000 90000000 20000000")
        self.assertEqual([r[10:] for r in rows], [
            [""] * 4, ["2", "0.005000", "0.090000", "0.020000"],
            ["2", "0.005000", "0.090000", "0.020000"], [""] * 4,
        ])
        serial = self.measure(True, maps="125000000 0 0 0 0")
        self.assertEqual(serial[1][10:], ["0", "", "0.000000", ""])

    def test_map_clock_drift_or_double_counting_is_not_reported(self):
        for maps in ["125000001 1 0 0 0", "125000000 2 5 125000000 2",
                     "125000000 0 0 1 0", "125000000 2 1 -1 0", ""]:
            with self.assertRaisesRegex(RuntimeError, "map times"):
                self.measure(True, maps=maps)

    def test_default_csv_shape_is_unchanged(self):
        self.assertTrue(all(len(r) == 7 for r in self.measure(False)))

    def test_allocation_run_requires_both_reports_and_omits_timings(self):
        counts = "cinch-alloc: blocks=41 bytes=2048 peak=512 header-blocks=39 header-bytes=2000 live=0\n"
        clean = "cinch-leak: live=0 immortal=0 leaked=0\n"
        rows = self.measure(False, stats=clean + counts)
        self.assertEqual([r[6:] for r in rows], [["41", "2048", "512", "39"]] * 4)
        for invalid in [counts, clean, clean.replace("leaked=0", "leaked=1") + counts]:
            with self.assertRaisesRegex(RuntimeError, "zero leaks"):
                self.measure(False, stats=invalid)
