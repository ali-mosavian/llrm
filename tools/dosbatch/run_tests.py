r"""
tests/run: compile each program with llrm, run them all in one DOSBox launch,
diff stdout with NAME.out.

    python3 tools/dosbatch/run_tests.py [LANG|NAME]... [--work DIR]

A header comment holds a program's settings:

    ' flags: -Os -march=pentium      extra compiler flags (default: -O2); `a | b` builds and runs the program once for each
    ' dialect: pds71           qb45 (default), pds71 or vbdos: its compiler dialect and runtime; several, blank apart, run once each
    ' link: sortlib.nib        more sources built with it, beside the program (a .nib for BASIC; a .c or .asm for Nib); `@c-runtime` is the target's own file of the routines a program calls and does not define
    ' stdin: input.dat        a file the program reads as standard input (`< INPUT.DAT`), its output redirected too, copied beside it
    ' data: values.dat         a file the program reads, copied beside it; @dickens: a cached corpus, verified (skipped if unavailable)
    ' mask: \d+(?= spins)       text of the output that varies: each match reads as N
    ' known: #123              fails today, tracked by issue 123
    # targets: x86-m16     a Nib or C program runs on m16 and, unless it says so, on x86-m32 too (same .out, a -m32 configuration)

A known program that passes fails the run: remove its mark.
"""

from __future__ import annotations

import dataclasses
import os
import re
import sys
import argparse
import subprocess
from pathlib import Path
from dataclasses import dataclass
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, str(Path(__file__).parent))

import corpus  # noqa: E402
import cpulimit  # noqa: E402
import dosbatch  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import corpus_targets  # noqa: E402
import xfail  # noqa: E402
llrmbin = dosbatch.llrmbin
from dosbatch import BIN, ROOT, Job  # noqa: E402
os.environ.setdefault("LLRM_VERIFY", "1")  # the gate checks each pass and phase (llrm_support::debug::verifying)

RUN = ROOT / "tests" / "run"
EXAMPLES = ROOT / "examples"
BENCH = ROOT / "bench"
DEFAULT_FLAGS = ["-O2"]
KEYS = ("flags", "known", "bc", "diverges", "dialect", "link", "data", "stdin", "mask", "targets")
FLAT = dosbatch.linkrecipe.named(32)
HEADER = re.compile(rf"^\s*(?:'|//|#)\s*({'|'.join(KEYS)}):\s*(.*?)\s*$")
COMPILERS = {".bas": ["llrm-qb"], ".nib": [], ".c": ["llrm-cc"]}
TOOLS = {"qb45": dosbatch.QB45_TOOLS, "pds71": dosbatch.PDS71_TOOLS, "vbdos": dosbatch.VBDOS_TOOLS}


@dataclass
class Program:
    source: Path
    flags: list[str]
    known: str | None
    dialect: str = "qb45"
    link: tuple[str, ...] = ()
    data: tuple[str, ...] = ()
    mask: str = ""
    label: str = ""
    stdin: str = ""

    @property
    def name(self) -> str:
        return f"{self.source.parent.name}/{self.source.name}{self.label}"

    @property
    def stem(self) -> str:
        return self.source.stem

    @property
    def out(self) -> Path:
        """NAME.out beside the source, or for bench/NAME/ and a directory of variants, the one NAME.out they all print."""
        own = self.source.with_suffix(".out")
        return own if own.exists() else self.source.parent / f"{self.source.parent.name}.out"


def header(source: Path) -> dict[str, str]:
    """The settings in the comment lines leading a source."""
    found: dict[str, str] = {}
    for line in source.read_text(encoding="latin1").splitlines():
        match = HEADER.match(line)
        if match:
            found[match[1]] = match[2]
        elif line.strip() and not re.match(r"^\s*(?:'|//|#)", line):
            break
    return found


def configurations(settings: dict[str, str]) -> list[tuple[str, list[str], str]]:
    """Each way a header asks for a program to be built: its label, its `flags:` and its `dialect:`.

    `flags: -O2 | -Os -march=pentium` is two, `dialect: qb45 pds71 vbdos` three, and both make their product; the
    label names what differs. One of each is one configuration with no label."""
    alternatives = [one.split() for one in settings["flags"].split("|")] if "flags" in settings else [DEFAULT_FLAGS]
    dialects = settings.get("dialect", "qb45").split()
    out = []
    for flags in alternatives:
        for dialect in dialects:
            shown = [" ".join(flags)] * (len(alternatives) > 1) + [dialect] * (len(dialects) > 1)
            out.append((f" [{', '.join(shown)}]" if shown else "", flags, dialect))
    return out


