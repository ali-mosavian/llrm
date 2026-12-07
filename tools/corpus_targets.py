#!/usr/bin/env python3
"""Which targets a tests/run/c program is for: its `// targets:` line (in the first lines, after `// flags:` and `// link:`).

A program with no line is for every target.

Flags for one target family only go on `// flags-FAMILY: ...` (`flags_for`; m68k first), never on the shared `// flags:` line, which keeps
its meaning for every other target (the x86 rows read `-mcmodel` there; clang rejects `-mcmodel=medium` on i386 and on m68k). A flag
only a backend takes, not clang, is listed on the target's row in `crates/driver/llrm-cc/targets.toml` (`llc_mcmodel` for the code
model): llrm-cc then gives it to the backend alone, and a backend that does not know it fails the build (never a silent drop). Tokens: `dos` (x86_16 and x86_32 DOS/Watcom targets), `linux` (the sysv `-linux` targets), `!TOKEN` (every target but those; alone it means all others), `m68k` (every m68k target), `lp64` (targets whose `long` is 64 bits: x86_64, arm64; for an `.out` written with a 64-bit `long`), `ptr16` (a 16-bit address space: data over 64 KiB does not fit), `int16` (a 16-bit `int`: a bit-field wider than 16 bits is an error), `freestanding` (no libc headers: `#include <stdio.h>` fails), `byte-stack` (frames keep one byte and nothing realigns SP: a local aligned past 8 is refused), a family (`x86-m16`,
`x86-m32`, `x86-m64`) or a full target name. A harness asks `applies`, and prints `NA` for a program that does not, never
FAIL: `tools/corpus_targets.py check TARGET FILE.c` exits 3 and prints "n/a, DOS-only" (or "n/a, targets: ...").
"""
import re
import sys
from pathlib import Path

HEADER_LINES = 6
DOS = re.compile(r"^x86_(16|32)-(dos|wat)")
FAMILY = re.compile(r"^x86_(16|32|64)-")
M68K = re.compile(r"^m68k-")
LP64 = re.compile(r"^(x86_64|arm64)-")
SMALL = re.compile(r"^(x86_16|z80|6502|65c02)-")  # 16-bit pointers and int
EIGHT_BIT = re.compile(r"^(z80|6502|65c02)(-|$)")  # a 16-bit int and no x86 mode to give `-m32` a meaning
FREESTANDING = re.compile(r"^(wasm32|z80|6502|65c02)(-|$)")
BYTE_STACK = re.compile(r"^z80(-|$)")  # `Machine::kept_stack_align` 1: llrm-z80


DOS_DIRECTORIES = ("tests/fixtures/callconv/", "runtime/qb/dos/", "tests/cc/models/")  # Watcom/DOS sources: far/huge, regparm, QB far heap
DOS_MARKERS = re.compile(r"\b__asm\s*\{|\bQB_FAR\b|\b__(far|huge|near|segment)\b|\bfar\s*\*|\b__emit__\b|#\s*include\s*<(dos|i86|conio|bios)\.h>")


def default_tags(source: str, path: Path | None) -> list[str] | None:
    """The tags of a program with no `// targets:` line: `dos` where it sits under a DOS-only directory or its source uses a Watcom/DOS construct; else none (every target)."""
    where = path.as_posix() if path is not None else ""
    if any(directory in where for directory in DOS_DIRECTORIES) or DOS_MARKERS.search(source):
        return ["dos"]
    return None


def tags(source: str) -> list[str] | None:
    """The tokens of the program's `targets:` line (`//`, or `#` and `'` for Nib and BASIC), or None where it has none; a `(note)` after them is not a target."""
    for line in source.splitlines()[:HEADER_LINES]:
        if found := re.match(r"(?://|#|')\s*targets:(.*)", line):
            return found.group(1).split("(")[0].split()
    return None


def flags_for(family: str, source: str) -> list[str]:
    """The extra flags of a `// flags-FAMILY:` line (first lines): flags only one target family takes. The shared `// flags:`
    line is every harness's; `-mcmodel=medium` there fails the x86 -m32 rows (clang: unsupported argument)."""
    for line in source.splitlines()[:HEADER_LINES]:
        if line.startswith(f"// flags-{family}:"):
            return line.removeprefix(f"// flags-{family}:").split()
    return []


def flag_configurations(source: str) -> list[list[str]]:
    """The `|`-separated configurations of the program's `// flags:` line (first lines), each a token list."""
    for line in source.splitlines()[:HEADER_LINES]:
        if line.startswith("// flags:"):
            return [one.split() for one in line.removeprefix("// flags:").split("|")]
    return []


MODE_FLAG = re.compile(r"-m(16|32|64)")


