#!/usr/bin/env python3
"""m64_worse_cells.py MATRIX.tsv: the cells where ours is bigger than the best of gcc and clang, from a matrix64 table, on two axes:
`code` (padding-free executable bytes) and `code+data` (plus the object's data: tools/ab/object_bytes.py, .data, .rodata, .bss and the
small-data forms; an earlier column left .bss out and undercounted zero-filled data, grep 81 B against 3137 B).
Both axes are listed at every level. The last column says whether tools/verdict.py judges that level on bytes (`judged`) or on clocks,
which this table has none of (`reported`).

    m64_worse_cells.py MATRIX.tsv          the table
    m64_worse_cells.py --data OBJECT       the DATA bytes of one object, as the matrix prints them

A table whose header does not say `data=object_bytes` was built with that older column and is refused. So is one that does not say
`code_bytes padding-free`: code is judged without alignment padding in every column, and padding is reported as its own column (`pad`,
emitted text less code). A column whose code exceeds its emitted text, or that has no emitted text, was measured another way (padding on
one side only) and is refused like a missing number.

A table must also say `reloc=-fPIE` (the external columns are built PIE, as ours is) and `bench=<commit>`, the commit whose bench sources it
was built from; a program whose sources (`bench/P/*.c`, `*.h`, `bench/bench_io.h`, `runtime/shared/posix`) changed after that commit, in this
checkout, is stale and listed (exit 2): the 11-09 sfm16 rows were built before #8706 made `unsigned long` 32-bit, and a gap was chased on
the old program.

A table must also say `compiler=<commit>`, the commit its `ours` column was built from, and is refused when more than MAX_LANDINGS commits
touching crates/ have landed since: the 11-09 table was 95 landings old by the next morning, and its unchanged-source rows were stale as gaps.

`--allow-stale` lists an aged or source-stale table anyway and prints its age (`AGE ...`, `STALE ...` on stderr): not to be quoted as current.

A cell with no number for ours, gcc or clang is refused (exit 2, listed), never compared against the next-best column: a missing
reference understated the z80 gaps by up to 1.7 kB."""
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ab"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import verdict  # noqa: E402

DATA_MARK = "data=object_bytes"
PAD_MARK = "code_bytes padding-free"
RELOC_MARK = "reloc=-fPIE"
MAX_LANDINGS = 30  # first-parent commits touching crates/ between the table's compiler and this checkout (the tip took 95 in 11 h on 11-09/10)
SHARED_SOURCES = ("bench/bench_io.h", "runtime/shared/posix")


def object_data(obj: Path) -> int:
    """The DATA bytes of one x86-64 object: the one reader (tools/ab/object_bytes.py), never a second implementation."""
    import object_bytes

    return object_bytes.object_bytes("x86_64-linux", obj)[1]

COLUMNS = ("ours", "gcc", "clang")


def compiler_landings(built: str, repo: Path) -> int:
    """Commits touching the compiler (crates/) that landed after commit `built`, which built the table's `ours` column."""
    done = subprocess.run(["git", "-C", str(repo), "rev-list", "--count", "--first-parent", f"{built}..HEAD", "--", "crates"], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"compiler commit {built} is not a commit of {repo}: the table cannot be checked for age")
    return int(done.stdout)


def stale_programs(programs: list[str], built: str, repo: Path) -> list[str]:
    """The programs whose compiled sources changed after commit `built` (not an ancestor of it): rows measured on another program than the tip's."""

    def git(*args: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)

    if git("cat-file", "-e", f"{built}^{{commit}}").returncode:
        sys.exit(f"bench commit {built} is not a commit of {repo}: the table cannot be checked for staleness")
    stale = []
    for program in programs:
        paths = [f"bench/{program}/*.c", f"bench/{program}/*.h", *SHARED_SOURCES]
        last = git("log", "-1", "--format=%H", "--", *paths).stdout.strip()
        if last and git("merge-base", "--is-ancestor", last, built).returncode:
            stale.append(program)
    return stale


def cells(lines: list[str]) -> dict[tuple[str, str], dict[str, tuple[str, str, str]]]:
    """(program, level) -> compiler -> (code_bytes, data_bytes, emitted_text_bytes) as text."""
    found: dict[tuple[str, str], dict[str, tuple[str, str, str]]] = defaultdict(dict)
    for line in lines:
        f = line.rstrip("\n").split("\t")
        if len(f) >= 7 and not line.startswith(("#", "target")) and f[3] in COLUMNS:
            found[(f[1], f[2])][f[3]] = (f[4], f[6], f[5])
    return found


def padding(table: dict[tuple[str, str], dict[str, tuple[str, str, str]]]) -> dict[tuple[str, str], dict[str, int]]:
    """(program, level) -> compiler -> alignment padding bytes (emitted text less padding-free code); only for cells `worse` accepts."""
    return {key: {c: int(row[c][2]) - int(row[c][0]) for c in COLUMNS} for key, row in table.items() if not unusable(row)}