def kept_flags(flags: list[str]) -> list[str]:
    """`flags` less the optimization level and cpu, which the caller sets."""
    return [one for one in flags if not one.startswith("-O") and not one.startswith(("-march=", "-mtune="))]


def compiler_arguments(source: Path, flags: list[str] | None = None, dialect: str | None = None) -> list[str]:
    """What a program's header asks of its compiler apart from the optimization level and cpu, which the caller sets:
    `dialect:` and the rest of `flags:`; for the configuration given, else the first."""
    settings = header(Path(source))
    _, first, named = configurations(settings)[0]
    chosen = dialect or named
    return [*(["--dialect", chosen, "--runtime", chosen] if "dialect" in settings else []), *kept_flags(flags or first)]


def discover(selected: list[str]) -> list[Program]:
    programs = []
    for source in [*sorted(RUN.glob("*/*")), *sorted(EXAMPLES.glob("*.nib")), *sorted(EXAMPLES.glob("*/*")), *sorted(BENCH.glob("*/*")), *sorted(BENCH.glob("parity/*/*"))]:
        if source.suffix in COMPILERS:
            settings = header(source)
            configured = configurations(settings)
            # every C and Nib program is offered m32 as well; its `targets:` line (corpus_targets) then keeps the rows it is for
            if source.suffix in (".nib", ".c") and set(settings.get("link", "").split()) <= {dosbatch.C_RUNTIME} and not any(dosbatch.target_of(flags, "") for _, flags, _ in configured):
                configured += [(f"{label}{' ' if label else ''}[{FLAT}]", [*flags, dosbatch.m_flag(FLAT)], dialect) for label, flags, dialect in configured]
            text = source.read_text(encoding="latin1")
            for label, flags, dialect in configured:
                if source.suffix in (".nib", ".c") and not corpus_targets.applies(dosbatch.WATCOM_ROWS[dosbatch.target_bits(dosbatch.target_of(flags, dosbatch.REAL_MODE))], text, source):
                    continue  # the program's `targets:` leaves this row out: bitcount_idioms (`!int16`) ran on m16
                program = Program(source, flags, settings.get("known"), dialect, tuple(settings.get("link", "").split()), tuple(settings.get("data", "").split()) + tuple(settings.get("stdin", "").split()), settings.get("mask", ""), label, settings.get("stdin", ""))
                if program.out.exists():
                    programs.append(program)
    if selected:
        programs = [p for p in programs if p.source.parent.name in selected or p.source.stem in selected or p.name in selected]
    return programs


def lines(text: str) -> list[str]:
    return [one.rstrip() for one in text.replace("\r\n", "\n").split("\n") if one.strip()]


def masked(output: list[str], mask: str) -> list[str]:
    """`output` with each match of `mask` (the text that varies run to run) read as N."""
    return [re.sub(mask, "N", one) for one in output] if mask else output


def first_difference(want: list[str], got: list[str]) -> str:
    for at in range(max(len(want), len(got))):
        w = want[at] if at < len(want) else "<end>"
        g = got[at] if at < len(got) else "<end>"
        if w != g:
            return f"line {at + 1}: want {w!r}, got {g!r}"
    return ""


def compile_command(program: Program, obj: Path) -> list[str]:
    """The compiler's command for `program`; a C program goes through $LLRM_ISEL (see dosbatch.with_isel)."""
    tool, *rest = COMPILERS[program.source.suffix]
    tool = dosbatch.c_frontend() if program.source.suffix == ".c" else tool
    dialect = ["--dialect", program.dialect, "--runtime", program.dialect] if program.source.suffix == ".bas" else []
    # LLRM_EXCESS: a BASIC program's excess precision, set the same on both sides of a pair; LLRM_EXTRA_FLAGS: flags for every program (an ablation)
    excess = [f"-fexcess-precision={os.environ['LLRM_EXCESS']}"] if program.source.suffix == ".bas" and os.environ.get("LLRM_EXCESS") else []
    extra = os.environ.get("LLRM_EXTRA_FLAGS", "").split()
    if program.source.suffix == ".c":
        # llrm-cc takes the target as a row (compile_env), not a -m flag, and stops at the object with -c.
        tool, flags = "llrm-cc", [one for one in program.flags if one not in ("-m16", "-m32")]
        startup = dosbatch.startup_flags(dosbatch.target_of(program.flags, dosbatch.REAL_MODE))
        command = [str(BIN / tool), "-c", str(program.source), *rest, *dialect, *startup, *flags, *excess, *extra, "-o", str(obj)]
        return dosbatch.with_isel(command)
    command = [str(BIN / tool), str(program.source), *rest, *dialect, *program.flags, *excess, *extra, "-o", str(obj)]
    return dosbatch.with_isel(command)


