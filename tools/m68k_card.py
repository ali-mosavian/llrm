#!/usr/bin/env python3
"""The m68k card: how many cells are at or under the best compiler, by the rulings, from `m68k_clk.py` output.

m68k_card.py CLK.tsv [CLK.tsv ...]      (cpu, program, level, ours_B, ours_clk, gcc_B, gcc_clk, ours_lib, gcc_lib per row)

Bytes are whole-program: the object's code plus the compiler-rt members it links (`ours_lib`, `gcc_lib`: gcc calls `__ashldi3` where ours
inlines the shift, shift64_variable -Os: 416 B code against gcc's 330 B code + 216 B of libcalls). A row without the lib columns counts code only; an empty lib cell (the link failed) leaves that side's bytes unmeasured.

A cell counts at or under the best by tools/verdict.py (-Os bytes, clocks on a byte tie; -O1/-O2/-O3 clocks), with no tolerance. The reference is gcc: the corpus matrix has no clang clocks. A deciding axis with no number on either side is
unmeasured: named, never counted as at or under.
"""
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import verdict  # noqa: E402
from m68k_worse_cells import settle_bounds  # noqa: E402


NOT_APPLICABLE = "not applicable"  # a program whose `// targets:` line leaves m68k out: no cell, counted apart


def number(text):
    """An exact clocks or bytes cell; a bound (`<=N`, `>=N`) is kept as text for `settle_bounds`."""
    text = text.strip()
    return int(text) if text.isdigit() else text if text[:2] in ("<=", ">=") and text[2:].isdigit() else None


def judged(level, ours_bytes, ours_clocks, gcc_bytes, gcc_clocks):
    return verdict.judge("m68k", level, (ours_bytes, ours_clocks), {"gcc": (gcc_bytes, gcc_clocks)})


def judge(level, ours_bytes, ours_clocks, gcc_bytes, gcc_clocks):
    """One of at_or_below, bytes_worse, clocks_worse, unmeasured."""
    found = judged(level, ours_bytes, ours_clocks, gcc_bytes, gcc_clocks)
    if found.sign is None:
        return "unmeasured"
    return f"{found.axis}_worse" if found.sign > 0 else "at_or_below"


def excess(level, *figures):
    """The overshoot in percent on the deciding axis, for ranking."""
    found = judged(level, *figures)
    return 100.0 * (found.ours / found.best - 1) if found.best else 0.0


def whole(code, library):
    """Code plus library bytes; None (unmeasured) when either is: a link that failed on a helper the archive lacks leaves the whole-program size unknown, not the code alone (widening_multiply -Os read ours 1587 B + 1366 B of library against gcc's bare 339 B)."""
    return None if code is None or library is None else code + library


def read(paths):
    rows = []
    for path in paths:
        for line in open(path):
            cells = line.rstrip("\n").split("\t")
            if cells[0] == "cpu" or len(cells) < 7:
                continue
            cpu, program, level = cells[:3]
            if cells[3].startswith("not applicable"):
                rows.append((cpu, program, level, NOT_APPLICABLE, None, None, None))
                continue
            ours_bytes, ours_clocks, gcc_bytes, gcc_clocks = (number(cell) for cell in cells[3:7])
            ours_lib, gcc_lib = (number(cells[at]) if len(cells) > at else 0 for at in (7, 8))
            # each side's clocks are its own; the pair column says whether they compare
            if len(cells) > 9 and cells[9] != "compared":
                ours_clocks = gcc_clocks = None
            sides = {"ours": (0, ours_clocks), "gcc": (0, gcc_clocks)}
            settle_bounds(sides)
            ours_clocks, gcc_clocks = sides["ours"][1], sides["gcc"][1]
            rows.append((cpu, program, level, whole(ours_bytes, ours_lib), ours_clocks, whole(gcc_bytes, gcc_lib), gcc_clocks))
    return rows


def card(rows):
    """{verdict: [(excess, cpu, program, level, ours_bytes, ours_clocks, gcc_bytes, gcc_clocks)]} over every row."""
    found = {"at_or_below": [], "bytes_worse": [], "clocks_worse": [], "unmeasured": [], "not_applicable": []}
    for cpu, program, level, *figures in rows:
        if figures[0] == NOT_APPLICABLE:
            found["not_applicable"].append((0.0, cpu, program, level, *figures))
            continue
        found[judge(level, *figures)].append((excess(level, *figures), cpu, program, level, *figures))
    return found


def main(paths):
    found = card(read(paths))
    total = sum(len(cells) for name, cells in found.items() if name != "not_applicable")
    print(f"cells {total}: at_or_below {len(found['at_or_below'])}, bytes_worse {len(found['bytes_worse'])}, "
          f"clocks_worse {len(found['clocks_worse'])}, unmeasured {len(found['unmeasured'])}, not applicable {len(found['not_applicable'])}")
    for name in ("clocks_worse", "bytes_worse"):
        for e, cpu, program, level, ob, oc, gb, gc in sorted(found[name], reverse=True)[:5]:
            print(f"{name} {cpu} {program} {level} +{e:.1f}%  ours {ob} B {oc} clk, gcc {gb} B {gc} clk")
    print("unmeasured: " + ", ".join(f"{c}/{p}/{l}" for _, c, p, l, *_ in found["unmeasured"][:12]))


if __name__ == "__main__":
    main(sys.argv[1:])
