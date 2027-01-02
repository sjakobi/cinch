"""Numerical checks for the dictionary benchmark report."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_dictionaries import compare, paired_change


class PairedMeasurements(unittest.TestCase):
    def test_sign_test_cutoffs(self):
        for n in range(1, 6):
            self.assertNotIn("interval_pct", paired_change([1] * n, [2] * n))
        six = paired_change([1] * 6, [1, 6, 3, 5, 2, 4])
        self.assertEqual(six["interval_pct"], [0, 500])
        self.assertEqual(six["coverage"], 62 / 64)
        # 21 pairs leave five observations at either end outside the interval.
        twenty_one = paired_change([1] * 21, list(range(21, 0, -1)))
        self.assertEqual(twenty_one["interval_pct"], [500, 1500])
        self.assertEqual(twenty_one["coverage"], 1 - 2 * 27896 / 2**21)

    def test_pairs_by_round_before_sorting(self):
        change = paired_change([10, 100, 1000], [20, 200, 1])
        self.assertEqual(change["median_pct"], 100)
        for before, after in [([], []), ([1], [1, 1]), ([1], [0]), ([-1], [1])]:
            with self.assertRaises(ValueError):
                paired_change(before, after)

    def test_throughput_inverts_time_and_sizes_are_signed_differences(self):
        def row(duration, size):
            return dict(clean_ns=[duration], emit_ns=[duration], edit_ns=[duration],
                        samples_ns=[duration], text_bytes=size, exe_bytes=size)

        report = compare({"base-generic": row(2, 10), "new-generic": row(1, 8),
                          "base-mono": row(1, 8), "new-mono": row(2, 10)})
        generic = report["generic"]
        self.assertEqual(generic["throughput"]["median_pct"], 100)
        self.assertEqual(generic["clean_ns"]["median_pct"], -50)
        self.assertEqual(generic["text_bytes"], -2)
        self.assertEqual(report["mono"]["exe_bytes"], 2)
        self.assertEqual(report["generic_throughput_vs"]["new-mono"]["median_pct"], 100)


if __name__ == "__main__":
    unittest.main()
