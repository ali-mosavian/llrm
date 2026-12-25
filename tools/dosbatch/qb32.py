"""The QB runtime on the flat 32-bit target (DOS/32A): build it, build programs for it, run them, compare their output with
the one each bench program states (bench/NAME/NAME.out).

    python tools/dosbatch/qb32.py [--work DIR] [NAME ...]     (the 25 bench programs by default)
"""

from __future__ import annotations

import argparse
import functools
import os
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import corpus  # noqa: E402
import dosbatch  # noqa: E402
import qbruntime  # noqa: E402

TARGET = dosbatch.linkrecipe.named(32)
RUNTIME = qbruntime.RUNTIME


# The OS layer's directory is the target's to say (the compiler's --os-layer); the QB runtime's code for it sits beside it under runtime/qb. Asked on
# first use, not at import: importing a tool must not need a built compiler (33 test modules failed collection without one).
@functools.cache
def shared() -> Path:
    return Path(dosbatch.os_layer(TARGET, "directory", "c"))


def platform() -> Path:
    return RUNTIME / shared().parent.name / shared().name


def start_files() -> list[str]:
    return [str((platform() / "start.asm").relative_to(dosbatch.ROOT)), str((shared() / "start.asm").relative_to(dosbatch.ROOT))]


def __getattr__(name):
    lazy = {"SHARED": shared, "PLATFORM": platform, "START_FILES": start_files}
    if name in lazy:
        return lazy[name]()
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


OBJECTS = Path.home() / ".cache" / "llrm" / "qb32-objs"


EXTENDER_NOTE = re.compile(rb"DOS/32A warning \(9003\): real mode interrupt vector has been modified: INT [0-9A-Fa-f]+h\r?\n")


def without_extender_notes(output: bytes) -> bytes:
    """`output` without DOS/32A's exit note that a program changed a real-mode interrupt vector (paint_queue sets INT 43h, the font pointer): the extender's line, not the program's."""
    return EXTENDER_NOTE.sub(b"", output)


def _stamp(*names: str) -> str:
    """Which build of the tools these are: the size and time of each."""
    parts = []
    for name in names:
        path = dosbatch.BIN / name
        stat = path.stat() if path.exists() else None
        parts.append(f"{name}:{stat.st_size}:{stat.st_mtime_ns}" if stat else name)
    return "|".join(parts)


def runtime_roots(target: str) -> tuple[Path, ...]:
    """Every directory `target`'s runtime build reads: the QB runtime, the target's OS layer and C runtime, and the headers
    llrm-cc's rows include."""
    return (RUNTIME, Path(dosbatch.os_layer(target, "directory", "c")), dosbatch.ROOT / "runtime" / "c" / target, dosbatch.ROOT / "toolchain" / "clang")


def _tree(target: str) -> str:
    """`target`'s runtime sources, headers and start-up files, by content."""
    import hashlib

    digest = hashlib.sha256()
    for directory in runtime_roots(target):
        for path in sorted(directory.rglob("*")):
            if path.is_file() and path.suffix in (".c", ".h", ".asm", ".inc", ".toml"):
                digest.update(str(path.relative_to(directory.parent)).encode() + path.read_bytes())
    return digest.hexdigest()


def runtime_inputs(target: str, *tools: str) -> tuple[str, str]:
    """(sources, tools) of `target`'s runtime objects.  llrm-cc runs the llc beside it, so a backend rebuilt alone is a
    new compiler; the rows' headers come from the Open Watcom tree too."""
    import llrmbin

    backends = sorted(path.name for path in dosbatch.BIN.glob("llrm*-llc"))
    return _tree(target), _stamp(dosbatch.c_frontend(), *backends, *tools) + "|" + dosbatch.clang_identity() + "|" + llrmbin.ow_tree().name


