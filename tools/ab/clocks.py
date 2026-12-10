#!/usr/bin/env python3
"""clocks.py DIST LEVEL OUT.json [FILE...]: user-mode instructions of tests/run/c programs, ours (DIST/llrm-cc) against gcc and clang.

One run of the whole program, minus the same link's empty main. `instr` is therefore net of the ~136k start-up: a whole-process callgrind ratio is diluted by its ~167k (recsum +1k: 1.048 here, 1.005 whole). The output must equal the .lp64.out file where there is one, else the .out file.

A count is read the one way for every column and every run (`count`): the binary is copied to a path of one fixed length, run
under `env -i` with ASLR off, and the least of three runs is taken. The libc start-up scales with the length of argv[0] (+56
instructions for 8 more characters) and of the environment (+235 for one 300-byte variable, -25788 under `env -i`), so a binary
called `tag.ours` beside one called `tag.clang`, or the same one run from another shell, read differently: a cell that tied
with the best of gcc and clang flipped from counted to not on no code change (6 O2 and 39 O3 cells, 2026-11-15).
`verdicts` reports a cell as gained or lost only where its count moved by more than 1%, more than the spread of the repeats
(`instr` is the least, `max` the most) and more than `FLOOR` instructions: perf reads one binary 28 apart (142592..142620)
from run to run, so a net count of 40 "moved" 70% on no code change. A cell whose bar is within that noise is re-read with
callgrind (`ir`, deterministic) in every column, and the verdict then uses it.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
import bar_compilers  # noqa: E402
import cell_flags  # noqa: E402
import corpus_targets  # noqa: E402
import vs_external  # noqa: E402

SCRATCH = Path(tempfile.gettempdir()) / "llrm-clocks"
TARGET = "x86_64-linux"
UNWIND = "-fno-asynchronous-unwind-tables"
REPEATS = 3
MOVED = 0.01
FLOOR = 50  # instructions: a perf delta this small is not a claim


def is_cell(source: str, path: Path | None = None) -> bool:
    """Whether the program is for x86_64 (its `// targets:` line): the others are not cells of this matrix."""
    return corpus_targets.applies(TARGET, source, path)


def compile_lines(dist: str, source: str, level: str) -> dict[str, list[str] | None]:
    """The compile line (without `-c SRC -o OUT`) of each column, as the size matrix builds them (`vs_external`): the
    programs' own `// flags:` words on every column, gcc's in its spelling, no distro defaults (endbr64, canary) on the
    bars. None where the column cannot be built (gcc: a program that splits on the compiler, a flag gcc lacks)."""
    external = vs_external.external_commands(source, f"-{level}")
    # Every column keeps its frames at compile time (`strip_unwind` drops them before the link).
    for line in external.values():
        if line is not None and UNWIND in line:
            line.remove(UNWIND)
    return {
        "ours": [f"{dist}/llrm-cc", "-m64", f"-{level}", "-w", *cell_flags.cell_flags(source), *vs_external.INCLUDE],
        **external,
    }


def strip_unwind(obj: Path) -> None:
    """Drop `.eh_frame` from `obj`. A static program's start-up walks every FDE (`get_pc_range`, ~55 instructions each), so
    the count read the number of functions a column emitted frames for, not its code: atomic_rmw_loop -O3 ours +1,003
    over the pin with 20 FDEs (9 FunctionSpecializer clones) against 11, though ours ran fewer instructions."""
    subprocess.run(["objcopy", "-R", ".eh_frame", str(obj)], check=True)


def link_column(obj: Path, exe: Path, extra: list[str] | None = None) -> bool:
    """Link a column's object into the static program the matrix counts: frames dropped first (`strip_unwind`)."""
    strip_unwind(obj)
    link = sh([bar_compilers.gcc(), "-static", "-no-pie", "-o", str(exe), str(obj), *(extra if extra is not None else
              [str(Path(__file__).with_name("clocks_report.c")), "-lm"])])
    return link.returncode == 0


