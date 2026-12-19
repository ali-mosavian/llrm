"""GCC's gcc.c-torture/execute through llrm-cc: each self-checking program built at -O0, -O2 and -Os, run on the emulator,
and passed if it exits 0.

    uv run --project tools python tools/torture/torture.py [--bits 16|32] [--levels O0,O2,Os] [--stage compile] [--sample N] [names...]

Every program ends in exactly one class: passed; refused by design (`expected.toml` names the refusal and why); a compile
failure; a link failure; a wrong result (it exited non-zero, aborted, or did not finish). The last three are the findings:
none is ever skipped quietly. The corpus is `TORTURE_CORPUS` or ~/work/personal/gcc/gcc/testsuite/gcc.c-torture/execute.
"""

from __future__ import annotations

import argparse
import ast
import json
import os
import re
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[0] / "dosbatch"))
import cpulimit  # noqa: E402
import dosbatch  # noqa: E402
os.environ.setdefault("LLRM_VERIFY", "1")  # the gate checks each pass and phase (llrm_support::debug::verifying)

BIN = dosbatch.BIN
CORPUS = Path(os.environ.get("TORTURE_CORPUS", Path.home() / "work/personal/gcc/gcc/testsuite/gcc.c-torture/execute"))
LEVELS = {"O0": "-O0", "O2": "-O2", "Os": "-Os"}
BATCH = 150  # the most programs in one DOSBox launch
LAUNCHES = 12  # launches at once: each has its own work directory and emulator
BUDGET_MS = 15_000
COMPILE_SECONDS = 60  # of CPU time, not wall clock: a loaded host runs the same compile slower, not longer


def run_within_cpu(command: list[str], seconds: int, env: dict[str, str] | None = None) -> subprocess.CompletedProcess | None:
    """`command`'s result, or None where it used more than `seconds` of CPU time (the shell's `ulimit -t`, which stops it).
    A wall-clock limit stopped programs that compile in a few seconds whenever the host was busy."""
    try:
        return cpulimit.run(command, seconds, capture_output=True, text=True, **({"env": {**os.environ, **env}} if env else {}))
    except subprocess.TimeoutExpired:
        return None


def programs(names: list[str]) -> list[Path]:
    found = sorted(CORPUS.glob("*.c"))
    if names:
        found = [one for one in found if one.stem in names or one.name in names]
    return found


def cause(text: str) -> str:
    """What a compiler's complaint says with its place and its names taken out: the key failures are counted by."""
    lines = [one.strip() for one in text.strip().splitlines() if one.strip()]
    # The first of its errors says it (clang prints warnings before the error that stops it)
    line = next((one for one in lines if "Error!" in one or " error: " in one or one.startswith("llrm-llc:")), lines[0] if lines else "")
    line = re.sub(r"^.*Error!\s*E\d+:\s*", "wccq: ", line)
    line = re.sub(r"^llrm-cc?:\s*", "", line)
    line = re.sub(r"^\S+\.c:\d+(:\d+)?:\s*", "", line)
    line = re.sub(r"'[^']*'", "'_'", line)
    line = re.sub(r"\b(n)?\d+\b", lambda found: "nN" if found.group(1) else "N", line)
    return line[:160]


def expected() -> list[dict]:
    with open(HERE / "expected.toml", "rb") as handle:
        return tomllib.load(handle).get("refused", [])


def open_findings() -> list[dict]:
    """The compiler faults already found, `[[open]]` in expected.toml: each names its cause (`match`, on the text of a compile or link failure) or its
    `program` (a wrong result), and says what is wrong. They are reported as `open`, never counted as passed, and do not fail the gate."""
    with open(HERE / "expected.toml", "rb") as handle:
        return tomllib.load(handle).get("open", [])


def known(text: str, rules: list[dict]) -> str | None:
    """The reason of the open finding whose `match` the failure text `text` matches."""
    return next((one["reason"] for one in rules if "match" in one and re.search(one["match"], text)), None)


def differences() -> dict[str, str]:
    """The programs that run and exit non-zero by design, each with its reason: `[[differs]]` in expected.toml."""
    with open(HERE / "expected.toml", "rb") as handle:
        return {one["program"]: one["reason"] for one in tomllib.load(handle).get("differs", [])}