def cached(key: str, obj: Path, produce) -> None:
    """`obj` from the cache where `key` is in it; else made by `produce()` and kept.  A cached object is what the same
    tools made from the same files, so nothing is rebuilt that has not changed."""
    import hashlib
    import shutil
    import uuid

    kept = OBJECTS / (hashlib.sha256(key.encode()).hexdigest()[:32] + ".obj")
    if kept.exists():
        shutil.copy(kept, obj)
        return
    produce()
    OBJECTS.mkdir(parents=True, exist_ok=True)
    # a name of its own: runs sharing the cache write the same key at the same time, and a shared one was renamed away
    # from under the second (FileNotFoundError); the rename is atomic and the objects equal, so whichever lands is right
    scratch = kept.with_suffix(f".{os.getpid()}.{uuid.uuid4().hex}.tmp")
    try:
        shutil.copy(obj, scratch)
        scratch.replace(kept)
    finally:
        scratch.unlink(missing_ok=True)


def records(path: Path):
    """The records of an OMF object: (type, body)."""
    data = path.read_bytes()
    at = 0
    while at < len(data):
        length = int.from_bytes(data[at + 1 : at + 3], "little")
        yield data[at], data[at + 3 : at + 3 + length - 1]
        at += 3 + length


def name_at(body: bytes, at: int) -> tuple[str, int]:
    size = body[at]
    return body[at + 1 : at + 1 + size].decode("latin-1"), at + 1 + size


def symbols(path: Path) -> tuple[set[str], set[str]]:
    """The names an object defines (PUBDEF) and the ones it needs (EXTDEF)."""
    defined, needed = set(), set()
    for kind, body in records(path):
        if kind in (0x90, 0x91):
            at = 0
            for _ in range(2):  # group and segment indexes
                at += 2 if body[at] & 0x80 else 1
            if body[at - 1] == 0 and (body[at - 2] == 0 if at >= 2 else False):
                at += 2
            step = 4 if kind == 0x91 else 2
            while at < len(body):
                name, at = name_at(body, at)
                at += step
                at += 2 if body[at] & 0x80 else 1
                defined.add(name)
        elif kind == 0x8C:
            at = 0
            while at < len(body):
                name, at = name_at(body, at)
                at += 2 if body[at] & 0x80 else 1
                needed.add(name)
    return defined, needed


def runtime_sources(portable: list[Path], own: list[Path]) -> list[Path]:
    """The sources one build compiles: the target's own, and the portable C that none of them replaces (`qbruntime.portable_not_replaced`)."""
    return sorted([*qbruntime.portable_not_replaced(portable, own), *own])


def c_flags() -> list[str]:
    """What the runtime's C is compiled with: the Open Watcom convention its names (`_gd_set_mode`) and register use follow. A test's C that calls the runtime takes the same."""
    return ["-mabi=watcom", "-I", str(RUNTIME), "-I", str(platform()), *qbruntime.device_includes(platform())]


def build(work: Path) -> dict[str, Path]:
    """The runtime's objects, by source name: the portable C, the target's own, and the OS layer's."""
    work.mkdir(parents=True, exist_ok=True)
    include = dosbatch.c_include(TARGET, work)
    made: dict[str, Path] = {}
    failures = []
    tree, tools = runtime_inputs(TARGET, "jwasm", "jwlink")
    for source in runtime_sources(list(RUNTIME.glob("*.c")), qbruntime.platform_sources_of(platform())):
        if source.name == "start.asm":
            continue
        obj = work / f"{source.stem}.obj"

        def produce(source=source, obj=obj):
            if source.suffix == ".c":
                dosbatch._host(*dosbatch.c_compile(source, obj, TARGET, "-Os", include, [], c_flags()))
            else:
                dosbatch.assemble(source, obj)

        try:
            cached(runtime_key(source, tree, tools), obj, produce)
        except dosbatch.BuildError as error:
            failures.append(f"{source.name}: {str(error).splitlines()[-1][:160]}")
            continue
        made[source.stem] = obj
    if failures:
        print("not built:", *failures, sep="\n  ", file=sys.stderr)
    return made


