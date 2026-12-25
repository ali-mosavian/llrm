#!/usr/bin/env python3
"""-Os EXE bytes of the targets whose description opts in (`[gate] os_bytes = true` in object.toml), for the landing gate.

    os_bytes.py --work DIR TARGET...   prints {key: bytes, or "refused: why"} as JSON, built with $LLRM_BIN

A key is a program's source path and its kept flags; a target other than the first is named after them.
"""

from __future__ import annotations

import argparse
import dataclasses
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "tools"), str(ROOT / "tools" / "dosbatch"), str(ROOT / "tools" / "bench")]

import linkrecipe  # noqa: E402
from rows_table import rows  # noqa: E402

REFUSED = "refused: "
ROWS_FILE = "docs/working/above-main-rows.md"


def gated_targets(description=None) -> list[str]:
    """The targets whose description (`description(target)`, its object.toml text; this tree's by default) asks the gate to hold their -Os bytes."""
    import tomllib

    targets = sorted(path.parent.parent.parent.name.removeprefix("llrm-") for path in (ROOT / "crates" / "target").glob("llrm-*/src/machines/object.toml"))
    read = (lambda target: tomllib.loads(description(target))) if description else linkrecipe.recipe
    return [target for target in targets if read(target).get("gate", {}).get("os_bytes")]


def relevant(files: list[str]) -> bool:
    """Whether a change can move an EXE's bytes: anything but docs (the link scripts, the runtime's flags and the bench builder are tools)."""
    return any(not (f.startswith("docs/") or f.endswith(".md")) for f in files)


def _key(source: Path, flags: list[str], target: str, first: str) -> str:
    """The program's source path, its content (an edited program is a new one, not a grown one), its flags and target."""
    content = hashlib.sha256(source.read_bytes()).hexdigest()[:8]
    return " ".join([f"{source.relative_to(ROOT)}#{content}", *flags, *([f"@{target}"] if target != first else [])])


def source_of(key: str) -> str:
    return key.split()[0].split("#")[0]


def _run_test_builds(target: str, first: str, work: Path) -> dict:
    """tests/run/c programs of `target`, by key: (build, path of the EXE)."""
    import dosbatch
    import run_tests

    found = {}
    for at, program in enumerate(run_tests.discover(["c"])):
        if program.source.suffix != ".c" or dosbatch.target_of(program.flags, dosbatch.REAL_MODE) != target:
            continue
        kept = run_tests.kept_flags(program.flags)
        one = dataclasses.replace(program, flags=["-Os", *kept])
        found.setdefault(_key(program.source, kept, target, first), lambda one=one, at=at: _exe_of(run_tests.build(one, work, f"c{at}")))
    return found


def _exe_of(built) -> Path | str:
    return built if isinstance(built, str) else built.path


def _bench_builds(target: str, first: str, work: Path) -> dict:
    """The bench's BASIC programs on our runtime (bq16), which is the real-mode target's."""
    import bench
    import dosbatch

    if target != dosbatch.REAL_MODE:
        return {}
    import qbbuild

    found = {}
    objects = []
    variants = [one for directory in sorted(bench.BENCH.iterdir()) if (directory / "bench.toml").exists() for one in bench.variants(directory) if one.language == "bq16"]

    def build(variant, at):
        if not objects:
            objects.append(qbbuild.runtimes(work / "runtime-Os"))
        made = bench.build(variant, "Os", work, f"b{at}", objects[0])
        return made if isinstance(made, str) else made[0]

    for at, variant in enumerate(variants):
        found.setdefault(_key(variant.source, [], target, first), lambda variant=variant, at=at: build(variant, at))
    return found


PRODUCERS = (_run_test_builds, _bench_builds)


def exe_bytes(exe: Path) -> int:
    """The EXE's bytes, less what pads an LE object to whole pages: a code change inside its last 4096 B page left the file's size as it was."""
    image = exe.read_bytes()
    header = struct.unpack_from("<I", image, 0x3C)[0] if len(image) >= 0x40 else 0
    if image[header : header + 2] != b"LE":
        return len(image)
    page, objects, count = (struct.unpack_from("<I", image, header + at)[0] for at in (0x28, 0x40, 0x44))
    padding = 0
    for index in range(count - 1):  # the last page of the image is stored short
        used, _, _, _, pages, _ = struct.unpack_from("<6I", image, header + objects + 24 * index)
        padding += max(0, pages * page - used)
    return len(image) - padding


