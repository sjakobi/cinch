#!/usr/bin/env python3
"""Locate Cinch divergence markers and explain the evidence available for each.

Run without options for a source inventory. Pass --stage and --probe to
check copies of the modules with just their markers blanked out. See
design/divergence-census.md for the interpretation and reproduction commands.
"""
import argparse
from collections import Counter, defaultdict, deque
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
TREES = ("compiler", "packages/stdlib")
WORD = r"[A-Za-z_][A-Za-z_0-9?'-]*"
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'|--[^\n]*|\{-')
BRACKET = re.compile(r"\{-|-\}")
ATTR = re.compile(r"#\[([^\]]*)\]")
SIG = re.compile(r"^(" + WORD + r")[ \t]*:(?!:)", re.M)
NAME = re.compile(r"(?<![\w/.-])" + WORD + r"(?:/" + WORD + r")*")
PROOF = re.compile(r"^bootstrap\.check:\d+:\d+: (?:mutually recursive definitions )?"
                   r"((?:`[^`]+`(?:, )?)+) (?:is|are) not proved terminating")
LOCAL = re.compile(r"^bootstrap\.check:\d+:\d+: local recursive function in `([^`]+)` must terminate")


def blank(text):
    return re.sub(r"[^\n]", " ", text)


def mask(source):
    """Exclude quoted text, line comments and nested {- -} blocks. Preserve spans."""
    start = 0
    while hit := TOKEN.search(source, start):
        yield source[start:hit.start()]
        start = hit.end()
        if hit[0] == "{-":
            depth = 1
            while depth:
                mark = BRACKET.search(source, start)
                if not mark:
                    raise ValueError("unclosed comment")
                depth += 1 if mark[0] == "{-" else -1
                start = mark.end()
        yield blank(source[hit.start():start])
    yield source[start:]


@dataclass(frozen=True)
class Site:
    name: str
    line: int
    column: int
    start: int
    end: int


def sites(clean):
    """Recognize whole attributes, including adjacent attributes on one line."""
    stripped = ATTR.sub(lambda m: blank(m[0]), clean)
    declaration = re.compile(r"\s*(" + WORD + r")\s*:(?!:)")
    for hit in ATTR.finditer(clean):
        if hit[1].strip() != "diverges":
            continue
        decl = declaration.match(stripped, hit.end())
        line = 1 + clean.count("\n", 0, hit.start())
        if not decl:
            raise ValueError(f"unrecognized declaration following marker at line {line}")
        yield Site(decl[1], line, hit.start() - clean.rfind("\n", 0, hit.start()),
                   hit.start(), hit.end())


def erase(source, markers, replacement=None):
    result = list(source)
    for site in reversed(markers):
        result[site.start:site.end] = replacement or blank(source[site.start:site.end])
    return "".join(result)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fnv(data):
    value = 0xcbf29ce484222325
    for byte in data:
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return str(value)


class Module:
    def __init__(self, path, tree, source):
        self.path = path
        self.tree = tree
        self.name = Path(path).relative_to(tree).with_suffix("").as_posix()
        self.source = source
        self.digest = digest(source.encode())
        self.clean = "".join(mask(source))
        self.markers = list(sites(self.clean))
        self.sigs = {}
        self.bodies = {}
        # A local lexical graph is useful even for modules without interfaces.
        # It is never upgraded to a resolved reference or used for checking.
        # Strip adjacent attributes at the declaration head before splitting
        # bodies. Keep the unmodified source for the coordinates above.
        text = re.sub(r"^(?:#\[[^\]]*\][ \t]*)+", "", self.clean, flags=re.M)
        text = ATTR.sub(lambda m: blank(m[0]), text)
        starts = list(SIG.finditer(text))
        for i, sig in enumerate(starts):
            end = starts[i + 1].start() if i + 1 < len(starts) else len(text)
            name = sig[1]
            section = text[sig.end():end]
            headers = re.compile(r"^" + re.escape(name) + r"(?=\s|=)", re.M)
            first = headers.search(section)
            if first:
                self.sigs[name] = section[:first.start()]
                self.bodies[name] = headers.sub("", section[first.start():])
        self.graph = {name: {self.name + "." + ref for ref in NAME.findall(body)
                             if ref in self.bodies} for name, body in self.bodies.items()}
        self.packed = set()
        self.interface = "absent"

    def read_interface(self, source_hash, declarations):
        # The self-hosted hash starts at the first source token. The seed
        # can include leading comments too. Skip stale declaration tables.
        raw = self.source.encode()
        offset = len(self.clean) - len(self.clean.lstrip())
        if (fnv(self.source[offset:].encode()) != source_hash and
                (not offset or fnv(raw) != source_hash)):
            self.interface = "mismatch"
            return
        self.interface = "matched"
        for decl in declarations or []:
            if decl[0] != "DFun":
                continue
            full = symbol(decl[1])
            if not full.startswith(self.name + "."):
                continue
            name = full[len(self.name) + 1:]
            self.packed.add(name)
            self.graph[name] = set(references(decl[2]))