def compile_env(program: Program) -> dict[str, str]:
    """What `compile_command` needs set: llrm-cc's target row, for a C program where the run builds C with it."""
    if program.source.suffix != ".c":
        return {}
    return dosbatch.c_compile(program.source, Path("x.obj"), dosbatch.target_of(program.flags, dosbatch.REAL_MODE), "-O2", Path("."), [])[1]


def compile_one(program: Program, obj: Path) -> str | None:
    env = compile_env(program)
    done = cpulimit.run(compile_command(program, obj), 300, capture_output=True, text=True, **({"env": {**os.environ, **env}} if env else {}))
    if done.returncode != 0 or not obj.exists():
        return "compile: " + (done.stderr or done.stdout).strip()[-600:]
    return None


def data_files(program: Program) -> tuple[Path, ...]:
    """The files a program reads: beside its source, or `@name` for a cached corpus (tools/dosbatch/corpus.py)."""
    return tuple(corpus.path(one[1:]) if one.startswith("@") else program.source.parent / one for one in program.data)


def missing_frontend(program: Program) -> str | None:
    """Why `program` cannot be compiled at all: its front end is not in the bin dir, or None. A run without it reads as 16 FAILs."""
    tool = {".bas": "llrm-qb", ".nib": "llrm-nib"}.get(program.source.suffix, "llrm-cc")
    if not (BIN / tool).exists():
        return f"{BIN / tool} is not built (cargo build --release --bin {tool})"
    return None


def unavailable(program: Program) -> str | None:
    """Why a program's corpus or Open Watcom's compiler cannot be had, or None."""
    target = dosbatch.target_of(program.flags, dosbatch.REAL_MODE)
    if any(one.endswith(".wc") for one in program.link) and not dosbatch.watcom_cc(target).exists():
        return f"{dosbatch.watcom_cc(target)} is not built (toolchain/owshim/build.sh builds the tree)"
    for one in program.data:
        if one.startswith("@"):
            try:
                corpus.path(one[1:])
            except corpus.Unavailable as error:
                return str(error)
    return None


def linked(program: Program, target: str) -> list[Path]:
    """The files a program's `link:` names for `target` (`dosbatch.link_files`)."""
    return dosbatch.link_files(program.source, program.link, target)


def build_foreign(program: Program, target: str, work: Path, stem: str) -> tuple[Path, ...]:
    """The C and assembly files a Nib program links, built for `target`; C sees the declarations of the program's exports as NAME.h."""
    if not program.link:
        return ()
    level = program.flags[0] if program.flags else "-O2"
    include = work / f"{stem}_inc"
    include.mkdir(exist_ok=True)
    # Nib's `"c"` is the target's default ABI, which the Watcom rows of llrm-cc do not share (cdecl): say it, or the C objects define
    # `_checksum` where Nib imports `checksum_`.
    abi = [one for one in program.flags if one.startswith("-mabi=")] or [f"-mabi={dosbatch.linkrecipe.default_abi(target)}"]
    declared = subprocess.run([str(BIN / "llrm-nib"), str(program.source), "--declare", "h", dosbatch.m_flag(target), *abi], capture_output=True, text=True)
    if declared.returncode != 0:
        raise dosbatch.BuildError("declare: " + declared.stderr.strip())
    (include / f"{program.source.stem}.h").write_text(declared.stdout)
    objects = []
    for at, source in enumerate(linked(program, target)):
        obj = work / f"{stem}F{at}.obj"
        if source.suffix == ".asm":
            dosbatch.assemble(source, obj, *dosbatch.os_defines(target, "c"))
        else:
            command, env = dosbatch.c_compile(source, obj, target, level, None, abi, dosbatch.startup_flags(target), declarations=include)
            dosbatch._host(command, env)
        objects.append(obj)
    return tuple(objects)


