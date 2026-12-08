#!/usr/bin/env python3
"""run_sweep.py [--target T] [--levels O2,O3,Os] [--bin DIR] [NAME...]: do the tests/run/c programs print what clang's build prints?

x86-64 -O3 printed garbage for three programs and every gate passed: the run tests build each program as its own `// flags:` line
says, which is the 16- and 32-bit rows. Here every program `corpus_targets.applies` to TARGET is built at each level by llrm-cc and
by the pin's clang, linked with report(), run in an empty directory, and compared by exit status and stdout. Clang is the oracle, not
the `.out` files: some are for another `int` width.

Red: another answer; a program clang builds that ours refuses or cannot link; a level that compared nothing. A new target is a row
of ROWS. JOBS sets the parallelism (default 6).
"""
import argparse
import os
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path[:0] = [str(HERE), str(HERE / "ab")]
import cell_flags  # noqa: E402
import corpus_targets  # noqa: E402

# What ours and clang are told, how their objects link, and what runs the executable (an emulator for a cross target).
ROWS = {
    "x86_64-linux": {"ours": ["-m64"], "clang": ["--target=x86_64-linux-gnu"], "link": ["gcc", "-static", "-no-pie"], "run": []},
}
LEVELS = "O2,O3,Os"
# A program's own flags that only shape its code for the rows it was written for: with them, `frameless` and `call_keeps` kept the
# calls the miscompile needed gone, and passed.
SHAPING = ("-fno-inline", "-fno-unroll", "-fno-peel")
REPORT = HERE / "ab" / "clocks_report.c"
BUILD_SECONDS = 180
RUN_SECONDS = 30


def units(source: Path) -> list[Path]:
    """The program and the files its `// link:` line names."""
    for line in source.read_text().splitlines()[: corpus_targets.HEADER_LINES]:
        if line.startswith("// link:"):
            return [source, *(source.parent / name for name in line.removeprefix("// link:").split())]
    return [source]


def build(compile_line: list[str], env: dict | None, link: list[str], source: Path, exe: Path) -> str | None:
    """None when `exe` was built, else why not."""
    objects = []
    for unit in units(source):
        obj = exe.with_name(f"{exe.name}.{unit.stem}.o")
        done = subprocess.run([*compile_line, "-c", str(unit), "-o", str(obj)], capture_output=True, text=True, env=env, timeout=BUILD_SECONDS)
        if done.returncode:
            return "refused: " + next(iter(done.stderr.splitlines()), "")
        objects.append(str(obj))
    done = subprocess.run([*link, "-o", str(exe), *objects, str(REPORT), "-lm"], capture_output=True, text=True, timeout=BUILD_SECONDS)
    return "no link: " + next(iter(done.stderr.splitlines()), "") if done.returncode else None


def answer(run: list[str], exe: Path) -> tuple[int, bytes]:
    done = subprocess.run([*run, str(exe)], cwd=exe.parent, stdin=subprocess.DEVNULL, capture_output=True, timeout=RUN_SECONDS)
    return done.returncode, done.stdout


def verdict(source: Path, target: str, level: str, ours: str, clang: str, env: dict) -> tuple[str, str]:
    """("same", ""), ("red", why) or ("no-oracle", why) where clang's own build cannot judge ours."""
    row = ROWS[target]
    own = [flag for flag in cell_flags.cell_flags(source.read_text(), target) if not flag.startswith(SHAPING)]
    flags = [f"-{level}", "-w", *own, "-I", str(ROOT / "runtime/shared/posix")]
    with tempfile.TemporaryDirectory(prefix="run-sweep-") as work:
        theirs, mine = Path(work) / "clang", Path(work) / "ours"
        try:
            if why := build([clang, *row["clang"], *flags], None, row["link"], source, theirs):
                return "no-oracle", why
            want = answer(row["run"], theirs)
        except subprocess.TimeoutExpired:
            return "no-oracle", "clang's build did not end"
        try:
            if why := build([ours, *row["ours"], *flags], env, row["link"], source, mine):
                return "red", why
            got = answer(row["run"], mine)
        except subprocess.TimeoutExpired:
            return "red", "did not end"
    if got != want:
        return "red", f"exit {got[0]} {got[1][:60]!r}, clang exit {want[0]} {want[1][:60]!r}"
    return "same", ""


def environment(target: str, ours: Path) -> dict:
    import llrmbin

    env = {**os.environ, **llrmbin.cc_environment(), "LLRM_CC_TARGET": target}
    llc = ours.with_name("llrm-llc")
    return {**env, "LLRM_LLC": str(llc)} if llc.exists() else env


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="programs (default: all)")
    parser.add_argument("--target", default="x86_64-linux", choices=sorted(ROWS))
    parser.add_argument("--levels", default=LEVELS)
    parser.add_argument("--bin", type=Path, help="the directory of llrm-cc (default: this tree's release build)")
    parser.add_argument("--oracle", help="clang (default: the pin's)")
    parser.add_argument("--corpus", type=Path, default=ROOT / "tests/run/c")
    args = parser.parse_args(argv)
    if args.bin is None:
        import llrmbin

        args.bin = llrmbin.bin_dir()
    ours = args.bin.resolve() / "llrm-cc"
    if args.oracle is None:
        import pin_clang

        args.oracle = pin_clang.path()
    sources = [path for path in sorted(args.corpus.glob("*.c")) if corpus_targets.applies(args.target, path.read_text(), path)]
    # A file another program links is no program of its own.
    linked = {unit for source in sources for unit in units(source)[1:]}
    sources = [path for path in sources if path not in linked and (not args.names or path.stem in args.names)]
    env = environment(args.target, ours)
    red = 0
    for level in args.levels.split(","):
        began = time.monotonic()
        with ThreadPoolExecutor(int(os.environ.get("JOBS", "6"))) as pool:
            found = list(pool.map(lambda source: verdict(source, args.target, level, str(ours), args.oracle, env), sources))
        counts = {kind: sum(one == kind for one, _ in found) for kind in ("same", "red", "no-oracle")}
        for source, (kind, why) in zip(sources, found):
            if kind == "red":
                print(f"RED {args.target} -{level} {source.stem}: {why}")
        compared = counts["same"] + counts["red"]
        print(f"run_sweep {args.target} -{level}: {compared} compared, {counts['red']} red, {counts['no-oracle']} without an oracle, {time.monotonic() - began:.0f} s")
        red += counts["red"] + (compared == 0)
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