def symbol(value):
    return re.sub(r"\$([0-9a-fA-F]{2})", lambda m: chr(int(m[1], 16)), value.removeprefix("i."))


def references(body):
    pending = [body]
    while pending:
        node = pending.pop()
        if not isinstance(node, list) or not node:
            continue
        if node[0] == "EVar" and node[1].startswith("i."):
            yield symbol(node[1])
        else:
            pending.extend(node)


def modules(root):
    for tree in TREES:
        for path in sorted((root / tree).rglob("*.cinch")):
            source = path.read_bytes().decode()
            try:
                yield Module(str(path.relative_to(root)), tree, source)
            except ValueError as error:
                raise ValueError(f"{path}: {error}") from error


def layer(stage, name):
    return stage / "modules" / name.replace("/", "__")


def interfaces(stage, work, sources):
    """Use the repository's package reader. Stream one module at a time."""
    reader = work / "interfaces"
    helper = Path(__file__).with_name("divergence-census-interfaces.rs")
    subprocess.run(["rustc", "--edition", "2021", "-A", "dead_code", "-O",
                    "-C", "codegen-units=1", helper, "-o", reader], check=True)
    metadata = json.loads((stage / "modules.json").read_text())["modules"]
    base = {}
    packages = [stage / "base.cpk"]
    for name, info in sorted(metadata.items()):
        path = layer(stage, name) / "layer.cpk"
        if digest(path.read_bytes()) != info["layer_sha256"]:
            raise ValueError(f"stale layer {path}")
        packages.append(path)
    paths = work / "inputs"
    paths.write_text("".join(str(path) + "\n" for path in packages))
    with paths.open() as inputs, subprocess.Popen(
            [reader], stdin=inputs, stdout=subprocess.PIPE, text=True) as proc:
        for line in proc.stdout:
            name, source_hash, imports, declarations = json.loads(line)
            if name in sources:
                sources[name].read_interface(source_hash, declarations)
            if name in metadata:
                metadata[name]["deps"] = [ref["module"] for ref in imports if ref["module"] in metadata]
            else:
                base[name] = [ref["module"] for ref in imports]
        if proc.wait():
            raise ValueError("could not read compiler interfaces")
    return metadata, base


def layers(stage, metadata, target):
    """Recreate the same ordered upstream closure as a module build."""
    result = {}

    def visit(name):
        for dep in metadata[name]["deps"]:
            if dep not in result:
                visit(dep)
                folder = layer(stage, dep)
                result[dep] = dict(cpk=str(folder / "layer.cpk"), delta=str(folder / "delta.json"),
                                   key=metadata[dep]["layer_sha256"])

    if target in metadata:
        visit(target)
    return list(result.values())


def check_types(stage, work, package, source):
    (work / "Main.cinch").write_text(source)
    diag = work / "unit.ll.diagnostics"
    diag.unlink(missing_ok=True)
    status = subprocess.run([stage / "cinch", "--check-types", "--interfaces",
                             package, "Main.cinch", "unit.ll"], cwd=work).returncode
    return dict(status=status, diagnostic=diag.read_text() if diag.exists() else "")