def measure(targets: list[str], work: Path, jobs: int = 8) -> dict[str, int | str]:
    """Every gated program's -Os EXE bytes, or why it did not build."""
    builds = {}
    for target in targets:
        for producer in PRODUCERS:
            builds.update(producer(target, targets[0], work / target))
    for target in targets:
        (work / target).mkdir(parents=True, exist_ok=True)

    def one(build) -> int | str:
        try:
            made = build()
        except Exception as error:  # a tool's failure is this program's, not the run's
            made = f"{type(error).__name__}: {error}"
        return exe_bytes(made) if isinstance(made, Path) else REFUSED + str(made).strip()[-300:]

    # the bench runtime is built once, by the first bench program: the rest wait for it in order
    serial = [key for key in builds if "/bench/" in f"/{key}"]
    sizes = {key: one(builds[key]) for key in serial[:1]}
    with ThreadPoolExecutor(jobs) as pool:
        rest = [key for key in builds if key not in sizes]
        sizes.update(zip(rest, pool.map(lambda key: one(builds[key]), rest)))
    return dict(sorted(sizes.items()))


# A waived row's cause that starts with one of these takes its programs out of the net: the base's bytes are those of a wrong program, or of
# another ABI than the one the head is asked for.
UNJUDGED = ("base miscompile", "abi change")


def _waiver_rows(rows_diff: str) -> list[dict]:
    """The rows a diff of the rows file adds that are -Os bytes rows with a cause, an owner and an exit."""
    header = next(line for line in (ROOT / ROWS_FILE).read_text().splitlines() if line.startswith("| id |"))
    added = [line[1:] for line in rows_diff.splitlines() if line.startswith("+| ") and not line.startswith("+| id |")]
    return [row for row in rows("\n".join([header, "| --- |", *added])) if "Os" in row.get("level", "") and "bytes" in row.get("metric", "") and all(row.get(field) for field in ("cause", "owner", "exit"))]


def waived(rows_diff: str) -> set[str]:
    """The rows a diff of the rows file adds that excuse -Os bytes growth: level Os, metric bytes, a cause, an owner and an exit. A row names
    the programs it excuses in its program/module cell."""
    return {row["program/module"] for row in _waiver_rows(rows_diff)}


def unjudged(rows_diff: str) -> set[str]:
    """The program/module cells of the waived rows whose cause starts with one of UNJUDGED: judge leaves those programs out of the net and the grown list."""
    return {row["program/module"] for row in _waiver_rows(rows_diff) if row["cause"].strip().strip("`").startswith(UNJUDGED)}


base_wrong = unjudged  # the landing runner imports this module from the merged tree under its parity_squash of before the merge


def excused(key: str, programs: set[str]) -> bool:
    """Whether a waived row's program/module cell names the source path of `key`, whole."""
    named = re.compile(rf"(?<![\w./-]){re.escape(source_of(key))}(?![\w.-])")
    return any(named.search(cell) for cell in programs)


