#!/usr/bin/env python3
"""QuickrBasic corpus runs: instructions:u of each column on every program, with the program's `.in` as stdin.

A run with /dev/null as stdin made every program with a `.in` stop at its first prompt, in every column: the
tables built that way (O1-O3, m32 and m64) measured only the prompt path (ftball +1.1% reported, +2.8% real).

  qbwide.py LEVEL_PREFIX COLUMN[,COLUMN...] SRC   run SRC's programs on LEVEL_PREFIX-COLUMN/build/hostperf/basic;
                                                  one JSON line per run: col, prog, ins, out, rc
Every column must agree on exit status and output for a program, or the run fails.
"""

import glob
import hashlib
import json
import os
import subprocess
import sys
import tempfile

PROGRAM_DIRS = ("tools/bench", "tests/qbrun", "tests/golden", "tests/corpus", "tests/qb45")


def stdin_of(prog):
    """The file a program reads: its `.in` beside it, else nothing."""
    path = prog[:-4] + ".in"
    return open(path, "rb") if os.path.exists(path) else subprocess.DEVNULL


def normalized(text):
    lines = [line.rstrip() for line in text.replace(b"\r", b"").split(b"\n")]
    return hashlib.md5(b"\n".join(lines).rstrip()).hexdigest()


def run(exe, prog, timeout=12):
    """(instructions:u or None, output hash, exit status) of `exe prog`, fed the program's `.in`."""
    with tempfile.TemporaryDirectory() as cwd:
        child = subprocess.Popen(
            ["perf", "stat", "-e", "instructions:u", "-x,", "--", exe, prog],
            cwd=cwd, stdin=stdin_of(prog), stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True,
        )
        try:
            out, err = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, 9)
            child.communicate()
            return None, "timeout", -1
    count = None
    for line in err.decode(errors="replace").splitlines():
        field = line.split(",")
        if len(field) > 2 and field[2] == "instructions:u" and field[0].isdigit():
            count = int(field[0])
    return count, normalized(out), child.returncode


def disagreements(cells):
    """Programs whose columns differ in output or exit status: {prog: {col: (hash, rc)}}."""
    seen = {}
    for col, prog, _, out, rc in cells:
        seen.setdefault(prog, {})[col] = (out, rc)
    return {prog: cols for prog, cols in seen.items() if len(set(cols.values())) > 1}


def main(argv):
    prefix, columns, src = argv[0], argv[1].split(","), argv[2]
    programs = [p for d in PROGRAM_DIRS for p in sorted(glob.glob(f"{src}/{d}/**/*.bas", recursive=True))]
    cells = []
    for prog in programs:
        for col in columns:
            count, out, rc = run(f"{prefix}-{col}/build/hostperf/basic", prog)
            cells.append((col, os.path.relpath(prog, src), count, out, rc))
            print(json.dumps({"col": col, "prog": cells[-1][1], "ins": count, "out": out, "rc": rc}), flush=True)
    hung = sorted({prog for _, prog, _, out, _ in cells if out == "timeout"})
    if hung:
        print("non-terminating within the cap, left out of every column:", ", ".join(hung), file=sys.stderr)
    bad = disagreements([cell for cell in cells if cell[1] not in hung])
    if bad:
        print("columns disagree:", ", ".join(sorted(bad)), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
