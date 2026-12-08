#!/usr/bin/env python3
"""The 6502 cells of tools/byte_ratchet.py: ours_cr.py over the corpus programs for the 6502 at one level, as rows
`program<TAB>bytes` (the linked image of ours_cr: the program and the runtime members the link pulls, pad 0) or
`program<TAB>no:ours_cr:VERDICT why` for a program that does not build or pass.

    ratchet_cells.py LLRM_CC LEVEL OUT.tsv [--column bytes|clks]

Programs that are not for the 6502 (`// targets:`) and files with no .out are not cells. `--column clks` is the sim65
clocks of the same run."""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SKIPPED = ("N/A", "NO-OUT")


def rows(results, column):
    """The rows of ours_cr's [program, verdict, detail] results."""
    out = []
    for program, verdict, detail in results:
        if verdict in SKIPPED:
            continue
        out.append(f"{program}\t{detail[column]}" if verdict == "PASS" else f"{program}\tno:ours_cr:{verdict} {detail}")
    return out


def main(argv):
    column = "bytes"
    if "--column" in argv:
        at = argv.index("--column")
        column = argv[at + 1]
        argv = argv[:at] + argv[at + 2:]
    cc, level, out = argv
    if column not in ("bytes", "clks"):
        sys.exit(f"ratchet_cells: --column {column}: bytes or clks")
    env = {**os.environ, "OURS_RT": str(ROOT / "crates/target/llrm-6502/runtime/mos_rt.s"), "OURS_PADS": "0"}
    with tempfile.TemporaryDirectory(prefix="ratchet-cells-") as work:
        table = Path(work) / "ours.tsv"
        done = subprocess.run([sys.executable, str(HERE / "ours_cr.py"), cc, level, str(table)], env=env, capture_output=True, text=True)
        if done.returncode or not Path(f"{table}.json").exists():
            sys.exit(f"ratchet_cells: ours_cr failed (exit {done.returncode}): {(done.stderr + done.stdout)[-600:]}")
        results = json.loads(Path(f"{table}.json").read_text())
    Path(out).write_text("\n".join(rows(results, column)) + "\n")


if __name__ == "__main__":
    main(sys.argv[1:])
