"""Executed-instruction counts that may judge an A/B.

A process's count moves with where and how it starts: the environment and argv sit on its stack, a guest's runtime
reads its working directory, and ASLR moves the host stack. QB arm64 -O2 read +0.3% on every program when each side
ran in its own build directory (one binary alone moved 0.12% between two directories of equal length). Both sides of a
pair therefore run from one directory, with exe paths of one length, the same argv and environment, and ASLR off:
`count_pair` refuses a pair that differs, and `staged` copies binaries into one directory to make such a pair.

A program that polls the clock or ticks on SIGALRM (the QB runtime does both) still moves run to run: an A/A of one
m68k QB binary spread 0.12%. Both sides then link `detclock.c` (`detclock_link_args`), a clock that advances a fixed
step per read; `same_setup` refuses a pair where one side has it and the other does not.

The shims are found by marker strings in the image (`carries`), or by the symbols #11152's builds carried. A
--detclock build from before #11152 reads as on the real clock: relink it, and a count taken with it names the
harness sha.
"""
import os
import shutil
import signal
import subprocess
import threading
from dataclasses import dataclass
from pathlib import Path

# A process starts with its environment on the stack: the compiler's variables moved a small guest's count by 120
# instructions between two sides that differed only by a backend switch.
GUEST_ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
NO_ASLR = ("setarch", "-R")
# Every A/B line states these: without them a line is no judge.
CONDITIONS = "one cwd, equal-length exe paths, same env and argv, ASLR off"
DETCLOCK_SRC = Path(__file__).with_name("detclock.c")
# Plain names on 64-bit glibc; 32-bit glibc built with _TIME_BITS=64 calls the time64 ones. Wrapping a name nothing
# calls is a no-op, so every link takes all four.
DETCLOCK_WRAPS = ("clock_gettime", "__clock_gettime64", "setitimer", "__setitimer64")
# libc calls that read the time, arm a timer or draw entropy. A program on the fixed clock that calls one detclock
# does not wrap would be silently noisy, so `unwrapped_time_sources` names it and the build refuses. glibc's own
# getrandom in malloc's init is internal: no link reaches it, and it leaves +-2 instructions.
TIME_SOURCES = frozenset({
    "time", "__time64", "gettimeofday", "__gettimeofday64", "clock", "times", "ftime", "clock_getcpuclockid",
    "alarm", "ualarm", "timer_create", "timer_settime", "__timer_settime64", "timerfd_settime", "__timerfd_settime64",
    "getrandom", "getentropy", "arc4random", "arc4random_buf", "arc4random_uniform", "getitimer", "__getitimer64",
})


class Refused(Exception):
    pass


NATIVE_CAP, GUEST_CAP = 300, 3600  # seconds a run may take; a guest trace logs every block (about 30 min a column)


def cap(launcher: tuple[str, ...], environ=os.environ) -> int:
    """Seconds one run of `launcher` may take: LLRM_EXEC_TIMEOUT if set, else its kind's cap (native or emulated)."""
    given = environ.get("LLRM_EXEC_TIMEOUT")
    return int(given) if given else GUEST_CAP if launcher else NATIVE_CAP


class NonTerminating(Refused):
    """A run that did not exit within its cap, killed with its process group: not a judge, listed and left out of every column."""


def capped(command, run: "Run", timeout: int, stderr=subprocess.PIPE, **popen) -> tuple[subprocess.Popen, threading.Event]:
    """`command` started in a session of its own, and a timer that kills that group at `timeout` seconds. `proc.wait(timeout=)` after
    reading the stream never fired: a guest that never exits froze a counter for 1.5 h (55_life.bas with its .in)."""
    proc = subprocess.Popen(
        command, cwd=run.cwd, env=GUEST_ENV, stdin=subprocess.PIPE, stderr=stderr, start_new_session=True, **popen
    )
    hit = threading.Event()

    def kill():
        hit.set()
        try:
            os.killpg(proc.pid, signal.SIGKILL)  # the group this call started, nobody else's
        except ProcessLookupError:
            pass

    timer = threading.Timer(timeout, kill)
    timer.daemon = True
    timer.start()
    proc.timer = timer
    return proc, hit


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


