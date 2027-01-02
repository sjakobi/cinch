#!/usr/bin/env python3
"""Exercise the actual evaluator at low fuel without changing a checkout or its compiler."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

from bench_relational_probes import ROOT, source_text


def test(ladder, jobs):
    with tempfile.TemporaryDirectory(dir=ROOT / "build") as directory:
        work = Path(directory)
        shutil.copytree(ROOT / "compiler", work / "compiler")
        for part in ("packages", "tools", "seed", "tooling"):
            (work / part).symlink_to(ROOT / part, target_is_directory=True)
        for module, name, normal in (("rel/ir", "expression-limit", 20000), ("meta/driver", "fact-limit", 8000)):
            limit = work / f"compiler/cinch/{module}.cinch"
            code = limit.read_text()
            setting = f"{name} = {normal}"
            assert code.count(setting) == 1
            limit.write_text(code.replace(setting, f"{name} = 24"))
        out = work / "modules"
        subprocess.run([work / "tooling/module-build.sh", "--from-ladder", ladder,
                        "--out", out, "-j", str(jobs)], cwd=work, check=True)
        for name in ("fuel_empty_guard", "fuel_demand", "fuel_fact", "fuel_unit", "meta_unbounded_chain"):
            source = work / f"{name}.cinch"
            source.write_text(source_text((ROOT / f"seed/tests/cinch/cinch_datalog/{name}.cinch").read_text()))
            ir = source.with_suffix(".ll")
            stage = ladder / "stage3"
            result = subprocess.run([out / "cinch", "--emit-ir-only", "--objects", stage / "base-objects.json",
                                     "--interfaces", stage / "base.cpk", source, ir])
            if name == "fuel_unit":
                assert result.returncode == 0 and ir.stat().st_size, name
            else:
                expected = "E-META-CONVERGENCE" if name == "meta_unbounded_chain" else "E-META-FUEL"
                diagnostic = Path(str(ir) + ".diagnostics").read_text()
                assert result.returncode and expected in diagnostic, (name, diagnostic)
                assert not ir.exists() or not ir.stat().st_size, name
            print(name, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ladder", type=Path, default=ROOT / "build/bootstrap")
    parser.add_argument("-j", type=int, default=2)
    args = parser.parse_args()
    test(args.ladder.resolve(), args.j)
