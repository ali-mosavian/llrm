#!/usr/bin/env python3
"""The behavioural tier: after a merge that touches the register allocator, the coalescer, liveness, the selector, the peephole or the frame, build the bins once and run
the call-shaped tests/run programs (the regparm3_matrix family and the programs that keep values across calls), and say so within minutes when one is wrong.

    tools/behavioural.py [--tip SHA] [--watch SECONDS]     one check of origin/release/next (or SHA), or a check every SECONDS after a fetch

Not a gate and not before a merge: the hourly sweep stays the official line (the 23:00 sweep of 2026-10-23 found #4152's wrong output 18 minutes after it landed; this
finds it after the build and a few seconds of runs). A red line is `BEHAVIOURAL RED: <merge> <program>`, appended to the log (BEHAVIOURAL_LOG, default
~/scratch/coordwork/behavioural.log) and printed; the coordinator routes the owner, fix forward or revert.
"""
from __future__ import annotations

import argparse
import os
import tempfile
import tomllib
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

BRANCH = os.environ.get("LAND_BRANCH", "release/next")  # the integration branch (tools/landing/branch.sh)

ROOT = Path(__file__).resolve().parent.parent
BASE = f"origin/{BRANCH}"
LOG = Path(os.environ.get("BEHAVIOURAL_LOG") or Path.home() / "scratch/coordwork/behavioural.log")
STATE = Path(os.environ.get("BEHAVIOURAL_STATE") or Path.home() / "scratch/coordwork/behavioural.state")
WORKTREE = Path(os.environ.get("BEHAVIOURAL_WORKTREE") or Path.home() / "scratch/wt-behavioural")
TARGET = Path(os.environ.get("BEHAVIOURAL_TARGET") or Path.home() / "scratch/tgt-behavioural")

# tests/run/c programs (a stem without a .out is skipped by discovery): the matrix family and the ones that keep a value, a frame or a register across a call
PROGRAMS = (
    "regparm3_matrix_22", "regparm3_matrix_31", "regparm3_matrix_4", "call_keeps", "double_across_a_call_result", "far_pointer_call", "far_return", "float_return",
    "frame_address_stack_args", "fsgs_call", "i64_param_home", "ia16_abi", "inlined_calls_keep_stores_through_far_alias", "inlined_tail_call_keeps_frame_stores",
    "long_double_arguments", "old_style_extra_args", "pair_return", "register_args_truncate", "spill_store_order", "sysv_abi", "x87_arguments",
    # the other frontends and runtimes #4146 broke (10 of 1014 at a1d904596): a memfuncs C program, QB programs, Nib examples, grep in BASIC
    "memfuncs_runtime", "bounds", "range_power", "channels", "level", "grep",
    # #11017 stored call arguments over the return address of the flat QB main: fib crashed on m32
    "fib",
    # #8174's DSE deleted a call that fills a local before it escapes: LINE drew nothing on DOS
    "initialized_then_escapes",
    # a call area stored from SP over a register the prologue saved below it (m64 #10666 exposed it, m32 when shrink-wrapped)
    "call_area_below_saved", "call_area_shrink_wrapped",
    # TwoAddress moved a shift below the def of CL a second shift needs: GORILLA's sun painted wrong on m32 (qbrt paint_sun)
    "shift_two_counts",
)


def touches(files: list[str]) -> bool:
    """Whether the files change code the call-shaped programs depend on: the `[touches]` table of tools/behavioural_programs.toml."""
    rules = table()["touches"]
    include, exclude = (re.compile("|".join(rules[key])) for key in ("include", "exclude"))
    return any(include.search(f) and not exclude.search(f) for f in files)


def merges(old: str, new: str, cwd: Path = ROOT) -> list[tuple[str, str, bool]]:
    """(sha, subject, touches the tier's paths) of the first-parent commits in old..new, oldest first."""
    out = subprocess.run(["git", "log", "--first-parent", "--reverse", "--name-only", "--format=@@%H\t%s", f"{old}..{new}"], cwd=cwd, capture_output=True, text=True, check=True).stdout
    found, current = [], None
    for line in out.splitlines():
        if line.startswith("@@"):
            sha, _, subject = line[2:].partition("\t")
            current = [sha, subject, []]
            found.append(current)
        elif line and current is not None:
            current[2].append(line)
    return [(sha, subject, touches(files)) for sha, subject, files in found]


def table() -> dict:
    return tomllib.loads((ROOT / "tools/behavioural_programs.toml").read_text())


def qbrt_set() -> list[str]:
    """The tests/qbrt programs of tools/behavioural_programs.toml run by qbrt_run."""
    return list(table()["qbrt"])


def qbgfx_set() -> list[str]:
    """The tests/qbrt/gfx_* probes of the table, compared as pictures by test_qbgfx."""
    return list(table()["qbgfx"])


QBRT_HEADER = "== qbrt programs =="
QBGFX_HEADER = "== qbgfx probes =="
NATIVE_HEADER = "== native programs =="


