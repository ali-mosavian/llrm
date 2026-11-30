#!/usr/bin/env python3
"""Maps each red of a root run to the row that owns it.

    tools/root_reds.py RUN_OUTPUT [--rows root-reds.md] [--diff PARENT_RUN_OUTPUT]

A red is a cargo `test NAME ... FAILED` (named `FILE::NAME`, FILE the test binary's file) or a run_tests `FAIL  c/NAME.c ...` (named `run_tests:c/NAME.c`).
Each row of the rows file's table has a `tests` cell: comma-separated fnmatch globs over those names. Prints each red as `OWNED name: row (owner)` or `UNOWNED name`;
exit 1 if any is UNOWNED, exit 2 if a name matches two rows. `--diff` also prints `NEW` and `GONE` names against the parent run and exits 1 on a NEW red.
The rows file is the coordinator's `~/scratch/handoff/root-reds.md` (regenerated, many hands); `--rows` or ROOT_REDS_ROWS names another.
"""
from __future__ import annotations

import argparse
import fnmatch
import os
import re
import sys
from pathlib import Path

ROWS = Path(os.environ.get("ROOT_REDS_ROWS") or Path.home() / "scratch/handoff/root-reds.md")


def reds(text: str) -> set[str]:
    """The red names of a root run's output."""
    found, current = set(), "lib"
    for line in text.splitlines():
        if running := re.search(r"Running (?:unittests )?\S*?tests/(\w+)\.rs|Running unittests", line):
            current = running[1] or "lib"
        elif red := re.match(r"test (\S+) \.\.\. FAILED", line):
            found.add(f"{current}::{red[1]}")
        elif red := re.match(r"FAIL\s+([^\s\[:]+)", line):
            found.add(f"run_tests:{red[1]}")
    return found


def rows(text: str) -> list[tuple[str, str, list[str]]]:
    """(row label, owner, globs) of each table row that has a `tests` cell."""
    table = [[cell.strip() for cell in line.strip().strip("|").split("|")] for line in text.splitlines() if line.startswith("|")]
    if not table or "tests" not in table[0]:
        raise SystemExit("root_reds: the rows file has no `tests` column")
    header = table[0]
    found = []
    for cells in table[2:]:
        row = dict(zip(header, cells))
        found.append((row[header[0]], row.get("owner", "?"), [glob.strip() for glob in row.get("tests", "").split(",") if glob.strip()]))
    return found


def owners(names: set[str], table: list[tuple[str, str, list[str]]]) -> tuple[list[str], int]:
    """Lines for each red and the exit code: 1 when one is unowned, 2 when a name matches two rows."""
    lines, code = [], 0
    for name in sorted(names):
        hits = [(label, owner) for label, owner, globs in table if any(fnmatch.fnmatchcase(name, glob) for glob in globs)]
        if len(hits) > 1:
            lines.append(f"AMBIGUOUS {name}: rows " + " | ".join(label for label, _ in hits))
            code = 2
        elif hits:
            lines.append(f"OWNED {name}: {hits[0][0]} ({hits[0][1]})")
        else:
            lines.append(f"UNOWNED {name}")
            code = code or 1
    return lines, code


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", type=Path)
    parser.add_argument("--rows", type=Path, default=ROWS)
    parser.add_argument("--diff", type=Path, metavar="PARENT_RUN")
    args = parser.parse_args(argv)
    now = reds(args.run.read_text(errors="replace"))
    lines, code = owners(now, rows(args.rows.read_text()))
    if args.diff:
        before = reds(args.diff.read_text(errors="replace"))
        lines += [f"NEW {name}" for name in sorted(now - before)] + [f"GONE {name}" for name in sorted(before - now)]
        code = code or (1 if now - before else 0)
    print("\n".join(lines) if lines else "root_reds: no reds")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