def sh(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=300, **kw)


def perf_once(home: Path) -> int | None:
    """One `instructions:u` reading of `./p` in `home`, in an empty environment."""
    done = sh(["env", "-i", "setarch", "-R", "perf", "stat", "-x,", "-e", "instructions:u", "./p"], cwd=home)
    for line in done.stderr.splitlines():
        field = line.split(",")
        if len(field) > 2 and field[2].startswith("instructions") and field[0].isdigit():
            return int(field[0])
    return None


def canonical(exe: Path, read):
    """`read(home)` for `exe` copied to a path of one fixed length (`home/p`), then removed."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    home = Path(tempfile.mkdtemp(prefix="c", dir=SCRATCH))  # mkdtemp's names are one length
    try:
        shutil.copy2(exe, home / "p")
        return read(home)
    finally:
        shutil.rmtree(home, ignore_errors=True)


def measure(exe: Path, repeats: int = REPEATS) -> tuple[int, int] | None:
    """The least and the most `instructions:u` of `repeats` runs of `exe` (`canonical`)."""
    def read(home):
        runs = [n for n in (perf_once(home) for _ in range(repeats)) if n is not None]
        return (min(runs), max(runs)) if runs else None
    return canonical(exe, read)


def count(exe: Path, repeats: int = REPEATS) -> int | None:
    """The least `instructions:u` of `repeats` runs of `exe` copied to a canonical path, in an empty environment."""
    got = measure(exe, repeats)
    return None if got is None else got[0]


def callgrind_ir(exe: Path) -> int | None:
    """Instructions executed by `exe` under callgrind (`canonical`, empty environment): the same on every run."""
    def read(home):
        done = sh(["env", "-i", "valgrind", "--tool=callgrind", "--callgrind-out-file=cg.out", "./p"], cwd=home)
        for line in done.stderr.splitlines():
            if "Collected :" in line:
                return int(line.split("Collected :")[1].split()[0])
        return None
    return canonical(exe, read)


def expected_output(source: Path) -> str | None:
    """What the program prints on an LP64 target (x86_64): `NAME.lp64.out` where the program prints different values for a
    64-bit `long`, else `NAME.out`. The ILP32 file read for 24 programs made 42 cells "not ok" for ours, gcc and clang
    alike, and left them out of every count (2026-11-15)."""
    for suffix in (".lp64.out", ".out"):
        if source.with_suffix(suffix).exists():
            return source.with_suffix(suffix).read_text()
    return None


def moved(was: int, now: int, tolerance: float = MOVED) -> bool:
    """A count that changed by more than `tolerance` of the old one."""
    return abs(now - was) > tolerance * max(was, 1)


def verdicts(base: dict, new: dict) -> dict[str, list[str]]:
    """The cells of two runs (`rows` of a result) whose count moved, split by whether `ours` now beats the best of gcc and clang.

    gained: moved and ours is at or under the best now, was not before. lost: the reverse. A cell that did not move by more
    than 1% is neither, whatever side of a tie it landed on. gcc and clang are the same binaries in both runs, so a change in
    either column is drift of the instrument (merge_icmps_fields: both fell 4-5% on no code change): `ours` must move by more
    than the larger of 1% and that drift.
    """
    def best(cell, key):
        return min(cell[column][key] for column in ("gcc", "clang") if cell[column].get(key) is not None)

    out: dict[str, list[str]] = {"gained": [], "lost": [], "moved": []}
    for name in sorted(base.keys() & new.keys()):
        was, now = base[name], new[name]
        # Both runs re-read the cell with callgrind: its counts are exact, so no spread or floor applies.
        key = "ir" if all(c.get("ir") is not None for run in (was, now) for c in run.values() if isinstance(c, dict)) else "instr"
        try:
            before, after = was["ours"][key], now["ours"][key]
            old_best, new_best = best(was, key), best(now, key)
        except (KeyError, TypeError, ValueError):
            continue
        if before is None or after is None:
            continue
        drift = max(
            (abs(now[column][key] - was[column][key]) / max(was[column][key], 1)
             for column in ("gcc", "clang")
             if was[column].get(key) is not None and now[column].get(key) is not None),
            default=0,
        )
        if not moved(before, after, max(MOVED, drift)):
            continue
        if key == "instr":
            noise = max([FLOOR] + [run["ours"]["max"] - run["ours"]["instr"] for run in (was, now) if run["ours"].get("max") is not None])
            if abs(after - before) <= noise:
                continue
        out["moved"].append(name)
        if after <= new_best and before > old_best:
            out["gained"].append(name)
        elif after > new_best and before <= old_best:
            out["lost"].append(name)
    return out


def main(argv: list[str]) -> int:
    dist, level, out = argv[0], argv[1], argv[2]
    stamp = bar_compilers.stamp()  # resolves both bars first: a wrong compiler stops the run before any cell
    print(stamp, end="")
    files = [Path(f) for f in argv[3:]] or sorted((ROOT / "tests/run/c").glob("*.c"))
    files = [f for f in files if is_cell(f.read_text(), f)]
    work = Path(tempfile.mkdtemp(prefix="clocks-"))

    def build(column: str, source: Path, tag: str):
        obj, exe = work / f"{tag}.{column}.o", work / f"{tag}.{column}"
        line = compile_lines(dist, source.read_text(), level)[column]
        if line is None:
            return None, "no column"
        env = {**os.environ, "LLRM_CC_TARGET": TARGET} if column == "ours" else None
        done = sh([*line, "-c", str(source), "-o", str(obj)], env=env)
        if done.returncode:
            return None, "compile"
        return (exe, None) if link_column(obj, exe) else (None, "link")

    empty = work / "empty.c"
    empty.write_text("int main(void){return 0;}\n")
    base, base_ir = {}, {}
    for column in ("ours", "gcc", "clang"):
        exe, _ = build(column, empty, "empty")
        base[column] = count(exe) if exe else None
        base_ir[column] = callgrind_ir(exe) if exe else None

    def one(source: Path):
        tag, row, exes = source.stem, {}, {}
        want = expected_output(source)
        for column in ("ours", "gcc", "clang"):
            exe, why = build(column, source, tag)
            if not exe:
                row[column] = {"error": why}
                continue
            try:
                ran = sh([str(exe)], cwd=source.parent)
            except subprocess.TimeoutExpired:
                row[column] = {"error": "timeout"}
                continue
            if ran.returncode != 0:
                row[column] = {"error": "exit"}
                continue
            got = measure(exe)
            row[column] = {"instr": None if got is None else got[0] - base[column],
                           "max": None if got is None else got[1] - base[column],
                           "out": ran.stdout, "ok": want is None or ran.stdout == want}
            exes[column] = exe
        reread(row, exes)
        return tag, row

    def reread(row, exes):
        """Where ours is within the noise of the best bar, read every column with callgrind (`ir`)."""
        try:
            bar = min(row[c]["instr"] for c in ("gcc", "clang") if row[c].get("instr") is not None)
            ours = row["ours"]
            noise = max(FLOOR, ours["max"] - ours["instr"])
        except (KeyError, TypeError, ValueError):
            return
        if ours.get("instr") is None or abs(ours["instr"] - bar) > noise:
            return
        for column, exe in exes.items():
            ir = callgrind_ir(exe)
            if ir is not None and base_ir[column] is not None:
                row[column]["ir"] = ir - base_ir[column]

    with ThreadPoolExecutor(int(os.environ.get("CLOCKS_JOBS", "6"))) as pool:
        rows = dict(pool.map(one, files))
    shutil.rmtree(work, ignore_errors=True)
    json.dump({"level": level, "compilers": stamp.splitlines(), "base": base, "rows": rows}, open(out, "w"), indent=1)
    print("CLOCKS-DONE", len(rows))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
