#!/usr/bin/env python3
"""Random C programs whose doubles live across calls, built by llrm-cc and by the pinned clang, run and compared.

Such a value is spilled and copied in vector registers, which few written programs do: a spill store moved past a
write of its register got 58 of 240 of these runs wrong on x86-64 and no other test. Run by hand or nightly, not in a
head's gate. Usage: tools/e2e/float_calls.py [--target NAME] [--seeds N] [--first SEED] [--jobs N]. A failing
program stays in the directory it prints, to be reduced into a test.
"""
from __future__ import annotations

import argparse
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))

import clangtree  # noqa: E402
import llrmbin  # noqa: E402

LEVELS = ("-O1", "-O2", "-O3", "-Os")
# llrm-cc's target -> the pinned clang's flags for the same float unit: SSE rounds each x86-32 step the x87 keeps wide.
TARGETS = {
    "x86_64-linux": ["-m64"],
    "x86_32-linux": ["-m32", "-march=i486"],
}
SECONDS = 20
FUNCTIONS = 3
PROLOGUE = """#include <stdio.h>
#define NOINLINE __attribute__((noinline))
static double cells[4] = {1.5, 2.25, -3.0, 0.75};
NOINLINE double mix(double a, double b, double c) { return a * 2.0 - b + c * 0.5; }
NOINLINE float narrow(float a, float b) { return a - b * 0.25f; }
NOINLINE double shift(int i, double a) { return a + i; }
"""


def expression(rng: random.Random, names: list[str], depth: int = 0) -> str:
    def operand() -> str:
        return expression(rng, names, depth + 1)

    kind = rng.random()
    if depth > 2 or kind < 0.3:
        return rng.choice(names)
    if kind < 0.55:
        return f"mix({operand()}, {operand()}, {operand()})"
    if kind < 0.65:
        return f"(double)narrow((float){operand()}, (float){operand()})"
    if kind < 0.75:
        return f"shift({rng.randint(0, 9)}, {operand()})"
    return f"({operand()} {rng.choice('+-*')} {rng.choice([operand(), '0.125', 'cells[1]'])})"


def function(rng: random.Random, name: str) -> str:
    names = ["x", "y", "z"]
    lines = [f"NOINLINE double {name}(double x, double y, double z, int n) {{", "    double t = 0, u = 1;"]
    for at in range(rng.randint(3, 7)):
        lines.append(f"    double v{at} = {expression(rng, names)};")
        names.append(f"v{at}")
        if rng.random() < 0.4:
            lines.append(f"    cells[{rng.randint(0, 3)}] = {expression(rng, names)} * 0.01;")
    lines += [
        "    for (int i = 0; i < n; i++) {",
        "        u = t;",
        f"        t = {expression(rng, names + ['t', 'u'])} * 0.01 + u * 0.001;",
        "        if (t > 1e6 || t < -1e6) t = x;",
        "    }",
        f"    return {' + '.join(names)} + t + u;",
        "}",
    ]
    return "\n".join(lines)


def program(seed: int) -> str:
    """The program of `seed`: the same text at every run."""
    rng = random.Random(seed)
    functions = [function(rng, f"f{at}") for at in range(FUNCTIONS)]
    calls = [f'    printf("%.6e\\n", f{at}(1.25, {at}.5, -0.75, 5) * 1e-3);' for at in range(FUNCTIONS)]
    cells = '    for (int i = 0; i < 4; i++) printf("%.6e\\n", cells[i]);'
    return "\n".join([PROLOGUE, *functions, "int main(void) {", *calls, cells, "    return 0;", "}", ""])


def run(command: list[str | Path]) -> tuple[int | None, str]:
    """The exit code (None past the time limit) and the output."""
    try:
        done = subprocess.run([str(one) for one in command], capture_output=True, text=True, timeout=SECONDS)
    except subprocess.TimeoutExpired:
        return None, ""
    return done.returncode, done.stdout


def failures(seed: int, target: str, ours: Path, clang: Path, work: Path, run=run) -> list[str]:
    """What went wrong with the program of `seed` at each level; a program whose reference does not run is an error."""
    flags = TARGETS[target]
    source = work / f"{seed}.c"
    source.write_text(program(seed))
    reference = work / f"{seed}.ref"
    built, _ = run([clang, *flags, "-O2", "-ffp-contract=off", "-w", source, "-o", reference])
    code, expected = run([reference]) if built == 0 else (built, "")
    if code != 0 or not expected:
        raise RuntimeError(f"seed {seed}: the reference did not build and run ({source})")
    found = []
    for level in LEVELS:
        obj, image = work / f"{seed}{level}.o", work / f"{seed}{level}"
        if run([ours, "-target", target, level, "-c", source, "-o", obj])[0] != 0:
            found.append(f"seed {seed} {level}: not compiled")
        elif run([clang, *flags, "-no-pie", obj, "-o", image])[0] != 0:
            found.append(f"seed {seed} {level}: not linked")
        elif run([image]) != (0, expected):
            found.append(f"seed {seed} {level}: wrong output")
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--target", choices=TARGETS, action="append", help="default: every target")
    parser.add_argument("--first", type=int, default=1)
    parser.add_argument("--seeds", type=int, default=160)
    parser.add_argument("--jobs", type=int, default=1)
    args = parser.parse_args()
    ours = llrmbin.compiler(llrmbin.bin_dir())
    clang = Path(os.environ.get("LLRM_PIN_CLANG") or clangtree.clang("pin", REPO))
    seeds, wrong = range(args.first, args.first + args.seeds), 0
    for target in args.target or TARGETS:
        work = Path(tempfile.mkdtemp(prefix=f"float-calls-{target}-"))
        with ThreadPoolExecutor(args.jobs) as pool:
            found = [line for lines in pool.map(lambda seed: failures(seed, target, ours, clang, work), seeds) for line in lines]
        print("\n".join([*found, f"{target}: {len(found)} of {len(seeds) * len(LEVELS)} runs failed ({work})"]))
        wrong += len(found)
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
