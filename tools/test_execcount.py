import shutil
import subprocess
from pathlib import Path

import pytest

import execcount
from execcount import Refused, Run


def test_a_pair_run_from_two_directories_is_refused(tmp_path):
    """QB arm64 -O2 read +0.3% on every program when each side ran in its own build directory."""
    (tmp_path / "a").mkdir()
    (tmp_path / "b").mkdir()
    with pytest.raises(Refused):
        execcount.same_setup(Run(Path("x0"), (), tmp_path / "a"), Run(Path("x1"), (), tmp_path / "b"))


def test_a_pair_with_exe_paths_of_different_lengths_is_refused(tmp_path):
    """One binary counted 193,679 as base.exe and 193,842 as b.exe: argv[0] sits on the stack."""
    with pytest.raises(Refused):
        execcount.same_setup(Run(Path("base.exe"), (), tmp_path), Run(Path("b.exe"), (), tmp_path))


def test_staged_copies_share_a_directory_and_a_path_length(tmp_path):
    exes = []
    for name in ("ours", "clang"):
        exe = tmp_path / name
        exe.write_bytes(name.encode())
        exes.append(exe)
    a, b = execcount.staged(exes, tmp_path / "s")
    execcount.same_setup(Run(a, (), tmp_path), Run(b, (), tmp_path))
    assert a.read_bytes() == b"ours" and b.read_bytes() == b"clang"



# Polls the clock for 20 ms with a 5 ms SIGALRM tick armed, as the QB runtime's evnt_poll and ptick do.
CLOCK_POLLER = r"""
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#include <time.h>
static volatile int ticks;
static void tick(int sig) { (void)sig; ticks++; }
static long long ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000LL + t.tv_nsec / 1000000; }
int main(void) {
    signal(SIGALRM, tick);
    struct itimerval every = {{0, 5000}, {0, 5000}};
    setitimer(ITIMER_REAL, &every, 0);
    long polls = 0;
    for (long long end = ms() + 20; ms() < end;) polls++;
    printf("polls %ld ticks %d\n", polls, ticks);
    return 0;
}
"""


def poller_pair(tmp_path, cc, detclock):
    """An A/A of the clock poller, linked on the fixed clock or not."""
    if not shutil.which(cc[0]):
        pytest.skip(f"no {cc[0]}")
    tmp_path.mkdir(exist_ok=True)
    (tmp_path / "poll.c").write_text(CLOCK_POLLER)
    link = execcount.detclock_link_args(execcount.detclock_object(cc, tmp_path / "detclock.o")) if detclock else []
    subprocess.run([*cc, "-O1", "poll.c", *link, "-o", "poll"], cwd=tmp_path, check=True)
    a, b = execcount.staged([tmp_path / "poll", tmp_path / "poll"], tmp_path / "s")
    return Run(a, (), tmp_path), Run(b, (), tmp_path)


def poller_output(launcher, run):
    return subprocess.run([*launcher, str(run.exe)], cwd=run.cwd, capture_output=True, text=True).stdout


@pytest.mark.parametrize(
    "launcher, cc",
    [((), ["cc"]), (("qemu-aarch64",), ["aarch64-linux-gnu-gcc", "-static"])],
    ids=["perf", "qemu"],
)
def test_a_clock_polling_a_a_pair_reads_equal_on_the_fixed_clock(tmp_path, launcher, cc):
    """QB's clock polls and SIGALRM tick spread an A/A of one m68k binary by 0.12%. On the fixed clock (1 ms a read)
    the poller still polls 19 times and ticks 4 times a run, and both runs count the same; on the real one they differ."""
    if not shutil.which(launcher[0] if launcher else "perf"):
        pytest.skip("no counter")
    fixed = poller_pair(tmp_path / "fixed", cc, True)
    assert poller_output(launcher, fixed[0]) == "polls 19 ticks 4\n"
    a, b = execcount.count_pair(launcher, *fixed)
    assert a is not None and abs(a - b) <= 4  # glibc's malloc init reads getrandom, which no link can wrap
    real = poller_pair(tmp_path / "real", cc, False)
    a, b = execcount.count_pair(launcher, *real)
    assert abs(a - b) > 100


def test_a_pair_on_two_clocks_is_refused(tmp_path):
    if not shutil.which("cc"):
        pytest.skip("no cc")
    fixed, real = poller_pair(tmp_path / "f", ["cc"], True)[0], poller_pair(tmp_path / "r", ["cc"], False)[0]
    a, b = execcount.staged([fixed.exe, real.exe], tmp_path / "s")
    with pytest.raises(Refused):
        execcount.same_setup(Run(a, (), tmp_path), Run(b, (), tmp_path))


def test_a_time_source_the_fixed_clock_does_not_cover_is_named(tmp_path):
    """A program on the fixed clock that also called gettimeofday would count as fixed and still move run to run."""
    if not shutil.which("cc"):
        pytest.skip("no cc")
    (tmp_path / "a.c").write_text("#include <sys/time.h>\n#include <time.h>\nlong f(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_nsec; }\n")
    (tmp_path / "b.c").write_text("#include <sys/time.h>\nlong g(void) { struct timeval t; gettimeofday(&t, 0); return t.tv_usec; }\n")
    for name in ("a", "b"):
        subprocess.run(["cc", "-c", f"{name}.c"], cwd=tmp_path, check=True)
    assert execcount.unwrapped_time_sources([tmp_path / "a.o"]) == set()
    assert execcount.unwrapped_time_sources([tmp_path / "a.o", tmp_path / "b.o"]) == {"gettimeofday"}


# The main thread does fixed work and exits; a second thread spins for as long as the scheduler lets it.
BUSY_SECOND_THREAD = """
#include <pthread.h>
static volatile long sink;
static void *spin(void *a) { for (;;) sink++; return a; }
int main(void) { pthread_t t; pthread_create(&t, 0, spin, 0); for (long i = 0; i < 100000; i++) sink += i; return 0; }
"""


@pytest.mark.parametrize(
    "launcher, cc",
    [((), ["cc"]), (("qemu-aarch64",), ["aarch64-linux-gnu-gcc", "-static"])],
    ids=["perf", "qemu"],
)
def test_a_run_that_starts_a_thread_is_refused(tmp_path, launcher, cc):
    """QB's music tick thread races the main thread: song.bas spread 0.5% run to run, and one lucky pair read 0."""
    tool = launcher[0] if launcher else "strace"
    if not shutil.which(tool) or not shutil.which(cc[0]):
        pytest.skip(f"no {tool} or {cc[0]}")
    (tmp_path / "busy.c").write_text(BUSY_SECOND_THREAD)
    subprocess.run([*cc, "-O1", "-pthread", "busy.c", "-o", "busy"], cwd=tmp_path, check=True)
    with pytest.raises(Refused, match="threaded"):
        execcount.count(launcher, Run(tmp_path / "busy", (), tmp_path))