def judge(base: dict[str, int | str], head: dict[str, int | str], programs: set[str], apart: set[str] = frozenset()) -> tuple[list[str], str]:
    """(refusals, summary): at least one program built on both sides (a gate that measured nothing passed everything), net -Os bytes over the programs both sides built must not grow, a grown program needs a waived row, and a program the
    base built must build on the head. A program an `unjudged` row names (`apart`) is out of the net and the grown list, its bytes printed in the summary."""
    both_built = [key for key in base if key in head and isinstance(base[key], int) and isinstance(head[key], int)]
    left_out = [key for key in both_built if excused(key, apart)]
    common = [key for key in both_built if key not in left_out]
    net = sum(head[key] - base[key] for key in common)
    refusals = []
    if not both_built:
        refusals.append(f"no program was built on both sides ({len(base)} on the base, {len(head)} on the head): nothing was measured, so nothing is judged")
    if net > 0:
        refusals.append(f"net -Os bytes grow by {net} B over {len(common)} programs")
    grown = [key for key in common if head[key] > base[key]]
    refusals += [f"{key}: {base[key]} -> {head[key]} B; a row added to {ROWS_FILE} (level Os, metric bytes, cause, owner, exit) naming {source_of(key)} excuses it" for key in grown if not excused(key, programs)]
    refusals += [f"{key}: built on the base, not on the head ({head[key][len(REFUSED):][:160]})" for key in base if isinstance(base[key], int) and isinstance(head.get(key), str)]
    new = [key for key in head if key not in base]
    both = [key for key in base if isinstance(base[key], str) and isinstance(head.get(key), str)]
    summary = f"{len(common)} programs, net {net:+d} B, {len(grown)} grown" + (f", {len(left_out)} excluded: {' or '.join(UNJUDGED)}, {sum(head[key] - base[key] for key in left_out):+d} B ({'; '.join(f'{key} {base[key]} -> {head[key]} B' for key in left_out)})" if left_out else "") + (f", {len(new)} new (not counted)" if new else "") + (f", {len(both)} refused on both: {' '.join(both)[:200]}" if both else "")
    return refusals, summary


def toolchain_identity(bin_dir: Path) -> str:
    """What outside the tree decides the bytes: the clangs llrm-cc runs, the assembler and linker, and the Open Watcom libc."""
    import dosbatch
    import llrmbin

    tools = {name: hashlib.sha256((bin_dir / name).read_bytes()).hexdigest()[:16] if (bin_dir / name).exists() else "absent" for name in ("jwasm", "jwlink")}
    return f"{dosbatch.clang_identity()}|{tools}|{llrmbin.ow_tree().name}"


def cache_key(base: str, targets: list[str], bin_dir: Path) -> str:
    """The key of a base's measurement: the exact base sha, this tool, the gated targets and their flags, and the toolchain."""
    tool = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()[:16]
    return hashlib.sha256(f"{base}|{tool}|{' '.join(targets)}|-Os|{toolchain_identity(bin_dir)}".encode()).hexdigest()[:32]


def cache_dir() -> Path:
    return Path(os.environ.get("LAND_TMP") or "/tmp/landing") / "os-bytes"


def cached(key: str) -> dict | None:
    path = cache_dir() / f"{key}.json"
    return json.loads(path.read_text()) if path.is_file() else None


def remember(key: str, sizes: dict) -> None:
    cache_dir().mkdir(parents=True, exist_ok=True)
    scratch = cache_dir() / f".{key}.{os.getpid()}.tmp"
    scratch.write_text(json.dumps(sizes, sort_keys=True))
    scratch.replace(cache_dir() / f"{key}.json")


class Fault(RuntimeError):
    """The measurement failed: the tools', not a PR's."""


def measure_tree(tree: Path, bin_dir: Path, targets: list[str], work: Path) -> dict[str, int | str] | None:
    """`tree`'s own os_bytes.py over its bins (each side is measured by its own tools); None for a tree that has none."""
    if not (tree / "tools" / "os_bytes.py").is_file():
        return None
    env = {**os.environ, "LLRM_BIN": str(bin_dir)}
    try:
        done = subprocess.run([sys.executable, "tools/os_bytes.py", "--work", str(work), *targets], cwd=tree, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
        if done.returncode:
            raise Fault(f"os_bytes.py in {tree} exited {done.returncode}: {(done.stderr or done.stdout).strip()[-300:]}")
        return json.loads(done.stdout)
    except (subprocess.TimeoutExpired, json.JSONDecodeError, OSError) as error:
        raise Fault(f"os_bytes.py in {tree}: {error}") from error


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("targets", nargs="+")
    args = parser.parse_args()
    import linkrecipe

    if why := linkrecipe.unknown(args.targets):
        print(f"os_bytes: {why}", file=sys.stderr)
        return 2
    sizes = measure(args.targets, args.work)
    if not sizes:
        print(f"os_bytes: no program measured for {' '.join(args.targets)}", file=sys.stderr)
        return 2
    print(json.dumps(sizes, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