def refusal(text: str, rules: list[dict]) -> str | None:
    for rule in rules:
        if re.search(rule["match"], text):
            return rule["reason"]
    return None


# The options a program asks for (dg-options, dg-additional-options) that llrm-cc has: the rest tune GCC's passes.
PROGRAM_OPTIONS = ("-fwrapv", "-std=gnu89")

# GCC's torture suite is gnu89: implicit int, K&R definitions and undeclared functions, which clang 24 refuses by default.
DIALECT = ("-std=gnu89", "-Wno-implicit-int", "-Wno-implicit-function-declaration")


def runtime_defines(target: str) -> list[str]:
    """`-DRUNTIME_HAS_NAME` for each library routine the target's runtime defines (its `libcalls`): libc.c defines the others."""
    table = tomllib.loads((dosbatch.ROOT / "runtime/c" / target / "c.toml").read_text())
    return [f"-DRUNTIME_HAS_{name.upper()}" for name in table.get("libcalls", [])]


def program_options(text: str) -> list[str]:
    """The options of `{ dg-options "..." }` and `{ dg-additional-options "..." }` lines that llrm-cc takes."""
    asked = [word for line in re.findall(r'dg-(?:additional-)?options\s+\{?\s*"([^"]*)"', text) for word in line.split()]
    return [word for word in dict.fromkeys(asked) if word in PROGRAM_OPTIONS]

# What a test is promised below what the start-up, `report` and the libc take of the stack.
STACK_SLACK = 4096


def stack_needed(text: str) -> int | None:
    """The bytes of `{ dg-require-stack-size "EXPR" }` (a hex size, or `128 * 128 * 4 + 1024`), none if the test does not say."""
    found = re.search(r'dg-require-stack-size\s+"([^"]*)"', text)
    if not found:
        return None

    def value(node: ast.AST) -> int:
        match node:
            case ast.Constant(value=int() as number):
                return number
            case ast.BinOp(left=left, op=ast.Add(), right=right):
                return value(left) + value(right)
            case ast.BinOp(left=left, op=ast.Sub(), right=right):
                return value(left) - value(right)
            case ast.BinOp(left=left, op=ast.Mult(), right=right):
                return value(left) * value(right)
            case ast.BinOp(left=left, op=ast.Div() | ast.FloorDiv(), right=right):
                return value(left) // value(right)
        raise ValueError(found.group(1))

    return value(ast.parse(found.group(1).strip(), mode="eval").body)


def stack_plan(text: str, default: int, bits: int) -> tuple[int, int | None]:
    """(stack bytes to link with, STACK_SIZE to define or none) for a program. GCC's testsuite asks twice: `dg-require-stack-size`
    says the least the test needs (in bytes of a 32-bit int target: a 16-bit one needs less, so the stack is asked for as far as its
    segment gives it and the test fails if it was not enough), `dg-add-options stack_size` defines STACK_SIZE as the stack the test
    may use, for a test that sizes itself to it."""
    needed = stack_needed(text)
    ceiling = (1 << bits) - 2 * STACK_SLACK
    stack = default if needed is None else max(default, min(needed + STACK_SLACK, ceiling))
    return stack, (stack - STACK_SLACK if "dg-add-options stack_size" in text else None)


def spellings(symbol: str) -> list[str]:
    """What a linker's undefined symbol is called in C: the Watcom convention adds a trailing underscore (`sprintf_`), cdecl a leading
    one (`_sprintf`, `___builtin_ffs`), regparm3 a `@3` (`___builtin_ffs@3`), and the target decides which."""
    plain = re.sub(r"@\d+$", "", symbol)
    return list(dict.fromkeys([plain.rstrip("_"), plain[1:] if plain.startswith("_") else plain, plain, symbol]))