class Counter:
    """Occurrences of `mark` in a stream read in chunks: a mark split across two chunks is counted once."""

    def __init__(self, mark: bytes):
        self.mark, self.total, self.tail = mark, 0, b""

    def feed(self, chunk: bytes) -> None:
        data = self.tail + chunk
        self.total += data.count(self.mark)
        self.tail = data[-(len(self.mark) - 1) :]


def threaded_natively(run: Run, timeout: int) -> bool:
    """Whether `run` starts a thread: a second run under strace, for its clone calls only."""
    proc, hit = capped(
        ["strace", "-f", "-qq", "-e", "trace=clone,clone3", "-o", "/dev/stderr", str(run.exe), *run.argv], run, timeout,
        stdout=subprocess.DEVNULL,
    )
    try:
        _, err = proc.communicate(run.stdin)
    finally:
        proc.timer.cancel()
    if hit.is_set():
        raise NonTerminating(f"{run.exe} {' '.join(run.argv)} ran past {timeout} s")
    return b"CLONE_THREAD" in err


def count(launcher: tuple[str, ...], run: Run, timeout: int | None = None) -> int | None:
    """Instructions `run` retires: the guest's own under an emulator (`launcher`), `perf stat` natively. A run that
    starts a thread is refused: its count moves with the scheduler (QB's music tick thread spread song.bas 0.5%)."""
    timeout = cap(launcher) if timeout is None else timeout
    if launcher:
        # GUEST_ENV's PATH may not hold the emulator: find it in the caller's.
        launcher = (shutil.which(launcher[0]) or launcher[0], *launcher[1:])
        proc, hit = capped(trace_command(launcher, run.exe, run.argv), run, timeout, stdout=subprocess.DEVNULL)
        try:
            proc.stdin.write(run.stdin)
            proc.stdin.close()
        except BrokenPipeError:
            pass
        # qemu-user gives each guest thread its own CPU in the log; the main thread's is 0.
        every, main = Counter(b"Trace "), Counter(b"Trace 0: ")
        try:
            while chunk := proc.stderr.read(1 << 22):
                every.feed(chunk)
                main.feed(chunk)
            proc.wait()
        finally:
            proc.timer.cancel()
        if hit.is_set():
            raise NonTerminating(f"{run.exe} {' '.join(run.argv)} ran past {timeout} s")
        if every.total != main.total:
            raise Refused(f"threaded: not a judge ({run.exe} {' '.join(run.argv)} ran a second thread)")
        return every.total or None
    if threaded_natively(run, timeout):
        raise Refused(f"threaded: not a judge ({run.exe} {' '.join(run.argv)} started a thread)")
    proc, hit = capped(
        [*NO_ASLR, "perf", "stat", "-x,", "-e", "instructions:u", "--", str(run.exe), *run.argv], run, timeout,
        stdout=subprocess.DEVNULL,
    )
    try:
        _, err = proc.communicate(run.stdin)
    finally:
        proc.timer.cancel()
    if hit.is_set():
        raise NonTerminating(f"{run.exe} {' '.join(run.argv)} ran past {timeout} s")
    return retired(err.decode(errors="replace"))


def same_setup(a: Run, b: Run) -> None:
    """Refuse a pair whose sides start differently: only the binaries may differ."""
    if Path(a.cwd).resolve() != Path(b.cwd).resolve():
        raise Refused(f"the sides run from different directories: {a.cwd} and {b.cwd}")
    if len(str(a.exe)) != len(str(b.exe)):
        raise Refused(f"exe paths of different lengths: {a.exe} and {b.exe}")
    if a.argv != b.argv or a.stdin != b.stdin:
        raise Refused("the sides are given different arguments or input")
    if conditions(a.exe) != conditions(b.exe):
        raise Refused(f"the sides run on different clocks: {conditions(a.exe)} and {conditions(b.exe)}")