def closure(program: Path, objects: dict[str, Path]) -> list[Path]:
    """The runtime objects a program needs: those defining what it, and what they, leave undefined."""
    owners: dict[str, str] = {}
    needs: dict[str, set[str]] = {}
    for name, obj in objects.items():
        defined, needed = symbols(obj)
        needs[name] = needed
        owners.update({symbol: name for symbol in defined})
    chosen: set[str] = set()
    pending = sorted(symbols(program)[1])
    while pending:
        symbol = pending.pop()
        owner = owners.get(symbol)
        if owner and owner not in chosen:
            chosen.add(owner)
            pending.extend(sorted(needs[owner]))
    # the link order is the objects' names': it is the layout, and a layout that followed the hash of a set's strings moved a
    # program's count by 2% from one run to the next
    return [objects[name] for name in sorted(chosen)]


def data_files(source: Path) -> tuple[Path, ...]:
    """The files a bench program reads (its `' data:` header): beside it, or `@name` for a cached corpus."""
    for line in source.read_text(encoding="latin-1").splitlines()[:6]:
        if match := re.match(r"\s*'\s*data:\s*(.*?)\s*$", line):
            return tuple(corpus.path(one[1:]) if one.startswith("@") else source.parent / one for one in match.group(1).split())
    return ()


def basic_key(source: Path, flags: tuple[str, ...]) -> str:
    """What decides the object a BASIC source compiles to: its bytes, the flags, and the compiler's build."""
    return f"basic|{source.read_bytes().hex()}|{flags}|{_stamp('llrm-qb')}|{_environment()}"


def runtime_key(source: Path, tree: str, tools: str) -> str:
    """What decides a runtime object: its source, every source and header of the runtime, and the tools' builds."""
    return f"runtime|{source}|{tree}|{tools}|{_environment()}"


def _environment() -> str:
    """The compiler's own switches (`LLRM_*`) change what it emits: an object made under one is not another's."""
    return repr(sorted((name, value) for name, value in os.environ.items() if name.startswith("LLRM_")))


def compile_basic(source: Path, obj: Path, flags: tuple[str, ...] = ("-O2",)) -> str | None:
    """`source` compiled to `obj` for the flat target, or why not.  The object is kept by the source's bytes, the flags and
    the compiler's build, so a program is compiled again only when one of them changes."""
    try:
        cached(basic_key(source, flags), obj, lambda: _compile_basic(source, obj, flags))
    except RuntimeError as error:
        return str(error)
    return None


