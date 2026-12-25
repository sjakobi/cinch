"""Isolated subprocess & workspace execution driver for Cinch E2E cases."""

from __future__ import annotations

import json
import os
import shutil
import signal
import subprocess
import tempfile
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Optional

from .lsp_driver import LspSessionResult, run_lsp_session
from .schema import TestCase

_VALUE_FLAGS = frozenset(
    {
        "-o",
        "--output",
        "--out",
        "--out-dir",
        "--iface",
        "--iface-dir",
        "--title",
        "--dir",
        "--index",
        "--limit",
        "--match",
        "--godot-cpp",
        "--stage",
        "--policy",
        "--checker",
        "--state",
        "--where",
        "--fn",
        "--mutators",
        "--native-stage",
        "--runtime",
        "--call",
        "--path",
        "--git",
        "--git-rev",
        "--format",
        "--opt-level",
        "--prim-verify",
        "--dump-core",
        "--target",
        "--native-object",
        "--package-object",
        "--package-dependency",
        "--object-roots",
        "--compiler",
        "--base",
        "--inline-model",
        "--max-simplifier-iterations",
        "--stack-frame-limit",
        "--interface-package-private",
        "--runtime-archive",
        "--target-version",
        "--allow-raw-link",
    }
)


@dataclass
class ExecResult:
    exit_code: int
    stdout: str
    stderr: str
    timed_out: bool
    duration_ms: float
    workspace: str
    command: list[str] = field(default_factory=list)
    lsp_result: Optional[LspSessionResult] = None
    error: Optional[str] = None


def expand_placeholders(value: Any, *, ws: str, cinch: str, base: str) -> Any:
    """Recursively expand {ws}, {ws_uri}, {cinch}, and {base} placeholders."""
    ws_uri = Path(ws).as_uri()
    if isinstance(value, str):
        return (
            value.replace("{ws_uri}", ws_uri)
            .replace("{ws}", ws)
            .replace("{cinch}", cinch)
            .replace("{base}", base)
        )
    if isinstance(value, list):
        return [expand_placeholders(item, ws=ws, cinch=cinch, base=base) for item in value]
    if isinstance(value, tuple):
        return [expand_placeholders(item, ws=ws, cinch=cinch, base=base) for item in value]
    if isinstance(value, dict):
        return {
            expand_placeholders(k, ws=ws, cinch=cinch, base=base): expand_placeholders(
                v, ws=ws, cinch=cinch, base=base
            )
            for k, v in value.items()
        }
    return value


def _run_git(ws: str, args: list[str]) -> None:
    subprocess.run(
        ["git", *args],
        cwd=ws,
        check=True,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )


def materialize_workspace(case: TestCase, cases_dir: Path) -> str:
    """Create an isolated temp workspace, populate fixture_dir/files, and init git if requested."""
    safe_id = "".join(c if c.isalnum() or c in "-_" else "_" for c in case.id)
    ws = os.path.realpath(tempfile.mkdtemp(prefix=f"cinch_e2e_{safe_id}_"))

    if case.fixture_dir is not None:
        src_dir = (cases_dir / case.fixture_dir).resolve()
        shutil.copytree(src_dir, ws, dirs_exist_ok=True)

    for rel_path, content in case.files.items():
        target = Path(ws) / rel_path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")

    if case.git_init or case.git_commits:
        _run_git(ws, ["init"])
        _run_git(ws, ["config", "user.email", "e2e@cinch.test"])
        _run_git(ws, ["config", "user.name", "Cinch E2E"])
        _run_git(ws, ["config", "commit.gpgsign", "false"])
        has_initial = any(p.name != ".git" for p in Path(ws).iterdir())
        if has_initial:
            _run_git(ws, ["add", "-A"])
            _run_git(ws, ["commit", "-m", "base"])
        for commit in case.git_commits:
            for rel_path, body in commit.files.items():
                target = Path(ws) / rel_path
                if body is None:
                    if target.exists():
                        target.unlink()
                else:
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(body, encoding="utf-8")
            _run_git(ws, ["add", "-A"])
            _run_git(ws, ["commit", "--allow-empty", "-m", commit.message])

    return ws