def object_once(cc: list[str], src: Path, out: Path) -> Path:
    """`src` compiled once by `cc` into `out`; both sides of a pair link this one object."""
    if not out.exists():
        tmp = out.with_suffix(f".{os.getpid()}.o")
        subprocess.run([*cc, "-O2", "-c", str(src), "-o", str(tmp)], check=True)
        tmp.replace(out)
    return out


def detclock_object(cc: list[str], out: Path) -> Path:
    return object_once(cc, DETCLOCK_SRC, out)


def detclock_link_args(obj: Path) -> list[str]:
    return [str(obj), *(f"-Wl,--wrap={name}" for name in DETCLOCK_WRAPS)]


def unwrapped_time_sources(objects) -> set[str]:
    """The time sources `objects` call that the fixed clock does not cover."""
    undefined = subprocess.run(["nm", "-u", *map(str, objects)], capture_output=True, text=True).stdout
    return {line.split()[-1] for line in undefined.splitlines() if line.strip() and not line.endswith(":")} & TIME_SOURCES


# The symbols the shims of #11152 (771e6ed4b4) carried before the marker strings: builds linked then still count.
OLD_SHIM_SYMBOLS = {"detclock": "llrm_detclock_step_ns", "qbsimclock": "simulated_clock"}


def carries(exe, shim: str) -> bool:
    """Whether `exe` links `shim` (detclock, qbsimclock): its marker string is in the image. Not a symbol name: strip
    and LTO drop or rename those, and the image would read as on the real clock."""
    if f"llrm-clock-marker:{shim}".encode() in Path(exe).read_bytes():
        return True
    symbols = subprocess.run(["nm", str(exe)], capture_output=True, text=True).stdout
    return any(line.endswith(f" {OLD_SHIM_SYMBOLS[shim]}") for line in symbols.splitlines())


def detclock_linked(exe) -> bool:
    return carries(exe, "detclock")


def conditions(exe) -> str:
    """The setup an A/B line states: `CONDITIONS`, the clock the sides ran on, and whether QB ran on its simulated
    clock (`qbsimclock.c`)."""
    clock = "fixed clock (detclock)" if detclock_linked(exe) else "real clock"
    simulated = ", QB simulated clock (qbsimclock)" if carries(exe, "qbsimclock") else ""
    return f"{CONDITIONS}, {clock}{simulated}"


ACCEPT_REAL_CLOCK = "--accept-real-clock-noise"


def require_fixed_clock(exes, accept: bool = False) -> None:
    """Refuse a guest count of an exe that reads the real clock: its tz and tick code moves run to run, so an A/B
    line printed 'real clock' and still claimed +0.10% for a change of 0.001% of the app's code. `accept` is the
    opt-out, spelled ACCEPT_REAL_CLOCK on the command line."""
    if accept:
        return
    real = [str(exe) for exe in exes if not detclock_linked(exe)]
    if real:
        raise Refused(
            f"real clock: not a judge ({', '.join(real)} link no fixed clock): build with `qbclock.py build --detclock`, "
            f"or pass {ACCEPT_REAL_CLOCK} to count anyway"
        )


def count_pair(launcher: tuple[str, ...], a: Run, b: Run, timeout: int | None = None) -> tuple[int | None, int | None]:
    same_setup(a, b)
    return count(launcher, a, timeout), count(launcher, b, timeout)


def count_set(launcher: tuple[str, ...], runs: list[Run], timeout: int | None = None) -> list[int | None]:
    """Each run counted once, after `same_setup` has held every one of them against the first: a set of sides that
    start alike. A pair counts its A twice or more; a set stages A twice (at its own path and at a copy, the A/A that
    is the noise) and every other side once."""
    for other in runs[1:]:
        same_setup(runs[0], other)
    return [count(launcher, run, timeout) for run in runs]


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