def build(program: Program, work: Path, stem: str) -> Job | str:
    """The job that runs `program`, or why it did not build."""
    # `place` skips a name another job has placed, so a path that exists nowhere passed while it shared a launch with a job of the same name
    if gone := [one for one in data_files(program) if not one.exists()]:
        return f"data file missing: {gone[0]}"
    target = dosbatch.target_of(program.flags, dosbatch.REAL_MODE)
    if program.source.suffix == ".nib" and target != dosbatch.REAL_MODE:
        exe, obj = work / f"{stem}.exe", work / f"{stem}.obj"
        done = cpulimit.run(dosbatch.with_isel([str(BIN / "llrm-nib"), str(program.source), *program.flags, "-o", str(obj), "--procedure-segments"]), 300, capture_output=True, text=True)
        if done.returncode != 0 or not obj.exists():
            return "compile: " + (done.stderr or done.stdout).strip()[-600:]
        try:
            foreign = build_foreign(program, target, work, stem)
            loaders = dosbatch.link_nib(target, program.source, obj, exe, work, program.flags[0] if program.flags else "-O2", foreign, tuple(one for one in program.flags if one.startswith("-mabi=")))
            dosbatch.check_loads(exe)
        except (dosbatch.BuildError, dosbatch.TooBig) as error:
            return f"link: {error}"
        return Job(stem, "exe", exe, files=(*data_files(program), *loaders))
    if program.source.suffix == ".nib":
        exe = work / f"{stem}.exe"
        extras = [str(one) for one in linked(program, target)]
        nib_flags = " ".join(compiler_arguments(program.source, program.flags))
        done = cpulimit.run([str(ROOT / "tools" / "nib-build.sh"), str(program.source), str(exe), *program.flags[:1], *extras], 300,
                            capture_output=True, text=True, env={**os.environ, "LLRM_BIN": str(BIN), "TOOLCHAIN": str(BIN), "NIB_FLAGS": nib_flags})
        if done.returncode != 0 or not exe.exists():
            return "build: " + (done.stderr or done.stdout).strip()[-600:]
        try:
            dosbatch.check_loads(exe)
        except dosbatch.TooBig as error:
            return f"build: {error}"
        return Job(stem, "exe", exe, files=data_files(program))
    obj = work / f"{stem}.obj"
    if problem := compile_one(program, obj):
        return problem
    if program.source.suffix == ".c":
        exe = work / f"{stem}.exe"
        target = dosbatch.target_of(program.flags, dosbatch.REAL_MODE)
        level = program.flags[0] if program.flags else "-O2"
        try:
            # Its own files, as Nib's: a C file by llrm-cc, a `.wc` by Open Watcom's wcc386, an assembly file by jwasm.
            others = []
            for at, source in enumerate(one for one in linked(program, target) if one.name != Path(dosbatch.target_link(target)["last"][0]).name):
                extra = work / f"{stem}F{at}.obj"
                if source.suffix == ".wc":
                    dosbatch.watcom_compile(source, extra, target)
                elif source.suffix == ".asm":
                    dosbatch.assemble(source, extra, *dosbatch.os_defines(target, "c"))
                else:
                    command, env = dosbatch.c_compile(source, extra, target, level, dosbatch.c_include(target, work), [one for one in program.flags if one.startswith("-mabi=")], dosbatch.startup_flags(target))
                    dosbatch._host(command, env)
                others.append(extra)
            loaders = dosbatch.link_target(target, obj, exe, work, objects_after=tuple(others), defines=dosbatch.os_defines(target, "c", next((one[len("-mabi="):] for one in program.flags if one.startswith("-mabi=")), None)))
            dosbatch.check_loads(exe)
        except (dosbatch.BuildError, dosbatch.TooBig) as error:
            return f"link: {error}"
        return Job(stem, "exe", exe, files=(*data_files(program), *loaders))
    extras = []
    for at, one in enumerate(program.link):
        extra = work / f"{stem}L{at}.obj"
        done = cpulimit.run(dosbatch.with_isel([str(BIN / "llrm-nib"), str(program.source.parent / one), "-o", str(extra), "-O2"]), 300, capture_output=True, text=True)
        if done.returncode != 0 or not extra.exists():
            return f"build {one}: " + (done.stderr or done.stdout).strip()[-600:]
        extras.append(extra)
    return Job(stem, "obj", obj, objects=tuple(extras), files=data_files(program))


LAUNCHES = 8  # DOSBox launches at once per dialect: each its own work directory