def probe(stage, work, metadata, targets, overlay=None):
    """Test one module at a time with all markers in that module removed."""
    def check(m, source):
        if m.path == "compiler/programs/Run.Pipeline.cinch":
            merged = stage / "interface-consumer" / "interfaces.cpk"
            return check_types(stage, work, merged, source)
        diag = work / "unit.ll.diagnostics"
        diag.unlink(missing_ok=True)
        (work / "source.cinch").write_text(source)
        request = dict(name=m.name, source="source.cinch", ir="unit.ll",
                       abi="layer.cpk", layers=layers(stage, metadata, m.name), roots="")
        worker.stdin.write(json.dumps(request) + "\n")
        worker.stdin.flush()
        reply = worker.stdout.readline()
        if not reply:
            raise RuntimeError(f"worker stopped at {m.path}")
        return dict(status=json.loads(reply)["status"],
                    diagnostic=diag.read_text() if diag.exists() else "")

    command = [stage / "cinch", "--serve-object", "--interfaces", stage / "base.cpk",
               "--objects", stage / "serve-base-objects.json"]
    with subprocess.Popen(command, cwd=work, text=True,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as worker:
        try:
            if worker.stdout.readline().strip() != "ready":
                raise RuntimeError("Stage 3 worker did not start")
            for m in targets:
                print(f"checking {m.path}", file=sys.stderr, flush=True)
                source = overlay(m) if overlay else erase(m.source, m.markers)
                result = dict(file=m.path, sha256=m.digest, **check(m, source))
                if overlay:
                    result["overlay"] = digest(source.encode())
                if m.tree == "compiler" and result["status"] == 0:
                    strict = erase(m.source, m.markers, "#[deny(undeclared-diverges)]")
                    result["strict"] = check(m, strict)
                yield result
        finally:
            worker.stdin.close()


def imported_sources(target, sources, base):
    """Supply missing imports under their actual module names. Never edit dependencies."""
    seen = {target.name}
    prefix = []

    def visit(m):
        for name in re.findall(r"^import ([A-Za-z0-9_/-]+)", m.source, re.M):
            if name in seen or name in base or name not in sources:
                continue
            seen.add(name)
            visit(sources[name])
            prefix.append(f"-- source: {name}.cinch\n{sources[name].source}\n\n")

    visit(target)
    prefix.append(f"-- source: {target.name}.cinch\n{erase(target.source, target.markers)}")
    return "".join(prefix)


def trimmed_checks(stage, work, base, targets):
    """Check each provider separately against its imported interface closure."""
    def visit(name, seen):
        if name not in seen:
            seen.add(name)
            for dep in base[name]:
                visit(dep, seen)

    batches = defaultdict(list)
    for m in targets:
        closure = set()
        visit(m.name, closure)
        closure.remove(m.name)
        batches[tuple(sorted(closure))].append(m)

    subset = work / "subset.cpk"
    with subprocess.Popen([work / "interfaces", stage / "base.cpk", subset],
                          text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as reader:
        try:
            for names, modules in batches.items():
                reader.stdin.write(" ".join(names) + "\n")
                reader.stdin.flush()
                if reader.stdout.readline().strip() != "ready":
                    raise RuntimeError("could not trim base interfaces")
                for m in modules:
                    print(f"checking provider {m.path}", file=sys.stderr, flush=True)
                    source = f"-- source: {m.name}.cinch\n{erase(m.source, m.markers)}"
                    yield dict(file=m.path, sha256=m.digest, trimmed=True,
                               **check_types(stage, work, subset, source))
        finally:
            reader.stdin.close()


def capture(stage, work, metadata, base, sources, targets, limit):
    def overlay(m):
        return imported_sources(m, sources, base)

    providers = []
    missing = []
    for m, result in zip(targets, probe(stage, work, metadata, targets), strict=True):
        if m.tree == "packages/stdlib" and blocker(result) == "provider":
            providers.append(m)
        elif limit and m.tree == "packages/stdlib" and blocker(result) == "missing-import":
            # Keep only the weight in memory. The largest bundles share
            # many dependencies and can be several megabytes each.
            missing.append((len(overlay(m)) / len(m.markers), m, result))
        else:
            yield result
    if providers:
        yield from trimmed_checks(stage, work, base, providers)
    if missing:
        missing.sort(key=lambda t: t[0])
        for _, _, result in missing[limit:]:
            yield result
        yield from probe(stage, work, metadata, [m for _, m, _ in missing[:limit]], overlay)


def evidence(module, result):
    """Match diagnostic names, never line positions or occurrences in prose."""
    if result is None:
        return "unprobed", {}
    if result["sha256"] != module.digest:
        raise ValueError(f"source changed since probe of {module.path}")
    if result["status"] == 0:
        return "accepted", {}
    if result["status"] != 4:
        return "other-failure", {}
    groups = {}
    other = False
    for message in result["diagnostic"].splitlines():
        if result.get("overlay"):
            # A bundled dependency can have diagnostics of its own.
            origin = re.search(r"\(in (.*?):\d+:\d+\)$", message)
            if not origin or origin[1] != module.name + ".cinch":
                other = True
                continue
        if match := PROOF.match(message):
            members = tuple(sorted(re.findall(r"`([^`]+)`", match[1])))
            role = "mutual" if len(members) > 1 else "single"
        elif match := LOCAL.match(message):
            members = (match[1],)
            role = "local"
        else:
            other = True
            continue
        for member in members:
            groups[member] = (members, role, message)
    if other or not groups:
        return "mixed" if groups else "other-failure", groups
    return "termination", groups


def blocker(result):
    if not result:
        return "no-probe"
    message = result["diagnostic"]
    for token, label in [
        ("missing source module or checked interface", "missing-import"),
        ("is already supplied by the library object", "provider"),
        ("bootstrap.resolve:", "resolution"),
        ("bootstrap.parse:", "parse"),
        ("foreign symbol", "foreign"),
        ("E-REDUNDANT-DIVERGES:", "redundant-dependency"),
        ("bootstrap.check:", "other-check"),
        ("bootstrap.object:", "object"),
        ("bootstrap.export:", "export"),
    ]:
        if token in message:
            return label
    return "other-failure"


def higher_order(sig):
    """A parenthesized arrow before a top-level arrow, excluding the result."""
    depth = 0
    inner = False
    for token in re.findall(r"->|=>|[()]", sig):
        if token == "(":
            depth += 1
        elif token == ")":
            depth -= 1
        elif depth and token == "->":
            inner = True
        elif not depth:
            if token == "->" and inner:
                return True
            inner = False
    return False


# These tags are overlapping search aids. None is a reason for a failed proof.
CUES = {
    "step": r"\b(?:Done|Yield|Skip|Halt|More)\b",
    "arithmetic": r"\s(?:\+|-|/|\*|%|<|>|<=|>=)\s|\b(?:wrapping|checked)-(?:add|sub|mul|div)-",
    "match": r"\bcase\s",
    "fuel": r"\b(?:fuel|budget|remaining|depth|limit)\b",
    "worklist": r"\b(?:visited|seen|pending|worklist|queue|frontier|agenda)\b",
    "task": r"\b(?:spawn|pollCancel|poll-cancel|with-background|race|join-all-or-cancel|timeout)\b",
    "wait": r"\b(?:wait|await|retry|block|sleep|run-blocking)\b",
    "local-recursion": r"\blet\s+rec\b",
}


def hints(module, name):
    body = module.bodies.get(name, "")
    tags = [label for label, cue in CUES.items() if re.search(cue, body)]
    if higher_order(module.sigs.get(name, "")):
        tags.append("function-argument")
    return sorted(tags)


def routes(roots, edges):
    """Shortest reference witnesses from each possible caller, with stable ties."""
    reverse = defaultdict(list)
    for symbol in sorted(edges):
        for target in edges[symbol]:
            reverse[target].append(symbol)
    queue = deque(sorted(roots))
    next_step = dict.fromkeys(roots)
    while queue:
        target = queue.popleft()
        for caller in reverse.get(target, []):
            if caller not in next_step:
                next_step[caller] = target
                queue.append(caller)
    return next_step


def candidate(module, name):
    """Classify a blocked site by local references, without assigning proof status."""
    prefix = module.name + "."
    start = prefix + name
    pending = list(module.graph.get(name, ()))
    seen = set()
    while pending:
        target = pending.pop()
        if target == start:
            return "candidate-self" if start in module.graph[name] else "candidate-mutual"
        if target.startswith(prefix) and target not in seen:
            seen.add(target)
            pending.extend(module.graph.get(target[len(prefix):], ()))
    body = module.bodies.get(name, "")
    if re.search(r"\blet\s+rec\b", body):
        return "candidate-local"
    return "unresolved"


def census(sources, results, base=None):
    redundant = defaultdict(list)
    for m in sources.values():
        result = results.get(m.path)
        if not result or "overlay" not in result:
            continue
        if base is None or digest(imported_sources(m, sources, base).encode()) != result["overlay"]:
            raise ValueError(f"source overlay changed or --stage missing for {m.path}")
        for line in result["diagnostic"].splitlines():
            match = re.search(r"E-REDUNDANT-DIVERGES: `#\[diverges\]` on `([^`]+)` in `([^`]+)` is redundant", line)
            if match and line.endswith(")") and f"(in {match[2]}.cinch:" in line:
                redundant[match[2] + "." + match[1]].append(m.name)
    proofs = {m.name: evidence(m, results.get(m.path)) for m in sources.values()}
    roots = {mod + "." + name for mod, (_, groups) in proofs.items() for name in groups}
    graph = {m.name + "." + name: deps for m in sources.values() for name, deps in m.graph.items()}
    checked = {m.name + "." + name for m in sources.values() for name in m.packed}
    resolved = routes(roots, {name: graph[name] for name in checked})
    possible = routes(roots, graph)
    for m in sources.values():
        status, groups = proofs[m.name]
        result = results.get(m.path, {})
        strict = result.get("strict", {})
        denials = {}
        if strict.get("status") == 4:
            for line in strict["diagnostic"].splitlines():
                match = re.match(r"bootstrap\.check:\d+:\d+: `([^`]+)` in `([^`]+)` may diverge through ", line)
                if match and match[2] == m.name and "deny(undeclared-diverges)" in line:
                    denials[match[1]] = line
        mode = ("overlay" if "overlay" in result else "trimmed" if "trimmed" in result
                else "direct" if m.path == "compiler/programs/Run.Pipeline.cinch" else "worker")
        cause = blocker(results.get(m.path)) if status in ("other-failure", "mixed", "unprobed") else "-"
        for site in m.markers:
            name = site.name
            full = m.name + "." + name
            row = dict(file=m.path, line=site.line, column=site.column, symbol=full, tree=m.tree,
                       check=status, mode=mode if result else "-", blocker=cause,
                       interface=m.interface, packed=full in checked, tags=hints(m, name))
            if name in denials:
                row["denied"] = denials[name]
            if full in redundant:
                row["redundant_in"] = sorted(set(redundant[full]))
            if name in groups:
                members, role, diagnostic = groups[name]
                row.update(role=role, members=list(members), diagnostic=diagnostic)
            elif full in possible:
                steps = resolved if full in resolved else possible
                witness = [full]
                while steps[witness[-1]] is not None:
                    witness.append(steps[witness[-1]])
                row.update(role="reference" if full in resolved else "lexical", path=witness)
            elif status == "accepted":
                row["role"] = "inherited" if name in denials else "accepted-unexplained"
            elif status == "termination":
                row["role"] = "outside-component"
            else:
                row["role"] = candidate(m, name)
            if full in graph.get(full, ()):
                row["tags"].append("self-reference")
            yield row


def summary(rows):
    by_role = Counter(row["role"] for row in rows)
    checks = Counter(row["check"] for row in rows)
    tags = Counter(tag for row in rows for tag in row["tags"])
    groups = Counter((row["file"], tuple(row["members"])) for row in rows if "members" in row)
    root_tags = Counter(tag for row in rows if "members" in row for tag in row["tags"])
    pairs = Counter(f"{a} + {b}" for row in rows for i, a in enumerate(sorted(row["tags"]))
                    for b in sorted(row["tags"])[i+1:])
    return dict(sites=len(rows), files=len({r["file"] for r in rows}), roles=by_role, checks=checks,
                blockers=Counter(r["blocker"] for r in rows if r["blocker"] != "-"),
                modes=Counter(r["mode"] for r in rows),
                denied=sum("denied" in r for r in rows),
                redundant=sum("redundant_in" in r for r in rows),
                packed=sum(r["packed"] for r in rows), components=len(groups),
                multiply_marked=sum(value > 1 for value in groups.values()), tags=tags,
                component_member_tags=root_tags, overlaps=pairs)


def snapshot(stream, rows, sources):
    """Tab-separated, one line per file. Group numbers are local to the file."""
    print("file", "source_sha256", "mode", "check", "blocker", "interface", "markers", sep="\t", file=stream)
    grouped = defaultdict(list)
    for row in rows:
        grouped[row["file"]].append(row)
    for path, group in grouped.items():
        first = group[0]
        ids = {}
        markers = []
        for row in group:
            code = row["role"]
            if code == "mutual":
                code += str(ids.setdefault(tuple(row["members"]), len(ids) + 1))
            if "path" in row:
                code += ">" + row["path"][1]
            if "denied" in row:
                code += "+"
            if "redundant_in" in row:
                code += "!" + row["redundant_in"][0]
            name = row["symbol"].removeprefix(sources[path].name + ".")
            markers.append(f"{row['line']}:{name}={code}")
        print(path, sources[path].digest, first["mode"], first["check"], first["blocker"], first["interface"],
              " ".join(markers), sep="\t", file=stream)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--stage", type=Path, help="Stage 3 build directory")
    parser.add_argument("--snapshot", type=Path, help="compact TSV with one record per marked file")
    parser.add_argument("--rows", type=Path, help="write one JSON line per source marker")
    parser.add_argument("--tree", choices=TREES, help="restrict report and new probes")
    parser.add_argument("--overlays", type=int, default=0, metavar="N",
                        help="retry up to N library modules blocked by missing imports")
    capture_options = parser.add_mutually_exclusive_group()
    capture_options.add_argument("--probe", type=Path, help="run Stage 3 and write fresh evidence to JSONL")
    capture_options.add_argument("--replay", type=Path, help="reuse a probe file with matching source hashes")
    args = parser.parse_args()
    if args.probe and not args.stage:
        parser.error("--probe requires --stage")
    if args.overlays < 0 or (args.overlays and not args.probe):
        parser.error("--overlays needs --probe and a nonnegative limit")
    base = None
    sources = {}
    for module in modules(args.root):
        if module.name in sources:
            parser.error(f"duplicate module {module.name}")
        sources[module.name] = module
    targets = [m for m in sources.values() if m.markers and (not args.tree or m.tree == args.tree)]
    if not targets:
        parser.error("no markers found")
    results = {}
    with tempfile.TemporaryDirectory() as temp:
        if args.stage:
            stage = args.stage.resolve()
            metadata, base = interfaces(stage, Path(temp), sources)
        if args.probe:
            with args.probe.open("x") as stream:
                for result in capture(stage, Path(temp), metadata, base, sources, targets, args.overlays):
                    print(json.dumps(result), file=stream, flush=True)
                    results[result["file"]] = result
        elif args.replay:
            with args.replay.open() as stream:
                for line in stream:
                    result = json.loads(line)
                    if result["file"] in results:
                        parser.error(f"duplicate probe for {result['file']}")
                    results[result["file"]] = result
            missing = {m.path for m in targets} - results.keys()
            if missing:
                parser.error(f"missing probes for {sorted(missing)}")
    rows = [r for r in census(sources, results, base) if not args.tree or r["tree"] == args.tree]
    if args.rows:
        with args.rows.open("w") as stream:
            for row in rows:
                print(json.dumps(row, sort_keys=True), file=stream)
    if args.snapshot:
        with args.snapshot.open("w") as stream:
            snapshot(stream, rows, {m.path: m for m in targets})
    report = {tree: summary([r for r in rows if r["tree"] == tree])
              for tree in TREES if not args.tree or tree == args.tree}
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
