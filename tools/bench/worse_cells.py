"""Cells where ours is worse than the best stored reference compiler, by tools/verdict.py.

    python3 tools/bench/worse_cells.py RESULTS.json... [--bench bench]

RESULTS are bench.py --json files (keys `program/language/level`, a program may be `parity/name`). A reference is a section
`[compiler.LEVEL]` of the program's expected.toml. tools/verdict.py says whether bytes or clocks rule at a level; bytes are the m16 owner
table's total (code + data; BASIC code + static). Only the judged axis lists a cell; data and static (data + bss, and a BASIC program's
run-time arrays) worse than the best are printed as notes.
A program with `references = false` is listed as "no ref"; a program with neither references nor that mark raises: a lookup that finds
nothing must not read as "nothing worse".
"""

import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(Path(__file__).parent.parent))
import m16_owner_table  # noqa: E402
import verdict  # noqa: E402

REFERENCES = {"c": ("ow", "bcc", "tc", "tcpp"), "bq16": ("bc", "pds71", "vbdos")}


class NoReferenceLookup(Exception):
    pass


class NoHelperBytes(Exception):
    """A stored C reference cell with no `helper_bytes`: measured before the library routines a program links were counted, so its
    `code_bytes` may read smaller than the program is (tc's recpow -O1: 211 B, 399 with its long divide and multiply)."""


def program_of(key: str) -> str:
    """`parity/algebra/c/O2` -> `parity/algebra`."""
    return key.rsplit("/", 2)[0]


def references(bench: Path, program: str, language: str, level: str) -> dict[str, dict] | None:  # noqa: C901
    """{compiler: its numbers} for the program at the level; None if the program says `references = false`."""
    folder = bench / program
    marked = tomllib.loads((folder / "bench.toml").read_text()) if (folder / "bench.toml").exists() else {}
    if marked.get("references") is False:
        return None
    path = folder / "expected.toml"
    if not path.exists():
        raise NoReferenceLookup(f"{program}: no expected.toml and not marked `references = false`")
    table = tomllib.loads(path.read_text())
    cells = {name: table[name][level] for name in REFERENCES[language] if level in table.get(name, {})}
    if language == "c":
        for name, cell in cells.items():
            if "helper_bytes" not in cell:
                raise NoHelperBytes(f"{program} {name}.{level}: no helper_bytes: re-measure with bench.py --references --bless")
    return cells


DATA_AXES = (("data_bytes", "data B"), ("static_bytes", "static B"))


def with_footprint(row: dict, program: str, name: str) -> dict:
    import bench

    return bench.with_footprint(row, bench.run_time_arrays(program, name))


def over(label: str, ours: int, best: int, name: str) -> str:
    return f"{label} {ours} vs {best}({name})" + (f" {100 * (ours - best) / best:+.1f}%" if best else "")


def strict(ours: dict, found: dict) -> list[str]:
    findings = []
    for axis, label in DATA_AXES:
        best = min(((numbers[axis], name) for name, numbers in found.items() if axis in numbers), default=None)
        if best and ours.get(axis, 0) > best[0]:
            findings.append(over(label, ours[axis], *best))
    return findings


def point(row: dict, program: str, name: str, priced: bool = False) -> tuple[int | None, int | None]:
    """(bytes, clocks) of a cell; `priced`: the clocks with each misaligned operand at 3 clk (`priced_clocks`), the verdict column (oversight, 2026-12-17)."""
    counted = m16_owner_table.counts({**row, "clocks": row.get("clocks", 0)}, program, name)
    return (counted["total"] if counted else None), row.get("priced_clocks" if priced else "clocks")


def worse(results: dict, bench: Path) -> tuple[list[tuple], list[str], list[str]]:
    """([(key, [finding])], [programs without references], [what could not be judged]). A missing column is reported, never skipped:
    the next-best column would stand in for the best one and understate the gap."""
    rows, none, missing = [], [], []
    for key, ours in results.items():
        program, language, level = program_of(key), key.split("/")[-2], key.split("/")[-1]
        if language not in REFERENCES or "code_bytes" not in ours:
            continue
        found = references(bench, program, language, level)
        if found is None:
            none.append(program)
            continue
        absent = [name for name in REFERENCES[language] if name not in found]
        if absent:
            missing.append(f"{key}: no stored {', '.join(absent)}")
        if not found:
            continue
        # Ours and every reference in one unit: priced where all carry it; a stored reference measured before `priced_clocks` is read on clocks, with a note.
        priced = "priced_clocks" in ours and all("priced_clocks" in numbers for numbers in found.values())
        if "priced_clocks" in ours and not priced:
            missing.append(f"note: {key}: a stored reference has no priced_clocks (re-bless with bench.py --references --bless): judged on clocks")
        judged = verdict.judge("x86-m16", level, point(ours, program, language, priced), {name: point(numbers, program, name, priced) for name, numbers in found.items()})
        findings = []
        if judged.sign is None:
            missing.append(f"{key}: unmeasured {judged.axis}")
        elif judged.sign > 0:
            findings.append(over({"bytes": "B", "clocks": "clk"}[judged.axis], judged.ours, judged.best, judged.who))
        # Not the judge's axis: switch/bq16 -O2 read worse on data 25 vs 19 while it won the verdict's clocks and ~600 B of total.
        missing += [f"note: {key}: {one}" for one in strict(with_footprint(ours, program, language), {name: with_footprint(numbers, program, name) for name, numbers in found.items()})]
        if findings:
            rows.append((key, findings))
    return rows, sorted(set(none)), missing


if __name__ == "__main__":
    import json

    bench = Path("bench")
    files = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
    if "--bench" in sys.argv:
        bench = Path(sys.argv[sys.argv.index("--bench") + 1])
        files = [file for file in files if file != str(bench)]
    failed = False
    for file in files:
        rows, none, missing = worse(json.loads(Path(file).read_text()), bench)
        for key, findings in rows:
            print(key, "; ".join(findings))
        print("no ref:", ", ".join(none) or "-")
        for line in missing:
            print(line if line.startswith("note: ") else f"MISSING {line}")
        failed = failed or any(not line.startswith("note: ") for line in missing)
    sys.exit(2 if failed else 0)