def _compile_basic(source: Path, obj: Path, flags: tuple[str, ...]) -> None:
    done = dosbatch.subprocess.run(dosbatch.with_isel([str(dosbatch.BIN / "llrm-qb"), str(source), "--dialect", "qb45", "-fqb-runtime=llrm", dosbatch.m_flag(TARGET), *flags, "-o", str(obj)]), capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError((done.stderr or done.stdout).strip()[-400:])


def link(program: Path, objects: dict[str, Path], exe: Path, work: Path) -> tuple[Path, ...]:
    return dosbatch.link_target(TARGET, program, exe, work, runtime=(start_files(), []), objects_after=tuple(closure(program, objects)), defines=dosbatch.os_defines(TARGET, "qb"))


# Every dos32 run is on virtual time (the fork's `[cpu] virtual time`): the guest clock follows the instructions it
# runs, `rate` of them to an emulated millisecond, with no host throttle and the idle part of a clock-polling wait
# skipped.  A run gives the same emulated time every time whatever the host is doing, and its budget is a count of guest
# instructions (a wall-clock budget made grep fail when other jobs were running).  The rate is a lever: the emulator
# does its per-millisecond work (timers, events) every `rate` instructions, so a program that computes wants a high one
# (the 25 bench programs took 5 minutes at 2000, half a minute at 100000), and one that waits on TIMER a low one (the
# demos' delay loops cost their instructions, so 1/50th of the wall time at 2000).  A game's speed follows the rate.
# The bench's rate puts no timer tick in a run (a tick is 55 ms: 5.5e9 instructions, the longest bench program runs 6e8): the interrupt handler
# the extender chains to cost about 120 instructions a tick, which of them fell inside a counted kernel, and in what context,
# moved every row by tens of instructions when the program's size moved the phase.  No bench program waits on TIMER.
BENCH_RATE = 100_000_000
DEMO_RATE = 2_000
BUDGET_INSTRUCTIONS = 12_000_000_000


def virtual_conf(rate: int) -> str:
    conf = dosbatch.CONF.replace(dosbatch.CYCLES, f"virtual time=true\nvirtual time rate={rate}")
    assert conf != dosbatch.CONF
    return conf


BENCH_CONF = virtual_conf(BENCH_RATE)
DEMO_CONF = virtual_conf(DEMO_RATE)
# the emulated clock a run may take: grep's 10 MB of disk reads cost 1 to 3 s of it (the instruction budget is no longer this)
BUDGET_MS = 10_000


def run_jobs(jobs, work: Path):
    """dosbatch.run at the fixed rate, with the budget in guest instructions."""
    return dosbatch.run(jobs, work, conf=BENCH_CONF, budget_ms=BUDGET_MS)


def run(names: list[str], work: Path) -> dict[str, tuple[str, bool]]:
    """Build each bench program and the runtime for the flat target, run them in one session, and say for each how it ended
    and whether its output is the stated one; a program that did not build says why in place of the status."""
    work.mkdir(parents=True, exist_ok=True)
    runtime = build(work / "runtime")
    found: dict[str, tuple[str, bool]] = {}
    jobs, wanted = [], {}
    for at, name in enumerate(names):
        source = dosbatch.ROOT / "bench" / name / f"{name}.bas"
        obj = work / f"{name}.obj"
        if reason := compile_basic(source, obj):
            found[name] = (f"compile: {reason}", False)
            continue
        try:
            loaders = link(obj, runtime, work / f"{name}.exe", work)
        except dosbatch.BuildError as error:
            found[name] = (f"link: {str(error)[-300:]}", False)
            continue
        stem = f"P{at:03d}"
        jobs.append(dosbatch.Job(stem, "exe", work / f"{name}.exe", files=(*loaders, *data_files(source))))
        wanted[stem] = (name, (source.parent / f"{name}.out").read_bytes())
    if jobs:
        results = run_jobs(jobs, work / "run")
        for job in jobs:
            name, want = wanted[job.stem]
            got = qbruntime.raw_output(work / "run", job.stem)
            found[name] = (results[job.stem].status, got.replace(b"\r\n", b"\n") == want.replace(b"\r\n", b"\n"))
    return found


def flat_programs(names: list[str], work: Path) -> dict[str, str]:
    """Each program of tests/qbflat (NAME.bas, with NAME.out) on the flat target: what only a flat target can do, so
    BCOM45 has no output to compare. '' where it printed NAME.out, else the first difference or why it did not run."""
    work.mkdir(parents=True, exist_ok=True)
    runtime = build(work / "runtime")
    found, jobs, stems = {}, [], {}
    for at, name in enumerate(names):
        source = dosbatch.ROOT / "tests" / "qbflat" / f"{name}.bas"
        obj = work / f"{name}.obj"
        if reason := compile_basic(source, obj):
            found[name] = f"compile: {reason}"
            continue
        try:
            loaders = link(obj, runtime, work / f"{name}.exe", work)
        except dosbatch.BuildError as error:
            found[name] = f"link: {str(error)[-300:]}"
            continue
        stems[f"F{at:03d}"] = name
        jobs.append(dosbatch.Job(f"F{at:03d}", "exe", work / f"{name}.exe", files=loaders))
    if jobs:
        results = run_jobs(jobs, work / "run")
        for job in jobs:
            name = stems[job.stem]
            if results[job.stem].status != "ok":
                found[name] = f"run: {results[job.stem].status}"
                continue
            want = (dosbatch.ROOT / "tests" / "qbflat" / f"{name}.out").read_bytes()
            got = without_extender_notes(qbruntime.raw_output(work / "run", job.stem))
            found[name] = qbruntime.first_byte_difference(want.replace(b"\r\n", b"\n"), got.replace(b"\r\n", b"\n"))
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, default=None)
    parser.add_argument("names", nargs="*")
    args = parser.parse_args()
    work = args.work or Path(tempfile.mkdtemp(prefix="qb32-"))
    found = run(args.names or list(qbruntime.MILESTONE_ONE), work)
    for name, (status, same) in found.items():
        print(f"{name:<14}{status:<10}{'same' if same else 'DIFFERENT'}")
    return 0 if all(same for _, same in found.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
