#!/usr/bin/env python3
"""Small, deterministic tests for audit boundaries. No compiler build required."""
import io
from pathlib import Path
import runpy
import unittest
from unittest.mock import patch


audit = runpy.run_path(str(Path(__file__).with_name("divergence-census.py")))


def module(text):
    return audit["Module"]("compiler/example.cinch", "compiler", text)


def result(m, message="", status=4):
    return dict(file=m.path, sha256=m.digest, status=status, diagnostic=message)


class CensusTests(unittest.TestCase):
    def test_positions_and_masking(self):
        src = '''-- #[diverges]
name: String
name = "quoted \\"#[diverges]\\""
{- #[diverges] {- nested -} -}
#[deny(undeclared-diverges)]
#[inline] #[diverges] test?: Bool -> Bool
test? x = x
#[diverges]
-- notes
#[cold]
walk: String -> String
walk x = x
'''
        m = module(src)
        self.assertEqual([(v.name, v.line, v.column) for v in m.markers],
                         [("test?", 6, 11), ("walk", 8, 1)])
        edited = audit["erase"](src, m.markers)
        self.assertIn('#[inline]             test?', edited)
        self.assertEqual(edited.count('#[diverges]'), 3)
        self.assertEqual(len(src), len(edited))
        self.assertIn("test?", m.bodies)
        with self.assertRaises(ValueError):
            module("#[diverges]\nnot-a-signature x = x")

    def test_precise_component_members_and_reference_direction(self):
        m = module('''#[diverges]
a: Nat -> Nat
a x = b x
#[diverges]
b: Nat -> Nat
b x = a x
#[diverges]
c: Nat -> Nat
c x = b x
#[diverges]
d: Nat -> Nat
d x = x
''')
        msg = ('bootstrap.check:3:1: mutually recursive definitions `b`, `a` '
               'are not proved terminating: diagnostic mentions `d`')
        rows = list(audit["census"]({m.name: m}, {m.path: result(m, msg)}))
        self.assertEqual([r["role"] for r in rows], ["mutual", "mutual", "lexical", "outside-component"])
        self.assertEqual(rows[2]["path"], ["example.c", "example.b"])
        stream = io.StringIO()
        audit["snapshot"](stream, rows, {m.path: m})
        self.assertIn("1:a=mutual1 4:b=mutual1 7:c=lexical>example.b 10:d=outside-component",
                      stream.getvalue())
        self.assertEqual(audit["summary"](rows)["components"], 1)
        self.assertEqual(audit["summary"](rows)["multiply_marked"], 1)
        m.read_interface(audit["fnv"](m.source.encode()),
                         [["DFun", "i.example$2ec", ["EVar", "i.example$2ea"]]])
        row = list(audit["census"]({m.name: m}, {m.path: result(m, msg)}))[2]
        self.assertEqual((row["role"], row["path"]), ("reference", ["example.c", "example.a"]))

    def test_unrelated_error_is_not_a_termination_failure(self):
        m = module("#[diverges]\na: Nat -> Nat\na x = a x\n")
        msg = "bootstrap.resolve:2:1: unknown name a"
        data = result(m, msg)
        self.assertEqual(audit["evidence"](m, data), ("other-failure", {}))
        self.assertEqual(audit["evidence"](m, result(m, "", 0)), ("accepted", {}))
        data["sha256"] = "stale"
        with self.assertRaises(ValueError):
            audit["evidence"](m, data)
        m.read_interface("stale", [["DFun", "i.example$2ea", []]])
        self.assertEqual(m.interface, "mismatch")
        self.assertFalse(m.packed)

    def test_strict_denial_does_not_change_default_acceptance(self):
        m = module("#[diverges]\na: Nat -> Nat\na x = x\n#[diverges]\nb: Nat -> Nat\nb x = x\n")
        strict = "#[deny(undeclared-diverges)]"
        self.assertEqual(audit["erase"](m.source, m.markers, strict), m.source.replace("#[diverges]", strict))
        probe = result(m, "", 0)
        msg = ("bootstrap.check:3:1: `a` in `example` may diverge through `b` "
               "but is not marked `#[diverges]` (denied by `deny(undeclared-diverges)`)")
        probe["strict"] = dict(status=4, diagnostic=msg)
        rows = list(audit["census"]({m.name: m}, {m.path: probe}))
        self.assertEqual([r["role"] for r in rows], ["inherited", "accepted-unexplained"])
        self.assertEqual(audit["summary"](rows)["denied"], 1)
        self.assertEqual(audit["summary"](rows)["checks"], {"accepted": 2})

    def test_unchecked_local_cycles_are_candidates_only(self):
        m = module("""#[diverges]
a: Nat -> Nat
a x = b x
#[diverges]
b: Nat -> Nat
b x = a x
#[diverges]
c: Nat -> Nat
c x = c x
#[diverges]
d: Nat -> Nat
d x = let rec loop y = loop y in loop x
""")
        rows = list(audit["census"]({m.name: m}, {}))
        self.assertEqual([r["role"] for r in rows],
                         ["candidate-mutual", "candidate-mutual", "candidate-self", "candidate-local"])
        self.assertEqual(audit["summary"](rows)["components"], 0)

    def test_large_import_closure_is_probed_and_only_target_is_erased(self):
        tree = "packages/stdlib"
        dep = audit["Module"](f"{tree}/dep.cinch", tree,
                              "-- " + "x" * 500_000 + "\n#[diverges]\na: Nat -> Nat\na x = x\n")
        target = audit["Module"](f"{tree}/use.cinch", tree,
                                 "import dep\n#[diverges]\nb: Nat -> Nat\nb x = a x\n")
        calls = []

        def fake_probe(stage, work, metadata, targets, overlay=None):
            for m in targets:
                calls.append(m.name)
                if overlay is None:
                    yield result(m, "bootstrap.resolve:1:1: missing source module or checked interface: dep")
                else:
                    source = overlay(m)
                    self.assertIn(dep.source, source)
                    self.assertEqual(source.count("#[diverges]"), 1)
                    yield result(m, "", 0)

        modules = {m.name: m for m in [dep, target]}
        capture = audit["capture"]
        with patch.dict(capture.__globals__, probe=fake_probe):
            records = list(capture(None, None, {}, {}, modules, [target], 1))
        self.assertEqual(calls, ["use", "use"])
        self.assertEqual(records, [result(target, "", 0)])

    def test_overlay_checks_origin_and_dependency_hashes(self):
        dep = audit["Module"]("compiler/dep.cinch", "compiler", "#[diverges]\na: Nat -> Nat\na x = x\n")
        target = module("import dep\nimport dep\n#[diverges]\na: Nat -> Nat\na x = x\n")
        modules = {m.name: m for m in [dep, target]}
        overlay = audit["imported_sources"](target, modules, {})
        self.assertEqual(overlay.count("-- source: dep.cinch"), 1)
        self.assertEqual(overlay.count("#[diverges]"), 1)
        msg = ("bootstrap.check:3:1: `a` is not proved terminating (in dep.cinch:2:1)\n"
               "bootstrap.check:3:1: E-REDUNDANT-DIVERGES: `#[diverges]` on `a` in "
               "`dep` is redundant: remove the annotation (in dep.cinch:2:1)")
        probe = result(target, msg)
        probe["overlay"] = audit["digest"](overlay.encode())
        rows = list(audit["census"](modules, {target.path: probe}, {}))
        self.assertEqual(rows[1]["role"], "unresolved")
        self.assertEqual(rows[0]["redundant_in"], ["example"])
        self.assertNotIn("redundant_in", rows[1])
        dep.source += "-- changed"
        with self.assertRaises(ValueError):
            list(audit["census"](modules, {target.path: probe}, {}))

    def test_callback_domain_is_distinct_from_result_and_constraints(self):
        self.assertTrue(audit["higher_order"]("forall a. Nat -> (a -> a) -> a"))
        self.assertFalse(audit["higher_order"]("forall a. Eq (a -> a) => Nat -> (a -> a)"))


if __name__ == "__main__":
    unittest.main()
