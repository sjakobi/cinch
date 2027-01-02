import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench_compiler_resident as bench


class ResidentTests(unittest.TestCase):
    def test_request_uses_stage_closure_and_reference_outputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            modules = {"a/b": {"layer_sha256": "b"}, "c": {"layer_sha256": "c"},
                       "d": {"layer_sha256": "d"}, "unused": {"layer_sha256": "u"}}
            (stage / "modules.json").write_text(json.dumps({"modules": modules}))
            objects = [f"modules/{mod}/objs/0.o" for mod in ("d", "unused", "c", "a__b")]
            (stage / "link-objects.json").write_text(json.dumps({"objects": objects}))
            entry = bench.module_dir(stage, "a/b")
            entry.mkdir(parents=True)
            for name in ("unit.ll", "layer.cpk", "roots.json"):
                (entry / name).write_bytes(name.encode())
            files = {"a/b.cinch": b"import c\nimport data/list", "c.cinch": b"import d",
                     "d.cinch": b"", "unused.cinch": b""}
            with patch.object(bench, "stage_sources", return_value=files):
                data, outputs, expected = bench.request(stage, "a/b", stage / "work")
                with self.assertRaises(ValueError):
                    bench.request(stage, "unknown", stage / "work")
            req = json.loads(data)
            self.assertEqual([layer["key"] for layer in req["layers"]], ["d", "c"])
            self.assertEqual(Path(req["source"]).read_bytes(), files["a/b.cinch"])
            self.assertEqual(req["roots"], str(entry / "roots.json"))
            self.assertEqual(expected, [b"unit.ll", b"layer.cpk"])
            self.assertEqual(outputs, [Path(req["ir"]), Path(req["abi"])])

    def test_warm_requests_exclude_idle_time_and_require_fresh_matching_files(self):
        with tempfile.TemporaryDirectory() as tmp, tempfile.TemporaryFile() as log:
            paths = [Path(tmp) / name for name in ("unit.ll", "layer.cpk")]
            proc = Mock(stdin=io.BytesIO())
            expected = [b"ir", b"cpk"]

            def respond(_):
                log.write(b"cinch-interval: first 9999 8888 10 20\ncinch-interval: next 30 40 50 60\n")
                log.flush()
                for path, data in zip(paths, expected):
                    path.write_bytes(data)
                return b'{"status":0}'

            with patch.object(bench, "reply", side_effect=respond):
                for _ in range(2):
                    _, rows = bench.measure((proc, log), b"request\n", paths, expected)
                    self.assertEqual(rows, [("first", "0", "0", "10", "20"),
                                            ("next", "30", "40", "50", "60")])
                with self.assertRaisesRegex(RuntimeError, "layer.cpk"):
                    bench.measure((proc, log), b"request\n", paths, [b"ir", b"other"])
            with patch.object(bench, "reply", return_value=b'{"status":0}'):
                with self.assertRaisesRegex(RuntimeError, "unit.ll"):
                    bench.measure((proc, log), b"request\n", paths, expected)
