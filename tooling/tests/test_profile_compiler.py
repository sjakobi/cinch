import struct
import sys
import unittest
from io import BytesIO
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import profile_compiler as profile


def words(*values):
    return struct.pack(f"<{len(values)}Q", *values)


class ProfileCompiler(unittest.TestCase):
    def test_cpu_aggregates_weights_and_preserves_leaf_order(self):
        data = (words(0, 3, 0, 6666, 0) + words(2, 2, 17, 5) + words(3, 2, 17, 5)
                + words(0, 1, 0) + b"1000-1100 r--p 00000000 00:01 1 /tmp/base\n")
        stacks, period, maps = profile.read_cpu(data)
        self.assertEqual(stacks, {(17, 5): 5})
        self.assertEqual(period, 6666000)
        self.assertEqual(profile.load_address(maps, Path("base")), 4096)
        for bad in [data[:5], data[:56], data[:72], data[:72] + words(0, 1, 1)]:
            with self.assertRaises(ValueError):
                profile.read_cpu(bad)

    def test_ambiguous_or_missing_binary(self):
        maps = ["1000-1100 r--p 00000000 00:01 1 /tmp/base"]
        with self.assertRaises(ValueError):
            profile.load_address(maps, Path("next"))
        with self.assertRaises(ValueError):
            profile.load_address(maps + maps, Path("base"))

    def test_symbol_boundaries_and_utf8(self):
        text = ("0010 0004 t cinch.typed.m.Cinch$2eType.$e2$86$92\n"
                "0020 0002 T runtime::foo\n")
        header = b"\x7fELF\x02\x01" + bytes(10) + b"\x02\0"
        with patch.object(profile.subprocess, "check_output", return_value=text), \
                patch.object(Path, "open", return_value=BytesIO(header)):
            symbols = profile.Symbols(Path("cinch"))
        self.assertIsNone(symbols.lookup(0x0F))
        self.assertEqual(symbols.lookup(0x10), "Cinch.Type.→")
        self.assertEqual(symbols.lookup(0x13), "Cinch.Type.→")
        self.assertIsNone(symbols.lookup(0x14))
        self.assertEqual(symbols.lookup(0x20), "runtime::foo")
        self.assertIsNone(symbols.lookup(0x22))
