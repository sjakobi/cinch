import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench_compiler_scaling as bench


class MapTimeline(unittest.TestCase):
    def test_only_tag_calling_shards_and_keep_originals(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            shards = directory / "modules/cinch__infer__laws/objects.123"
            shards.mkdir(parents=True)
            plain, caller = shards / "plain.o", shards / "caller.o"
            plain.write_bytes(b"cinch_par_map_array_extra\0")
            caller.write_bytes(b"cinch_par_map_array\0")
            objects = [plain, caller]
            with patch.object(bench.subprocess, "run") as run:
                bench.tag_map_sites(objects, directory)
            self.assertEqual(objects, [plain, directory / "site-1.o"])
            run.assert_called_once_with([
                "objcopy", "--redefine-sym", "cinch_par_map_array=cinch_map_site_1",
                caller, objects[1],
            ], check=True)
            self.assertEqual((directory / "map-sites.h").read_text(),
                             'MAP_SITE(1, "cinch/infer/laws")\n')

    def test_tag_multiple_primitives_in_one_object(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            shards = directory / "modules/cinch__parse/objects.123"
            shards.mkdir(parents=True)
            mixed = shards / "parse.o"
            mixed.write_bytes(b"cinch_par_both\0cinch_par_map_array\0cinch_par_tabulate_extra\0")
            objects = [mixed]
            with patch.object(bench.subprocess, "run") as run:
                bench.tag_map_sites(objects, directory, parallel=True)
            run.assert_called_once_with([
                "objcopy", "--redefine-sym", "cinch_par_map_array=cinch_map_site_0_parMap",
                "--redefine-sym", "cinch_par_both=cinch_map_site_0_parBoth",
                mixed, directory / "site-0.o",
            ], check=True)
            self.assertEqual((directory / "map-sites.h").read_text().splitlines(), [
                'MAP_SITE(0_parMap, "cinch/parse/parMap")',
                'PAR_SITE(0_parBoth, "cinch/parse/parBoth", cinch_par_both)',
            ])

    @unittest.skipUnless(sys.platform == "linux" and shutil.which("objcopy")
                         and shutil.which(os.environ.get("CINCH_CLANG", "clang")),
                         "needs Linux linker wrapping, clang and objcopy")
    def test_native_outer_intervals_preserve_results_and_exclude_nested_calls(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            (stage / "link-objects.json").write_text(json.dumps({"objects": ["caller.o"]}))
            (stage / "base-objects.json").write_text(json.dumps({
                "object": str(stage / "runtime.c"), "runtime_archive": "-lm",
            }))
            types = "#include <stdint.h>\ntypedef int64_t word;\n"
            (stage / "runtime.c").write_text(types + """
                extern word nested(void);
                word cinch_bytes_ensure_unique(word a) { return a == 5 ? a : a + 1; }
                word cinch_bytes_len(word a) { return 10 * a; }
                word cinch_par_map_array(word a, word b, word c) { return 100*a+10*b+c; }
                word cinch_par_tabulate(word a, word b, word c) { return 100*a+10*b+c; }
                word cinch_par_both(word a, word b, word c) { return 100*a+10*b+c+nested(); }
                word cinch_slots_ensure_unique(word a, word b, word c, word d) { return a; }
            """)
            (stage / "caller.c").write_text(types + """
                extern word cinch_par_map_array(word, word, word);
                extern word cinch_par_tabulate(word, word, word);
                extern word cinch_par_both(word, word, word);
                extern word cinch_bytes_ensure_unique(word);
                word nested(void) { return cinch_par_map_array(3,5,7); }
                int main(void) {
                    if (cinch_bytes_ensure_unique(5) != 5 ||
                        cinch_bytes_ensure_unique(3) != 4 ||
                        cinch_bytes_ensure_unique(6) != 7) return 1;
                    return cinch_par_tabulate(2,3,7) != 237 ||
                           cinch_par_both(8,4,6) != 1203 ||
                           cinch_par_map_array(2,3,4) != 234;
                }
            """)
            subprocess.run([os.environ.get("CINCH_CLANG", "clang"), "-c", "caller.c"],
                           cwd=stage, check=True)
            for parallel, sites in [
                (True, ["other/parTabulate", "other/parBoth", "other/parMap"]),
                (False, ["other", "other"]),
            ]:
                probe = bench.build_map_probe(stage / "cinch", stage / str(parallel),
                                              timeline=not parallel, parallel=parallel)
                env = os.environ.copy()
                env.pop("CINCH_ALLOC_STATS", None)
                result = subprocess.run([probe], capture_output=True, text=True, check=True, env=env)
                self.assertNotIn("cinch-bytes:", result.stderr)
                counted = subprocess.run([probe], capture_output=True, text=True, check=True,
                                         env={**env, "CINCH_ALLOC_STATS": "1"})
                self.assertIn("cinch-bytes: 2 110", counted.stderr.splitlines())
                self.assertEqual([line.split()[1] for line in result.stderr.splitlines()
                                  if line.startswith("cinch-interval:")], sites + ["end"])
                self.assertIn(f"cinch-maps: {len(sites)} ", result.stderr)

    def test_report_parallel_intervals_separately_from_maps(self):
        sample = [
            ("parser/parBoth", "0", "0", "3000000", "5000000"),
            ("end", "2000000", "1000000", "0", "0"),
        ]
        with redirect_stdout(io.StringIO()) as out:
            bench.print_intervals([sample], parallel=True)
        self.assertEqual(out.getvalue().splitlines(), [
            "    parser/parBoth gap_ms=0.00 gap_cpu_ms=0.00 parallel_ms=3.00 parallel_cpu_ms=5.00",
            "    end gap_ms=2.00 gap_cpu_ms=1.00",
        ])

    def test_separate_repeated_visits_and_final_gap(self):
        def sample(n):
            return [
                ("spec", str(n * 1000000), "0", "1000000", "2000000"),
                ("spec", "0", "0", "2000000", "3000000"),
                ("end", "4000000", "5000000", "0", "0"),
            ]

        with redirect_stdout(io.StringIO()) as out:
            bench.print_intervals([sample(3), sample(1), sample(9)])
        self.assertEqual(out.getvalue().splitlines(), [
            "    spec gap_ms=3.00 gap_cpu_ms=0.00 map_ms=1.00 map_cpu_ms=2.00",
            "    spec gap_ms=0.00 gap_cpu_ms=0.00 map_ms=2.00 map_cpu_ms=3.00",
            "    end gap_ms=4.00 gap_cpu_ms=5.00",
        ])

    def test_never_average_different_map_orders(self):
        a = ("infer", "1", "2", "3", "4")
        b = ("emit", "1", "2", "3", "4")
        with redirect_stdout(io.StringIO()) as out:
            bench.print_intervals([[a, b], [b, a]])
        self.assertIn("skipping interval medians", out.getvalue())
        self.assertNotIn("map_ms=", out.getvalue())
