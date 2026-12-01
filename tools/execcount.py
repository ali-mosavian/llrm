"""Executed-instruction counts that may judge an A/B.

A process's count moves with where and how it starts: the environment and argv sit on its stack, a guest's runtime
reads its working directory, and ASLR moves the host stack. QB arm64 -O2 read +0.3% on every program when each side
ran in its own build directory (one binary alone moved 0.12% between two directories of equal length). Both sides of a
pair therefore run from one directory, with exe paths of one length, the same argv and environment, and ASLR off:
`count_pair` refuses a pair that differs, and `staged` copies binaries into one directory to make such a pair.

Only the main thread is counted: the QB runtime's host tick thread spread an A/A of one m68k binary by up to 0.13%.
"""
import shutil
import subprocess
from dataclasses import dataclass
from pathlib import Path

# A process starts with its environment on the stack: the compiler's variables moved a small guest's count by 120
# instructions between two sides that differed only by a backend switch.
GUEST_ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
NO_ASLR = ("setarch", "-R")
# Every A/B line states these: without them a line is no judge.
CONDITIONS = "one cwd, equal-length exe paths, same env and argv, ASLR off, main thread only"
# qemu-user names each guest thread's CPU in its exec log; the main thread's is 0. `Trace 1x:` never matches.
MAIN_THREAD = b"Trace 0: "


class Refused(Exception):
    pass


@dataclass(frozen=True)
class Run:
    exe: Path
    argv: tuple[str, ...]
    cwd: Path
    stdin: bytes = b""


def trace_command(launcher: tuple[str, ...], exe, args) -> list[str]:
    """An emulated guest's exec trace: one instruction per translation block, one line per block, on stderr."""
    return [*NO_ASLR, *launcher, "-one-insn-per-tb", "-d", "exec,nochain", "-D", "/dev/stderr", str(exe), *args]


def retired(stderr: str) -> int | None:
    for line in stderr.splitlines():
        fields = line.split(",")
        if len(fields) > 2 and fields[2].startswith("instructions") and fields[0].isdigit():
            return int(fields[0])
    return None


def count(launcher: tuple[str, ...], run: Run, timeout: int = 3600) -> int | None:
    """Instructions `run` retires: the guest's own under an emulator (`launcher`), `perf stat` natively."""
    if launcher:
        # GUEST_ENV's PATH may not hold the emulator: find it in the caller's.
        launcher = (shutil.which(launcher[0]) or launcher[0], *launcher[1:])
        proc = subprocess.Popen(
            trace_command(launcher, run.exe, run.argv),
            cwd=run.cwd, env=GUEST_ENV, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        )
        proc.stdin.write(run.stdin)
        proc.stdin.close()
        mark, total, tail = MAIN_THREAD, 0, b""
        while chunk := proc.stderr.read(1 << 22):
            data = tail + chunk
            total += data.count(mark)
            tail = data[-(len(mark) - 1) :]
        proc.wait(timeout=timeout)
        return total or None
    # -i: threads the process starts are not counted.
    done = subprocess.run(
        [*NO_ASLR, "perf", "stat", "-i", "-x,", "-e", "instructions:u", "--", str(run.exe), *run.argv],
        cwd=run.cwd, input=run.stdin, capture_output=True, timeout=timeout, env=GUEST_ENV,
    )
    return retired(done.stderr.decode(errors="replace"))


def same_setup(a: Run, b: Run) -> None:
    """Refuse a pair whose sides start differently: only the binaries may differ."""
    if Path(a.cwd).resolve() != Path(b.cwd).resolve():
        raise Refused(f"the sides run from different directories: {a.cwd} and {b.cwd}")
    if len(str(a.exe)) != len(str(b.exe)):
        raise Refused(f"exe paths of different lengths: {a.exe} and {b.exe}")
    if a.argv != b.argv or a.stdin != b.stdin:
        raise Refused("the sides are given different arguments or input")


def count_pair(launcher: tuple[str, ...], a: Run, b: Run, timeout: int = 3600) -> tuple[int | None, int | None]:
    same_setup(a, b)
    return count(launcher, a, timeout), count(launcher, b, timeout)


def spread(a: int, b: int) -> float:
    """An A/A pair's relative spread: a ratio inside its program's spread is a tie."""
    return abs(a - b) / min(a, b)


def staged(exes: list[Path], into: Path) -> list[Path]:
    """Copies of `exes` in `into`, named `x0`, `x1`, ...: one directory, paths of one length."""
    into.mkdir(parents=True, exist_ok=True)
    copies = []
    for at, exe in enumerate(exes):
        copy = into / f"x{at}"
        shutil.copy2(exe, copy)
        copies.append(copy)
    return copies
