#!/usr/bin/env python3
"""Compare Linux compiler profiles with the Cinch flamegraph viewer.

CPU inputs are 64-bit little-endian gperftools files. Heap inputs are
cinch_profile.py record --runtime-only directories from non-PIE executables.
Use the exact unstripped executable for each capture. See compiler-profiling.md.
"""

import argparse
import re
import struct
import subprocess
from bisect import bisect_right
from collections import Counter
from pathlib import Path


def symbol_name(name):
    prefix = "cinch.typed.m."
    if not name.startswith(prefix):
        return name
    raw = re.sub(
        rb"\$([0-9a-f]{2})",
        lambda m: bytes([int(m[1], 16)]),
        name[len(prefix):].encode(),
    )
    return raw.decode(errors="replace")


class Symbols:
    def __init__(self, exe):
        with exe.open("rb") as stream:
            header = stream.read(18)
        if header[:6] != b"\x7fELF\x02\x01" or header[16:] not in (b"\x02\0", b"\x03\0"):
            raise ValueError(f"{exe} must be a little-endian ELF64 executable")
        self.pie = header[16] == 3
        self.entries = {}
        output = subprocess.check_output(["nm", "-nSC", "--defined-only", exe], text=True)
        for line in output.splitlines():
            parts = line.split(maxsplit=3)
            if len(parts) == 4 and parts[2] in ("t", "T", "w", "W"):
                self.entries[int(parts[0], 16)] = (int(parts[1], 16), symbol_name(parts[3]))
        if not self.entries:
            raise ValueError(f"no text symbols in {exe}")
        self.starts = sorted(self.entries)

    def lookup(self, pc):
        index = bisect_right(self.starts, pc) - 1
        if index >= 0:
            start = self.starts[index]
            size, name = self.entries[start]
            if pc - start < size:
                return name
        return None


def read_cpu(data):
    """Read weighted leaf-first stacks followed by Linux process mappings."""
    pos = 0

    def words(n):
        nonlocal pos
        if pos + 8 * n > len(data):
            raise ValueError("truncated gperftools profile")
        result = struct.unpack_from(f"<{n}Q", data, pos)
        pos += 8 * n
        return result

    zero, length, version, micros, pad = words(5)
    if (zero, length, version, pad) != (0, 3, 0, 0) or not micros:
        raise ValueError("expected gperftools 64-bit CPU profile")
    stacks = Counter()
    while True:
        count, depth = words(2)
        if not 0 < depth <= 512:
            raise ValueError("bad gperftools stack depth")
        stack = words(depth)
        if not count:
            if stack != (0,) or not stacks:
                raise ValueError("invalid or empty gperftools profile")
            return stacks, micros * 1000, data[pos:].decode(errors="replace").splitlines()
        stacks[stack] += count


def load_address(maps, exe):
    # The Linux PIE produced by clang maps its first LOAD segment at vaddr 0.
    matches = [
        int(row[0].split("-")[0], 16)
        for line in maps
        if len(row := line.split(maxsplit=5)) == 6
        and Path(row[5]).name == exe.name and int(row[2], 16) == 0
    ]
    if len(matches) != 1:
        raise ValueError(f"expected a unique mapping for {exe.name}")
    return matches[0]


def select_cpu_stacks(stacks, parallel_frames):
    """Select whole call paths, including work on the initiating thread."""
    if parallel_frames == "all":
        return stacks
    inside = parallel_frames == "inside"
    return {
        stack: count
        for stack, count in stacks.items()
        if any("cinchruntime::par::" in frame or frame.startswith("cinch_par_")
               for frame in stack) == inside
    }


def cpu_view(exe, capture, parallel_frames="all"):
    stacks, period, maps = read_cpu(capture.read_bytes())
    symbols = Symbols(exe)
    start = load_address(maps, exe)
    bias = start if symbols.pie else 0
    addresses = {pc for stack in stacks for pc in stack}
    names = {pc: symbols.lookup(pc - bias) or "[unresolved]" for pc in addresses}
    resolved = Counter()
    for stack, count in stacks.items():
        resolved[tuple(names[pc] for pc in stack)] += count
    selected = select_cpu_stacks(resolved, parallel_frames)
    notes = ["Aggregate gperftools samples weighted by the nominal sampling period."]
    if parallel_frames != "all":
        notes.append(
            f"{sum(selected.values())} of {sum(resolved.values())} CPU samples "
            f"{parallel_frames} visible parallel runtime frames. "
            "Missing frames can hide parallel work. Samples do not measure elapsed time."
        )
    # The viewer's differential consumes whole-run weights. gperftools does
    # not preserve sample timestamps or the identity of the running task.
    rows = [[0, n * period, i, -1, "", None] for i, n in enumerate(selected.values())]
    return {
        "service": exe.name,
        "stacks": list(selected),
        "signals": {"cpu": {"unit": "nanoseconds", "period": period, "rows": rows}},
        "notes": notes,
    }


def heap_view(exe, capture, viewer):
    symbols = Symbols(exe)
    if symbols.pie:
        raise ValueError("relink with -no-pie before recording heap profiles")
    profile, spans, _ = viewer.load(capture)
    dictionary = profile["dictionary"]
    functions, strings = dictionary["functionTable"], dictionary["stringTable"]
    # The runtime records return addresses. Resolve against the instruction
    # immediately preceding the return, retaining existing labels on misses.
    for location in dictionary["locationTable"][1:]:
        name = symbols.lookup(int(location.get("address", 0)) - 1)
        if name:
            location["lines"] = [{"functionIndex": len(functions)}]
            functions.append({"nameStrindex": len(strings)})
            strings.append(name)
    view = viewer.analyze(profile, spans)
    view["service"] = exe.name
    return view


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=("cpu", "heap"))
    for side in ("before", "after"):
        parser.add_argument(side + "_exe", type=Path)
        parser.add_argument(side + "_capture", type=Path)
    parser.add_argument("-o", "--output", required=True, type=Path)
    parser.add_argument(
        "--parallel-frames", choices=("all", "inside", "outside"), default="all",
        help="filter CPU stacks by the presence of Cinch parallel runtime frames",
    )
    args = parser.parse_args()
    if args.kind != "cpu" and args.parallel_frames != "all":
        parser.error("--parallel-frames requires CPU profiles")
    import cinch_profile as viewer

    def load(exe, capture):
        if args.kind == "cpu":
            return cpu_view(exe, capture, args.parallel_frames)
        return heap_view(exe, capture, viewer)

    try:
        before = load(args.before_exe, args.before_capture)
        after = load(args.after_exe, args.after_capture)
        delta = viewer.differential(before, after)
        if args.parallel_frames != "all":
            if not delta["stacks"]:
                raise ValueError("no CPU stacks matched the parallel frame filter")
            delta["service"] += f" · {args.parallel_frames} parallel frames"
        viewer.report(delta, args.output)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
