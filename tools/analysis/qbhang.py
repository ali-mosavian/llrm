#!/usr/bin/env python3
"""QB_TREE=<QB checkout> PIN_BIN=<pin bin> qbhang.py ARCH LEVEL DIST [--timeout S] [--memory-gb G] [--slow S] [--jobs N]
(ARCH: m64 m32 arm64): the hang bar. Every unit of the QB product's host builds, compiled by DIST/llrm-cc under a time and a memory cap; a unit that
times out, runs out of memory or crashes fails the bar, and one slower than --slow is listed.

The set is the perf build (`build/hostperf/basic`, the 126 modules of `qbbars.py`) joined with the unit-test build (`build/host/unit_tests`), whose UI
modules are the only ones compiled with the Makefile's default -DAC=1: a combiner hang in one (at -O3) sat outside the 126 and no byte bar saw it. Each unit is compiled with its own flags and `qbbars.py`'s ours-side words."""
import os
import resource
import signal
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

TARGETS = ("build/hostperf/basic", "build/host/unit_tests")


def units(per_target):
    """The (source, flags) of every target, once each, in order: a source one target compiles with other flags is another unit."""
    seen, out = set(), []
    for modules in per_target:
        for source, flags in modules:
            if (source, tuple(flags)) not in seen:
                seen.add((source, tuple(flags)))
                out.append((source, flags))
    return out


def footnote(per_target, merged):
    sources = {s for s, _ in merged}
    parts = ", ".join(f"{len(modules)} in {name}" for name, modules in zip(TARGETS, per_target))
    return f"units: {parts}; {len(merged)} compiles of {len(sources)} sources over both"


# What a failed allocation, a panic or a signal in a child prints: `llrm-cc` exits 1 for a child it lost, so the exit code alone reads a crash as a refusal.
CRASH_WORDS = ("memory allocation of", "panicked at", "did not settle", "SIGABRT", "SIGSEGV", "Segmentation fault", "Aborted", "stack overflow")


def classify(code, seconds, slow, errors=""):
    """ok, refused (a nonzero exit), hang (killed at the time cap), crash (a signal, or a child's abort or panic in `errors`), or slow."""
    if code is None:
        return "hang"
    if code < 0 or (code != 0 and any(word in errors for word in CRASH_WORDS)):
        return "crash"
    if code != 0:
        return "refused"
    return "slow" if seconds > slow else "ok"


def compile_capped(cmd, env, cwd, timeout, memory):
    """(exit code or None at the cap, seconds, the tail of stderr): `cmd` in its own process group, killed whole at `timeout`, address space capped at `memory` bytes."""
    start = time.monotonic()

    def cap():
        os.setsid()
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))

    with tempfile.TemporaryFile() as errors:
        proc = subprocess.Popen(cmd, env=env, cwd=cwd, stdout=subprocess.DEVNULL, stderr=errors, preexec_fn=cap)
        try:
            code = proc.wait(timeout)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()
            code = None
        errors.seek(0, os.SEEK_END)
        errors.seek(max(0, errors.tell() - 4096))
        tail = errors.read().decode(errors="replace")
    return code, time.monotonic() - start, tail


def lacks_aarch64(clang):
    """True when `clang` cannot assemble AArch64: the inline asm of one unit then reads as a refusal of the compiler under test."""
    out = subprocess.run([clang, "--print-targets"], capture_output=True, text=True).stdout
    return "aarch64" not in out.lower()


def option(name, default):
    return type(default)(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else default


def main():
    level = sys.argv[2]
    timeout, slow = option("--timeout", 120.0), option("--slow", 10.0)
    memory, jobs = int(option("--memory-gb", 8.0) * 2**30), option("--jobs", 1)
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import qbbars as Q  # noqa: E402  (reads sys.argv[1:4] and the env; runs nothing at import)

    if Q.A == "arm64":
        assembler = os.environ.get("LLRM_A64_CLANG", "")
        if not assembler or lacks_aarch64(assembler):
            sys.exit("qbhang: arm64 units with inline asm need LLRM_A64_CLANG naming a clang with the AArch64 target; without one they read as refusals")
    per_target = []
    for target in TARGETS:
        os.environ["QB_MAKE_TARGET"] = target
        per_target.append(Q.product_modules())
    merged = units(per_target)
    ours_env = {**os.environ, "LLRM_CC_TARGET": Q.tgt, **({"LLRM_LLC": f"{Q.D}/{Q.R['llc']}"} if Q.R["llc"] else {})}
    words = Q.CF

    def one(unit):
        source, own = unit
        with tempfile.TemporaryDirectory(dir=Q.b) as scratch:
            code, seconds, errors = compile_capped([f"{Q.D}/llrm-cc", *own, *words, "-c", source, "-o", f"{scratch}/o.o"], ours_env, Q.T, timeout, memory)
        return source, classify(code, seconds, slow, errors), seconds

    with ThreadPoolExecutor(jobs) as pool:
        rows = list(pool.map(one, merged))
    counts = {kind: sum(1 for _, k, _ in rows if k == kind) for kind in ("ok", "refused", "slow", "hang", "crash")}
    print(footnote(per_target, merged))
    print(f"{Q.A} -{level}: " + ", ".join(f"{n} {kind}" for kind, n in counts.items()) + f"; cap {timeout:g} s, {memory >> 30} GB")
    for source, kind, seconds in sorted(rows, key=lambda r: -r[2]):
        if kind in ("hang", "crash", "slow"):
            print(f"  {kind}: {source} {seconds:.1f} s")
    sys.exit(1 if counts["hang"] or counts["crash"] else 0)


if __name__ == "__main__":
    main()