def native_targets() -> list[str]:
    """The host targets of tools/behavioural_programs.toml: the same C programs, built for them and run as processes (tools/runsweep.py), against the same `.out`."""
    return list(table()["native"])


def run_native(cwd: Path, env: dict) -> str:
    """runsweep's report per native target, each under a `NATIVE-TARGET <t>` line. A sweep that fails with no WRONG or TIMEOUT cell (a crash, no runner) is `FAILED-NATIVE <t>`."""
    dist = env.get("LLRM_BIN", "")
    only = ",".join(name for name in PROGRAMS if (cwd / "tests/run/c" / f"{name}.c").exists())
    out = []
    for target in native_targets():
        done = subprocess.run([sys.executable, "tools/runsweep.py", "--dist", dist, "--target", target, "--levels", "O1,O2", "--jobs", "4", "--only", only], cwd=cwd, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
        named = re.search(r"^(WRONG|TIMEOUT)\s", done.stdout, re.M)
        out.append(f"NATIVE-TARGET {target}\n{done.stdout}{done.stderr}" + ("" if done.returncode == 0 or named else f"FAILED-NATIVE {target}\n"))
    return "\n".join(out)


def run_all(cwd: Path, env: dict) -> str:
    """The output of every program of the tier: the tests/run ones, the tests/qbrt set against QB45, and the gfx probes by picture. A QB run that fails with no program named is red as `qbrt` or `qbgfx`."""
    done = subprocess.run([sys.executable, "tools/dosbatch/run_tests.py", *PROGRAMS], cwd=cwd, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
    with tempfile.TemporaryDirectory(prefix="behavioural-qbrt-") as work:
        qbrt = subprocess.run([sys.executable, "tools/dosbatch/qbrt_run.py", work, "--only", *qbrt_set()], cwd=cwd, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
    unnamed = "" if qbrt.returncode == 0 or re.search(r"^(NOTPASS|COMPILE-FAIL) ", qbrt.stdout, re.M) else "NOTPASS qbrt run failed: no program named\n"
    nodes = [f"tools/dosbatch/test_qbgfx.py::test_graphics_probe_has_no_pixel_different_from_bcom45[{name}]" for name in qbgfx_set()]
    gfx = subprocess.run(["uv", "run", "-q", "--project", "tools", "python", "-m", "pytest", "-q", "-m", "slow_dos", "-p", "no:cacheprovider", *nodes], cwd=cwd, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
    passed = re.search(r"(\d+) passed", gfx.stdout)
    # A skipped or missing case is not a pass: the first control read `ok` with all of them skipped (they need -m slow_dos).
    gfx_unnamed = "" if gfx.returncode == 0 and passed and int(passed[1]) == len(nodes) else ("" if re.search(r"^FAILED .*test_graphics_probe", gfx.stdout, re.M) else f"FAILED qbgfx run failed: {passed[1] if passed else 0} of {len(nodes)} probes passed, no probe named\n")
    return done.stdout + done.stderr + f"\n{QBRT_HEADER}\n" + qbrt.stdout + qbrt.stderr + unnamed + f"\n{QBGFX_HEADER}\n" + gfx.stdout + gfx.stderr + gfx_unnamed + f"\n{NATIVE_HEADER}\n" + run_native(cwd, env)


def red_programs(output: str) -> list[str]:
    """The programs `run_tests.py` printed a FAIL for (`FAIL  c/NAME.c [...]: ...`) and the qbrt ones that did not pass (`NOTPASS NAME target ...`, `COMPILE-FAIL NAME ...`)."""
    red = {m.group(1) for m in re.finditer(r"^FAIL\s+\S*?/?([\w.]+?)\.(?:c|bas|nib)\b", output, re.M)}
    native = output.partition(NATIVE_HEADER)
    target = None
    for line in native[2].splitlines():
        if line.startswith("NATIVE-TARGET "):
            target = line.split()[1]
        elif found := re.match(r"^(?:WRONG|TIMEOUT)\s+-O\w+\s+(\w+)\.c", line):
            red.add(f"{found[1]}@{target}")
        elif line.startswith("FAILED-NATIVE "):
            red.add(f"native@{line.split()[1]}")
    output = native[0]
    qb = output.partition(QBRT_HEADER)[2]
    red |= {m.group(1) for m in re.finditer(r"^(?:NOTPASS|COMPILE-FAIL)\s+(\S+)", qb.partition(QBGFX_HEADER)[0], re.M)}
    red |= {m.group(1) for m in re.finditer(r"^FAILED \S*test_qbgfx\.py::test_graphics_probe_has_no_pixel_different_from_bcom45\[(\w+)\]", qb.partition(QBGFX_HEADER)[2], re.M)}
    red |= {m.group(1) for m in re.finditer(r"^FAILED (qbgfx) run failed", qb.partition(QBGFX_HEADER)[2], re.M)}
    return sorted(red)


def red_lines(suspects: list[tuple[str, str, bool]], programs: list[str]) -> list[str]:
    """One `BEHAVIOURAL RED: <merge> <program>` per red program, naming the merges of the range that touch the paths (the culprit is among them; a range of one is it)."""
    named = [(sha, subject) for sha, subject, touching in suspects if touching] or [(sha, subject) for sha, subject, _ in suspects]
    who = " | ".join(f"{sha[:9]} {subject}" for sha, subject in named) or "?"
    return [f"BEHAVIOURAL RED: {who} {program}" for program in programs]


def build_command() -> list[str]:
    """The release build, behind the build slot when one is named (LLRM_BUILDSLOT) or on PATH; cargo directly otherwise."""
    slot = os.environ.get("LLRM_BUILDSLOT") or shutil.which("buildslot")
    return ["nice", "-n", "10", *([slot] if slot else []), "cargo", "build", "--release", "-q", "--bins"]


def build_bins(worktree: Path, target: Path) -> Path | str:
    """The release binaries of `worktree` built into `target` (touched, the runners refuse a binary older than its sources), or the build's failure text."""
    env = {k: v for k, v in os.environ.items() if k != "RUSTFLAGS"} | {"CARGO_INCREMENTAL": "0", "CARGO_TARGET_DIR": str(target)}
    built = subprocess.run(build_command(), cwd=worktree, env=env, capture_output=True, text=True)
    if built.returncode:
        return f"FAIL  build: {built.stderr.strip()[-200:]}"
    binaries = target / "release"
    for one in binaries.iterdir():
        if one.is_file():
            one.touch()
    return binaries


def build_and_run(tip: str) -> str:
    """The output of the programs on a release build of `tip` (built in its own worktree and target)."""
    if not WORKTREE.exists():
        subprocess.run(["git", "worktree", "add", "-q", "--detach", str(WORKTREE), tip], cwd=ROOT, check=True)
    subprocess.run(["git", "checkout", "-q", "--detach", tip], cwd=WORKTREE, check=True)
    binaries = build_bins(WORKTREE, TARGET)
    if isinstance(binaries, str):
        return binaries
    env = {**os.environ, "CARGO_TARGET_DIR": str(TARGET), "LLRM_BIN": str(binaries), "DOSBOX_BIN": str(binaries / "dosbox-x")}
    return run_all(WORKTREE, env)


def check(tip: str, last: str | None, build=build_and_run, log: Path | None = None) -> list[str]:
    """The red lines of one check: nothing when no merge since `last` touches the paths, else the programs wrong on `tip`."""
    suspects = merges(last, tip) if last else [(tip, "", True)]
    if not any(touching for _, _, touching in suspects):
        return []
    lines = red_lines(suspects, red_programs(build(tip)))
    if log and lines:
        log.parent.mkdir(parents=True, exist_ok=True)
        with open(log, "a") as handle:
            handle.write("\n".join(f"{time.strftime('%F %T')} {line}" for line in lines) + "\n")
    return lines


def once(tip_ref: str | None) -> int:
    subprocess.run(["git", "fetch", "-q", "origin", BRANCH], cwd=ROOT, check=True)
    tip = subprocess.run(["git", "rev-parse", tip_ref or BASE], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    last = STATE.read_text().strip() if STATE.exists() else None
    if last == tip:
        return 0
    lines = check(tip, last, log=LOG)
    STATE.parent.mkdir(parents=True, exist_ok=True)
    STATE.write_text(tip + "\n")
    print("\n".join(lines) if lines else f"behavioural: {tip[:9]} ok (or no merge touched the paths since {(last or '-')[:9]})", flush=True)
    return 1 if lines else 0


def run_bins(bins: Path, run=None) -> int:
    """The tier on existing release binaries: what a positive control runs on a known-bad head and a known-good tip."""
    env = {**os.environ, "LLRM_BIN": str(bins), "DOSBOX_BIN": str(bins / "dosbox-x")}
    import parity_smoke  # noqa: PLC0415
    import parity_squash  # noqa: PLC0415

    for one in parity_squash.with_pinned_clang(env, ROOT):  # the runner's own: without the pinned clangs every compile refuses and every program reads red
        print(f"{parity_smoke.env_fault_prefix()} {one}")
        return 2
    if run is None and "LLRM_CLANG_M16" not in env:
        print(f"{parity_smoke.env_fault_prefix()} LLRM_CLANG_M16 is unset and no pinned clang is built for this tree; build it with `sh toolchain/clangbuild.sh m16`")
        return 2
    red = red_programs((run or run_all)(ROOT, env))
    print("\n".join(f"BEHAVIOURAL RED: {program}" for program in red) if red else "behavioural: ok")
    return 1 if red else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--tip")
    parser.add_argument("--watch", type=int, metavar="SECONDS")
    parser.add_argument("--bins", type=Path, metavar="DIR", help="run the tier on the release binaries in DIR (no build, no fetch): exit 1 and the red programs, or `behavioural: ok`")
    args = parser.parse_args()
    if args.bins:
        return run_bins(args.bins)
    if not args.watch:
        return once(args.tip)
    while True:
        once(args.tip)
        time.sleep(args.watch)


if __name__ == "__main__":
    sys.exit(main())