def configuration_for(target: str, source: str) -> list[str]:
    """The `// flags:` configuration a cell of TARGET is built with. An x86 target takes the one that names its `-m<N>`; a
    configuration that names none, beside one that does, is real mode (`dosbatch.REAL_MODE`, what the run harness reads), and
    where none names a mode every one is for every x86 target. Any other target, or none, takes the first."""
    configurations = flag_configurations(source)
    if not configurations:
        return []
    family = FAMILY.match(target)
    if family is None:
        return configurations[0]

    def mode(flags: list[str]) -> int | None:
        return next((int(found[1]) for one in flags if (found := MODE_FLAG.fullmatch(one))), None)

    named = any(mode(one) for one in configurations)
    for one in configurations:
        if (mode(one) or (16 if named else None)) in (None, int(family.group(1))):
            return one
    return configurations[0]


def x86_32_only(source: str) -> bool:
    """Every configuration of the program's flags forces a 32-bit x86 mode (`-m32`, `-mabi=sysv`): its .out was written for 32-bit int and pointers."""
    configurations = flag_configurations(source)
    return bool(configurations) and all(any(t in ("-m32", "-mabi=sysv") for t in one) for one in configurations)


def applies(target: str, source: str, path: Path | None = None) -> bool:
    if EIGHT_BIT.match(target) and x86_32_only(source):
        return False
    listed = tags(source)
    if listed is None:
        listed = default_tags(source, path)
    if listed is None:
        return True
    family = FAMILY.match(target)
    names = {target, f"x86-m{family.group(1)}" if family else target}

    def matches(token: str) -> bool:
        return token in names or (token == "dos" and bool(DOS.match(target))) or (token == "m68k" and bool(M68K.match(target))) or (token == "lp64" and bool(LP64.match(target))) or (token in ("ptr16", "int16") and bool(SMALL.match(target))) or (token == "freestanding" and bool(FREESTANDING.match(target))) or (token == "byte-stack" and bool(BYTE_STACK.match(target))) or (token == "linux" and target.endswith("-linux")) or (token == "macos" and target.endswith("-macos"))

    positive = [t for t in listed if not t.startswith("!")]
    return not any(matches(t[1:]) for t in listed if t.startswith("!")) and (not positive or any(matches(t) for t in positive))


def programs(target: str, corpus: Path, listed_only: bool = False) -> list[str]:
    """The names of the programs of CORPUS that are for TARGET: a `NAME.c` with a `NAME.out`, in name order. A harness takes its program
    set from here, never from a list kept beside it (the 6502 list stopped at 86 names while the corpus grew to 165 for it).
    LISTED_ONLY: only an explicit `// targets:` line leaves a program out, not the DOS and x86-32 defaults (the 8-bit corpora
    measure those programs on purpose)."""
    out = []
    for path in sorted(corpus.glob("*.c")):
        if not path.with_suffix(".out").exists():
            continue
        source = path.read_text()
        listed = tags(source)
        if listed_only:
            wanted = listed is None or applies(target, "// targets: " + " ".join(listed) + "\n")
        else:
            wanted = applies(target, source, path)
        if wanted:
            out.append(path.stem)
    return out


def reason(source: str, path: Path | None = None) -> str:
    listed = tags(source) or default_tags(source, path) or []
    return "n/a, DOS-only" if listed == ["dos"] else "n/a, targets: " + " ".join(listed)


def expected_output(source: Path, target: str) -> Path:
    """The file a program's output is compared with on TARGET, the first that exists of: `NAME.FAMILY.out` (FAMILY: the target's first
    dash-field, `m68k` for `m68k-68020`) where that target's ABI differs from the one `NAME.out` was written for; `NAME.lp64.out` on an LP64
    target (a 64-bit `long`; `NAME.out` is the 32-bit-long text); else `NAME.out`. Each override has a one-line `NAME.KEY.why` saying which
    ABI fact differs; a byte-order difference is fixed in the source, not here."""
    keys = [target.split("-")[0]] + (["lp64"] if LP64.match(target) else [])
    for key in keys:
        own = source.with_suffix(f".{key}.out")
        if own.exists():
            return own
    return source.with_suffix(".out")


def output_lines(text: str) -> list[str]:
    """A program's output as the comparisons read it: line ends and trailing blanks do not count (a console writes CRLF where the .out has LF)."""
    return [line.rstrip() for line in text.splitlines()]


def oracle_verdict(want: str, base: str, head: str) -> str:
    """PASS where HEAD prints WANT, FAIL where only HEAD departs from it, STALE-ORACLE where neither BASE nor HEAD prints it: two
    compilers that disagree with the file say the file, or the harness (no input fed, CRLF kept), is wrong, not either compiler.
    Line ends and trailing blanks do not count: a DOS console writes CRLF where the .out has LF."""

    if output_lines(head) == output_lines(want):
        return "PASS"
    return "FAIL" if output_lines(base) == output_lines(want) else "STALE-ORACLE"


def main(argv: list[str]) -> int:
    if len(argv) != 4 or argv[1] != "check":
        print("usage: corpus_targets.py check TARGET FILE.c", file=sys.stderr)
        return 2
    source = Path(argv[3]).read_text()
    if applies(argv[2], source, Path(argv[3])):
        return 0
    print(reason(source, Path(argv[3])))
    return 3


if __name__ == "__main__":
    sys.exit(main(sys.argv))