def unusable(row: dict[str, tuple[str, str, str]]) -> list[str]:
    """Why a cell cannot be compared: a missing code, data or emitted-text number, or code above the emitted text (not padding-free)."""
    why = []
    for c in COLUMNS:
        parts = row.get(c, ("", "", ""))
        if not all(part.isdigit() for part in parts[:2]):
            why.append(f"no {c}")
        elif not parts[2].isdigit():
            why.append(f"{c} has no emitted text, its padding cannot be told")
        elif int(parts[0]) > int(parts[2]):
            why.append(f"{c} code {parts[0]} above its emitted text {parts[2]}: not padding-free, padding on one side only")
    return why


AXES = {"code": lambda code, data: code, "code+data": lambda code, data: code + data}


def status(level: str) -> str:
    return "judged" if verdict.rule("x86-m64", level)[0] == verdict.BYTES else "reported"


def worse(table: dict[tuple[str, str], dict[str, tuple[str, str, str]]]) -> tuple[list[tuple[str, str, str, int, int]], list[str]]:
    """Rows (axis, program, level, ours, best); a missing code or data number is refused, never read as zero."""
    missing, rows = [], []
    for (program, level), row in sorted(table.items()):
        gone = unusable(row)
        if gone:
            missing.append(f"{program} {level}: {', '.join(gone)}")
            continue
        for axis, size in AXES.items():
            value = {c: size(int(row[c][0]), int(row[c][1])) for c in COLUMNS}
            found = verdict.judge("x86-m64", "Os", (value["ours"], None), {c: (value[c], None) for c in ("gcc", "clang")})  # a size comparison: the -Os rule
            if found.sign == 1:
                rows.append((axis, program, level, value["ours"], found.best))
    return rows, missing


if __name__ == "__main__":
    args = sys.argv[1:]
    allow_stale = "--allow-stale" in args
    repo = Path(__file__).resolve().parents[2]
    if "--repo" in args:  # the checkout the age is counted in (tests)
        repo = Path(args[args.index("--repo") + 1])
        del args[args.index("--repo") : args.index("--repo") + 2]
    args = [a for a in args if a != "--allow-stale"]
    if args[0] == "--data":
        print(object_data(Path(args[1])))
        sys.exit(0)
    text = open(args[0]).read()
    if DATA_MARK not in text.splitlines()[0]:
        sys.exit(f"{args[0]}: the header does not say {DATA_MARK}: its data column left .bss out; rebuild the table")
    if PAD_MARK not in text.splitlines()[0]:
        sys.exit(f"{args[0]}: the header does not say {PAD_MARK}: its code column may carry alignment padding on one side only; rebuild the table")
    if RELOC_MARK not in text.splitlines()[0]:
        sys.exit(f"{args[0]}: the header does not say {RELOC_MARK}: the external columns may be built another way than ours; rebuild the table")
    built = re.search(r"\bbench=([0-9a-f]{7,40})\b", text.splitlines()[0])
    if not built:
        sys.exit(f"{args[0]}: the header does not say bench=<commit>: its sources cannot be checked against the tip; rebuild the table")
    compiler = re.search(r"\bcompiler=([0-9a-f]{7,40})\b", text.splitlines()[0])
    if not compiler:
        sys.exit(f"{args[0]}: the header does not say compiler=<commit>: the age of its `ours` column cannot be told; rebuild the table")
    # --allow-stale: an aged table is still listed, with its age on stderr: the guard stops quoting, not judging.
    age = compiler_landings(compiler.group(1), repo)
    print(f"AGE compiler {compiler.group(1)} is {age} landings behind this checkout (limit {MAX_LANDINGS})", file=sys.stderr)
    if age > MAX_LANDINGS and not allow_stale:
        sys.exit(f"{args[0]}: its compiler {compiler.group(1)} is {age} landings behind this checkout (limit {MAX_LANDINGS}): rebuild the table, or --allow-stale to list it anyway")
    table = cells(text.splitlines())
    old = stale_programs(sorted({program for program, _ in table}), built.group(1), repo)
    if old:
        message = f"{args[0]}: built from bench {built.group(1)}; sources changed since for {', '.join(old)}: re-run those rows"
        if not allow_stale:
            sys.exit(message + " (or --allow-stale to list it anyway)")
        print("STALE", message, file=sys.stderr)
    rows, missing = worse(table)
    pad = padding(table)
    for axis, program, level, ours, best in sorted(rows, key=lambda r: (r[0], -(r[3] - r[4]) / max(r[4], 1))):
        print(f"{axis}\t{program}\t{level}\t{ours}\t{best}\t{100 * (ours - best) / max(best, 1):+.1f}%\tpad {pad[(program, level)]['ours']}/{pad[(program, level)]['gcc']}/{pad[(program, level)]['clang']}\t{status(level)}")
    for line in missing:
        print("MISSING", line, file=sys.stderr)
    sys.exit(2 if missing else 0)