def build(source: Path, level: str, target: str, work: Path, support: Path, stem: str, rules: list[dict]) -> tuple[str, str, Path | None]:
    """(class, why, exe): class is built, refused, compile or link."""
    obj = work / f"{stem}.obj"
    # A program that says (dg-require-effective-target) it needs a 32-bit int or pointer is not run where they are 16 bits.
    if dosbatch.target_bits(target) == 16:
        needs = re.search(r"dg-require-effective-target\s+(int32plus|size32plus|ptr32plus)", source.read_text(errors="replace"))
        if needs:
            return "refused", f"the program requires {needs.group(1)} (dg-require-effective-target): the real-mode target's int is 16 bits", None
    text = source.read_text(errors="replace")
    defines = dosbatch.os_defines(target, "c")
    default = next(int(one.partition("=")[2]) for one in defines if one.startswith("STACK_BYTES="))
    stack, sized = stack_plan(text, default, dosbatch.target_bits(target))
    compiled = source
    if sized is not None:
        compiled = work / f"{stem}.c"
        compiled.write_text(f"#define STACK_SIZE {sized}\n{text}")
    command, env = dosbatch.c_compile(compiled, obj, target, LEVELS[level], work, [], ["-I", str(source.parent), "-I", str(HERE / "include"), *DIALECT, *program_options(text), *dosbatch.startup_flags(target)])
    done = run_within_cpu(command, COMPILE_SECONDS, env)
    if done is None:
        return "compile", f"did not finish in {COMPILE_SECONDS} s of CPU", None
    if done.returncode != 0 or not obj.exists():
        found = cause(done.stderr or done.stdout) or f"exit {done.returncode}"
        why = refusal(found, rules)
        if why:
            return "refused", why, None
        return ("open", opened, None) if (opened := known(found, open_findings())) else ("compile", found, None)
    exe = work / f"{stem}.exe"
    try:
        linked = tuple(f"STACK_BYTES={stack}" if one.startswith("STACK_BYTES=") else one for one in defines)
        # The start-up object depends on the stack asked for, and is made once per directory under one name: a stack of its own
        # has a directory of its own, or a link in another thread reads the object of the stack that came after it.
        beside = work if stack == default else work / f"stack-{stack}"
        beside.mkdir(exist_ok=True)
        loaders = dosbatch.link_target(target, obj, exe, beside, objects_after=(support,), defines=None if stack == default else linked)
        dosbatch.check_loads(exe)
    except (dosbatch.BuildError, dosbatch.TooBig) as error:
        text = str(error)
        missing = re.search(r"undefined symbol (\S+)", text)
        named = [f"undefined symbol {one}" for one in spellings(missing.group(1))] if missing else [text]
        why = next(filter(None, (refusal(one, rules) for one in named)), None)
        if why:
            return "refused", why, None
        found = named[0] if missing else cause(text)
        return ("open", opened, None) if (opened := known(found, open_findings())) else ("link", found, None)
    return "built", "", exe


def launched(jobs: list, work: Path) -> dict:
    """Every job's result. A launch that lost a job (a program that took the emulator with it) is run again in halves until the
    one is alone, and that one is a wrong result of its own kind: the emulator did not come back."""
    try:
        return dosbatch.run(jobs, work, budget_ms=BUDGET_MS)
    except RuntimeError as error:
        if len(jobs) == 1:
            return {jobs[0].stem: dosbatch.Result("lost", detail="the emulator did not report the program's end")}
        middle = len(jobs) // 2
        return {**launched(jobs[:middle], work), **launched(jobs[middle:], work)}