def dealt(jobs: list, shares: int) -> list[list]:
    """`jobs` in `shares` runs, dealt round-robin (neighbouring programs cost alike)."""
    return [jobs[at::shares] for at in range(max(1, min(shares, len(jobs))))]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("select", nargs="*")
    parser.add_argument("--work", type=Path, help="where to build and run; one private to this run by default")
    parser.add_argument("--retarget", help="build each Nib program for this target instead, against its own .out")
    parser.add_argument("--abi", help="build each C and Nib program with -mabi=ABI, against its own .out: the same programs, another convention")
    args = parser.parse_args()
    programs = discover(args.select)
    if args.retarget and (why := dosbatch.linkrecipe.unknown([args.retarget])):
        parser.error(why)
    if args.retarget:
        programs = [dataclasses.replace(p, flags=[*p.flags, dosbatch.m_flag(args.retarget)]) for p in programs if p.source.suffix == ".nib" and dosbatch.target_of(p.flags, "") == ""]
    if args.abi:
        # Only the programs whose target has that ABI: the compilers refuse the others.
        has = {}
        for target in dosbatch.target_modes():
            done = subprocess.run([str(BIN / dosbatch.c_frontend()), dosbatch.m_flag(target), f"-mabi={args.abi}", "--os-layer", "directory"], capture_output=True, text=True)
            has[target] = done.returncode == 0
        programs = [dataclasses.replace(p, flags=[*p.flags, f"-mabi={args.abi}"]) for p in programs if p.source.suffix in (".c", ".nib") and not any(one.startswith("-mabi=") for one in p.flags) and has[dosbatch.target_of(p.flags, dosbatch.REAL_MODE)] and not any(one.endswith(".wc") for one in p.link)]
    refused = [(one, missing_frontend(one)) for one in programs if missing_frontend(one)]
    for program, why in refused:
        print(f"REFUSED  {program.name}: {why}")
    if refused:
        return 2
    for program in [one for one in programs if unavailable(one)]:
        print(f"SKIP  {program.name}: {unavailable(program)}")
        programs.remove(program)
    if not programs:
        print("no programs selected")
        return 1
    own = args.work is None
    work = dosbatch.private_work("tests-run") if own else args.work
    objs = work.with_name(work.name + "-obj")
    objs.mkdir(parents=True, exist_ok=True)
    stems = {p.name: f"T{at:03d}" for at, p in enumerate(programs)}
    mode = os.environ.get("LLRM_ISEL")
    report = work.with_name(work.name + "-isel.txt")
    if mode:
        report.unlink(missing_ok=True)
        os.environ["LLRM_ISEL_REPORT"] = str(report)
    with ThreadPoolExecutor(max_workers=cpulimit.pool_workers()) as pool:
        built = dict(zip((p.name for p in programs), pool.map(lambda p: build(p, objs, stems[p.name]), programs)))
    if mode:
        dag, old = dosbatch.isel_proof(report, mode)
        print(f"isel proof ({report.name}): LLRM_ISEL={mode}: {dag} functions selected by the DAG path, {old} by the old selector")
    launches = []
    for dialect, tools in TOOLS.items():
        jobs = [dataclasses.replace(built[p.name], args=f"< {p.stdin.upper()}") if p.stdin else built[p.name] for p in programs if p.dialect == dialect and isinstance(built[p.name], Job)]
        launches += [(share, work / f"{dialect}{at}", tools) for at, share in enumerate(dealt(jobs, LAUNCHES)) if share]
    ran = {}
    with ThreadPoolExecutor(max_workers=max(1, len(launches))) as pool:
        for got in pool.map(lambda one: dosbatch.run(one[0], one[1], tools=one[2]), launches):
            ran |= got
    bad = passed = known = 0
    for program in programs:
        problem = built[program.name] if isinstance(built[program.name], str) else None
        if not problem:
            result = ran[stems[program.name]]
            if result.status != "ok":
                problem = f"{result.status}: {result.detail}"
            else:
                got = masked(lines(result.text), program.mask)
                problem = first_difference(lines(program.out.read_text()), got)
        marked = program.known or xfail.issue_of(f"run {program.name}")  # a `known:` header, or the XFAIL list (tools/xfail.toml)
        if problem and marked:
            known += 1
            print(f"KNOWN {program.name} ({marked}): {problem}")
        elif problem:
            bad += 1
            print(f"FAIL  {program.name}: {problem}")
        elif marked:
            bad += 1
            print(f"XPASS {program.name}: passes; remove its known mark ({marked})")
        else:
            passed += 1
    print(f"{len(programs)} programs: {passed} pass, {known} known, {bad} fail")
    if own and not bad:
        dosbatch.discard(work)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