def cleanup_workspace(ws: str) -> None:
    """Remove an ephemeral test workspace."""
    if ws and os.path.isdir(ws):
        shutil.rmtree(ws, ignore_errors=True)


def _format_entry_rel(rel: str) -> str:
    norm = rel.replace("\\", "/")
    if norm.startswith("./") or norm.startswith("/"):
        return norm
    return norm if "/" in norm else f"./{norm}"


def _module_entry_to_rel(entry: Any) -> Optional[str]:
    if not isinstance(entry, dict):
        return None
    path = entry.get("path")
    if isinstance(path, str) and path:
        return _format_entry_rel(path)
    name = entry.get("name")
    if isinstance(name, str) and name:
        return _format_entry_rel(name.replace(".", "/") + ".cinch")
    return None


def detect_entry_file(ws: str) -> Optional[str]:
    """Detect the primary .cinch entrypoint inside ws."""
    ws_path = Path(ws)
    pkg_path = ws_path / ".cinchpkg"
    if pkg_path.is_file():
        try:
            pkg = json.loads(pkg_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            pkg = None
        if isinstance(pkg, dict):
            modules = pkg.get("modules")
            if isinstance(modules, list) and modules:
                for mod in modules:
                    if isinstance(mod, dict) and mod.get("name") in ("Main", "main"):
                        rel = _module_entry_to_rel(mod)
                        if rel:
                            return rel
                for mod in modules:
                    if isinstance(mod, dict) and mod.get("facade") is True:
                        rel = _module_entry_to_rel(mod)
                        if rel:
                            return rel
                order = pkg.get("order")
                if isinstance(order, list) and order:
                    last_name = order[-1]
                    for mod in modules:
                        if isinstance(mod, dict) and mod.get("name") == last_name:
                            rel = _module_entry_to_rel(mod)
                            if rel:
                                return rel
                rel = _module_entry_to_rel(modules[-1])
                if rel:
                    return rel

    for candidate in ("main.cinch", "Main.cinch", "src/main.cinch", "src/Main.cinch"):
        cand_path = ws_path / candidate
        if cand_path.is_file():
            cur = ws_path
            exact = True
            for part in Path(candidate).parts:
                try:
                    if part not in os.listdir(cur):
                        exact = False
                        break
                except OSError:
                    exact = False
                    break
                cur = cur / part
            if exact:
                return _format_entry_rel(candidate)

    top_level = sorted(p for p in ws_path.glob("*.cinch") if p.is_file())
    if top_level:
        return _format_entry_rel(top_level[0].relative_to(ws_path).as_posix())

    recursive = sorted(p for p in ws_path.rglob("*.cinch") if p.is_file())
    if recursive:
        return _format_entry_rel(recursive[0].relative_to(ws_path).as_posix())

    return None


def _args_has_positional_target(args: list[str]) -> bool:
    skip_next = False
    for arg in args:
        if skip_next:
            skip_next = False
            continue
        if arg == "--":
            break
        if arg in _VALUE_FLAGS:
            skip_next = True
            continue
        if arg.startswith("-"):
            continue
        return True
    return False


def _with_entry_if_needed(args: list[str], entry: Optional[str]) -> list[str]:
    if not entry or _args_has_positional_target(args):
        return list(args)
    return [entry, *args]


def build_command(
    case: TestCase,
    *,
    ws: str,
    cinch: str,
    base: str,
) -> list[str]:
    """Build the CLI invocation for a non-LSP test case."""
    args: list[str] = expand_placeholders(list(case.args), ws=ws, cinch=cinch, base=base)
    entry = detect_entry_file(ws)
    has_cinchpkg = (Path(ws) / ".cinchpkg").is_file()

    if case.kind in ("check_pass", "check_fail"):
        return [cinch, "check", *_with_entry_if_needed(args, entry)]

    if case.kind in ("build_pass", "build_fail"):
        cmd = [cinch, "build", *_with_entry_if_needed(args, entry)]
        has_out = any(
            a in ("-o", "--output") or a.startswith("-o=") or a.startswith("--output=")
            for a in args
        )
        if not has_out:
            cmd.extend(["-o", str(Path(ws) / ".e2e_out_bin")])
        return cmd

    if case.kind in ("run_pass", "run_fail"):
        return [cinch, "run", *_with_entry_if_needed(args, entry)]

    if case.kind in ("test_pass", "test_fail"):
        if _args_has_positional_target(args) or has_cinchpkg:
            return [cinch, "test", *args]
        return [cinch, "test", *_with_entry_if_needed(args, entry)]

    if case.kind == "sarif":
        cmd = [cinch, "check", *_with_entry_if_needed(args, entry)]
        has_fmt = any(a == "--format" or a.startswith("--format=") for a in args)
        if not has_fmt:
            cmd.extend(["--format", "sarif"])
        return cmd

    if case.kind == "fix":
        if _args_has_positional_target(args) or has_cinchpkg:
            return [cinch, "fix", *args]
        return [cinch, "fix", *_with_entry_if_needed(args, entry)]

    if case.kind == "cli":
        return [cinch, *args]

    raise ValueError(f"Unsupported non-LSP case kind {case.kind!r}")


def execute_case(
    case: TestCase,
    *,
    ws: str,
    cinch: str,
    base: str,
    default_timeout_sec: float = 30.0,
) -> ExecResult:
    """Execute a TestCase inside an already-materialized workspace."""
    timeout_sec = (
        case.timeout_sec if case.timeout_sec is not None else default_timeout_sec
    )
    child_env = os.environ.copy()
    child_env["CINCH_BASE"] = base
    for k, v in case.env.items():
        child_env[k] = expand_placeholders(v, ws=ws, cinch=cinch, base=base)

    if case.kind == "lsp_session":
        expanded_reqs = expand_placeholders(
            list(case.lsp_requests), ws=ws, cinch=cinch, base=base
        )
        lsp_res = run_lsp_session(
            cinch=cinch,
            ws=ws,
            env=child_env,
            requests=expanded_reqs,
            timeout_sec=timeout_sec,
        )
        return ExecResult(
            exit_code=lsp_res.exit_code,
            stdout="",
            stderr=lsp_res.stderr,
            timed_out=lsp_res.timed_out,
            duration_ms=lsp_res.duration_ms,
            workspace=ws,
            command=[cinch, "lsp"],
            lsp_result=lsp_res,
            error=lsp_res.error,
        )

    cmd = build_command(case, ws=ws, cinch=cinch, base=base)
    start = time.monotonic()
    timed_out = False
    stdin_bytes = (
        expand_placeholders(case.stdin, ws=ws, cinch=cinch, base=base).encode("utf-8")
        if case.stdin is not None
        else None
    )

    proc = subprocess.Popen(
        cmd,
        cwd=ws,
        env=child_env,
        stdin=subprocess.PIPE if stdin_bytes is not None else subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    try:
        out_b, err_b = proc.communicate(input=stdin_bytes, timeout=timeout_sec)
        exit_code = proc.returncode
    except subprocess.TimeoutExpired:
        timed_out = True
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        out_b, err_b = proc.communicate()
        exit_code = -9

    duration_ms = (time.monotonic() - start) * 1000.0
    return ExecResult(
        exit_code=exit_code,
        stdout=out_b.decode("utf-8", errors="replace"),
        stderr=err_b.decode("utf-8", errors="replace"),
        timed_out=timed_out,
        duration_ms=duration_ms,
        workspace=ws,
        command=cmd,
    )