def batches(order: list, launches: int = LAUNCHES, most: int = BATCH) -> list[list]:
    """`order` in as few groups as keep every launch busy and none over `most`."""
    size = min(most, max(1, -(-len(order) // launches)))
    return [order[start : start + size] for start in range(0, len(order), size)]


def run_batches(groups: list[list], launch, work: Path) -> list[dict]:
    """The result of each group, run at once, each in a work directory of its own (a launch clears the one it is given)."""
    with ThreadPoolExecutor(max_workers=max(1, len(groups))) as pool:
        return list(pool.map(lambda at_group: launch(at_group[1], work / f"run{at_group[0]}"), enumerate(groups)))


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("names", nargs="*")
    parser.add_argument("--bits", type=int, choices=[16, 32, 64], default=32, help="the target's int width (64: x86_64-linux objects, linked and run natively)")
    parser.add_argument("--levels", default="O0,O2,Os")
    parser.add_argument("--isel", choices=["old", "dag", "shadow"], help="the instruction selector llrm-cc is asked for (64 bits: its default is not the DAG)")
    parser.add_argument("--stage", choices=["compile", "run"], default="run")
    parser.add_argument("--sample", type=int, default=0, help="the first N programs only")
    parser.add_argument("--gate", action="store_true", help="the fixed sample of sample.txt, all levels; exits 1 on any build, link or wrong result that is not named")
    parser.add_argument("--work", type=Path, help="keep the work here (default: a private directory under target/, removed at the end)")
    parser.add_argument("--out", type=Path, help="write each program's result here as JSON")
    args = parser.parse_args()
    # One shared default directory made two runs (a gate beside a full run) delete each other's files: crashes and
    # every program "wrong". `dosbatch.run` clears its work directory.
    work = args.work or dosbatch.private_work("torture")
    work.mkdir(parents=True, exist_ok=True)
    code = run(args, work)
    if code == 0 and args.work is None:
        dosbatch.discard(work)  # a run with findings keeps its work to look at
    return code


NATIVE_SECONDS = 15


def build_native(source: Path, level: str, work: Path, stem: str, rules: list[dict], isel: str | None = None) -> tuple[str, str, Path | None]:
    """(class, why, exe) of `source` as an x86_64-linux object linked by the host's cc: the m64 row has no DOS to run in."""
    text = source.read_text(errors="replace")
    obj, exe = work / f"{stem}.o", work / stem
    command = [str(BIN / "llrm-cc"), LEVELS[level], "-c", "-I", str(source.parent), *DIALECT, *program_options(text), *([f"--isel={isel}"] if isel else []), str(source), "-o", str(obj)]
    done = run_within_cpu(command, COMPILE_SECONDS, {"LLRM_CC_TARGET": "x86_64-linux"})
    if done is None:
        return "compile", f"did not finish in {COMPILE_SECONDS} s of CPU", None
    if done.returncode != 0 or not obj.exists():
        found = cause(done.stderr or done.stdout) or f"exit {done.returncode}"
        why = refusal(found, rules)
        return ("refused", why, None) if why else ("compile", found, None)
    linked = subprocess.run(["cc", str(obj), "-o", str(exe), "-lm"], capture_output=True, text=True)
    if linked.returncode != 0:
        missing = re.search(r"undefined reference to `(\w+)'", linked.stderr)
        return "link", f"undefined symbol {missing.group(1)}" if missing else cause(linked.stderr), None
    return "built", "", exe


def run_native(exe: Path) -> tuple[str, str]:
    try:
        done = subprocess.run([str(exe)], capture_output=True, timeout=NATIVE_SECONDS, cwd=exe.parent)
    except subprocess.TimeoutExpired:
        return "wrong", f"stopped: limit after {NATIVE_SECONDS} s"
    if done.returncode == 0:
        return "pass", ""
    return "wrong", "aborted" if done.returncode in (134, -6) else f"exit code {done.returncode}"


def run(args, work: Path) -> int:
    # A target whose objects are ELF (not OMF) has no DOS to run in: its programs run on the host.
    if dosbatch.linkrecipe.recipe(dosbatch.linkrecipe.named(args.bits))["default"] != "omf":
        return run_64(args, work)
    target = dosbatch.linkrecipe.named(args.bits)
    rules = expected()
    names_wanted = args.names
    if args.gate:
        names_wanted = [line.strip() for line in (HERE / "sample.txt").read_text().splitlines() if line.strip() and not line.startswith("#")]
    chosen = programs(names_wanted)[: args.sample or None]
    if not chosen:
        print(f"no programs in {CORPUS} (TORTURE_CORPUS names the gcc.c-torture/execute directory)")
        return 2
    support_obj = work / "libc.obj"
    command, env = dosbatch.c_compile(HERE / "libc.c", support_obj, target, "-O2", work, [], ["-std=gnu89", "-I", str(HERE / "include"), *runtime_defines(target), *dosbatch.startup_flags(target)])
    done = subprocess.run(command, capture_output=True, text=True, env={**os.environ, **env})
    if done.returncode != 0:
        print("libc.c: " + done.stderr)
        return 2
    cases = [(source, level) for source in chosen for level in args.levels.split(",")]
    names = {case: f"T{at:04d}" for at, case in enumerate(cases)}
    result: dict[tuple[Path, str], tuple[str, str]] = {}
    exes: dict[tuple[Path, str], Path] = {}

    def one(case):
        source, level = case
        return case, build(source, level, target, work, support_obj, names[case], rules)

    with ThreadPoolExecutor(max_workers=cpulimit.pool_workers()) as pool:
        for case, (kind, why, exe) in pool.map(one, cases):
            if kind == "built":
                exes[case] = exe
                result[case] = ("built", "")
            else:
                result[case] = (kind, why)
    if args.stage == "run":
        loader = dosbatch.target_link(target).get("loader")
        files = (Path(loader.replace("{ow}", str(dosbatch.ow_root()))),) if loader else ()
        groups = batches(list(exes))
        jobs = [[dosbatch.Job(names[case], "exe", exes[case], files=files) for case in group] for group in groups]
        for group, ran in zip(groups, run_batches(jobs, launched, work)):
            for case in group:
                outcome = ran[names[case]]
                if outcome.status != "ok":
                    result[case] = ("wrong", f"{outcome.status}: {outcome.detail[:80]}")
                elif outcome.exit_code:
                    result[case] = ("wrong", "aborted" if outcome.exit_code == 134 else f"exit code {outcome.exit_code}")
                else:
                    result[case] = ("pass", "")
        print(f"ran {len(exes)}/{len(exes)}", file=sys.stderr)
    by_design = differences()
    open_programs = {one["program"]: one["reason"] for one in open_findings() if "program" in one}
    for case, (kind, why) in list(result.items()):
        if kind == "wrong" and case[0].stem in by_design:
            result[case] = ("differs", f"{why}: {by_design[case[0].stem]}")
        elif kind == "wrong" and case[0].stem in open_programs:
            result[case] = ("open", f"{why}: {open_programs[case[0].stem]}")
    summary(result, args)
    write_out(args, result)
    if args.gate:
        failed = sorted(f"{case[0].stem}@{case[1]}" for case, (kind, _) in result.items() if kind in ("compile", "link", "wrong"))
        print("GATE: " + ("ok" if not failed else "FAILED: " + ", ".join(failed)))
        if failed:
            return 1
    return 0


def write_out(args, result) -> None:
    """`--out`: every program's class and cause. A failing gate used to return before it was written."""
    if args.out:
        args.out.write_text(json.dumps({f"{case[0].stem}@{case[1]}": list(value) for case, value in result.items()}, indent=1))


def run_64(args, work: Path) -> int:
    rules = expected()
    names_wanted = args.names
    if args.gate:
        names_wanted = [line.strip() for line in (HERE / "sample.txt").read_text().splitlines() if line.strip() and not line.startswith("#")]
    chosen = programs(names_wanted)[: args.sample or None]
    if not chosen:
        print(f"no programs in {CORPUS} (TORTURE_CORPUS names the gcc.c-torture/execute directory)")
        return 2
    cases = [(source, level) for source in chosen for level in args.levels.split(",")]
    names = {case: f"T{at:04d}" for at, case in enumerate(cases)}

    def one(case):
        source, level = case
        kind, why, exe = build_native(source, level, work, names[case], rules, args.isel)
        if kind == "built" and args.stage == "run":
            kind, why = run_native(exe)
        return case, (kind, why)

    with ThreadPoolExecutor(max_workers=cpulimit.pool_workers()) as pool:
        result = dict(pool.map(one, cases))
    by_design = differences()
    for case, (kind, why) in list(result.items()):
        if kind == "wrong" and case[0].stem in by_design:
            result[case] = ("differs", f"{why}: {by_design[case[0].stem]}")
    summary(result, args)
    write_out(args, result)
    if args.gate:
        failed = sorted(f"{case[0].stem}@{case[1]}" for case, (kind, _) in result.items() if kind in ("compile", "link", "wrong"))
        print("GATE: " + ("ok" if not failed else "FAILED: " + ", ".join(failed)))
        if failed:
            return 1
    return 0


def summary(result, args) -> None:
    total = Counter(kind for kind, _ in result.values())
    print(f"{len(result)} builds: " + ", ".join(f"{count} {kind}" for kind, count in sorted(total.items())))
    for kind in ("refused", "differs", "open", "compile", "link", "wrong"):
        causes: dict[str, list[str]] = defaultdict(list)
        for (source, level), (found, why) in result.items():
            if found == kind:
                causes[why].append(f"{source.stem}@{level}")
        if not causes:
            continue
        print(f"\n== {kind}: {sum(len(v) for v in causes.values())}")
        for why, cases in sorted(causes.items(), key=lambda item: -len(item[1]))[:40]:
            print(f"{len(cases):5d}  {why}  [{', '.join(cases[:3])}]")


if __name__ == "__main__":
    sys.exit(main())
