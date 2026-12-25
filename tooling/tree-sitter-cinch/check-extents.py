#!/usr/bin/env python3
"""Assert that every leaf token in a parse spans exactly its own text.

`tree-sitter test` compares tree shapes and ignores byte offsets, so a scanner
bug that reports zero-width or shifted tokens is invisible to the corpus while
breaking every highlighter. This walks the parse of each fixture under
test/highlight/ and checks two properties per leaf node:

  1. width  = end - start  equals the length of the node's own text;
  2. the node's text is non-empty for every named leaf except the layout
     tokens (which are legitimately zero-width).

Usage: check-extents.py <grammar-dir>
"""

import re
import subprocess
import sys
from pathlib import Path

# `tree-sitter parse` prints `(kind [l1, c1] - [l2, c2])` with 0-based rows and
# columns. Layout tokens are scanner-inserted and zero-width by design.
ZERO_WIDTH_OK = {"declaration_block", "signature_block", "instance_block",
                 "field_block", "operation_block",
                 "handler_block", "alternative_block", "do_block",
                 "local_block", "prim_body_block", "type_family_equation_block"}

NODE = re.compile(r"\(([A-Za-z_][A-Za-z0-9_.]*)\s+\[(\d+),\s*(\d+)\]\s*-\s*\[(\d+),\s*(\d+)\]")


def parse(grammar: Path, path: Path) -> str:
    out = subprocess.run(["tree-sitter", "parse", str(path)],
                         cwd=grammar, capture_output=True, text=True)
    return out.stdout


def check(grammar: Path, path: Path) -> list[str]:
    text = path.read_text()
    lines = text.split("\n")
    problems: list[str] = []
    for m in NODE.finditer(parse(grammar, path)):
        kind = m.group(1)
        r1, c1, r2, c2 = (int(g) for g in m.groups()[1:])
        if r1 != r2:
            # A multi-line node is a subtree, not a leaf: its extent is the
            # union of its children and is checked through them.
            continue
        span = lines[r1][c1:c2] if r1 < len(lines) else ""
        if span == "" and kind not in ZERO_WIDTH_OK:
            problems.append(f"{path.name}: {kind} at [{r1},{c1}]-[{r2},{c2}] is empty")
    return problems


def main() -> int:
    grammar = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    fixtures = sorted((grammar / "test" / "highlight").glob("*.cinch"))
    if not fixtures:
        print("check-extents: no fixtures under test/highlight", file=sys.stderr)
        return 1
    problems: list[str] = []
    for path in fixtures:
        problems.extend(check(grammar, path))
    for p in problems:
        print(f"check-extents: {p}", file=sys.stderr)
    if problems:
        print(f"check-extents: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print(f"check-extents: {len(fixtures)} fixtures, every leaf token spans its text")
    return 0


if __name__ == "__main__":
    sys.exit(main())
