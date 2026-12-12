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


# A clock that runs at a different rate on each run, as the real one does, but by a rate the test sets: each read
# advances it by the nanoseconds in `clockstep` (in the run's directory). Its timer never fires.
STEPPED_CLOCK = r"""
#include <stdio.h>
#include <sys/time.h>
#include <time.h>
static long long now, step;
int __wrap_clock_gettime(clockid_t clock, struct timespec *ts) {
    (void)clock;
    if (!step) { FILE *f = fopen("clockstep", "r"); if (!f || fscanf(f, "%lld", &step) != 1) step = 1; if (f) fclose(f); }
    now += step;
    ts->tv_sec = now / 1000000000; ts->tv_nsec = now % 1000000000;
    return 0;
}
int __wrap_setitimer(int which, const struct itimerval *set, struct itimerval *old) { (void)which; (void)set; (void)old; return 0; }
"""


def poller_pair(tmp_path, cc, clock):
    """An A/A of the clock poller, linked on the "fixed" clock, the "stepped" one or the "real" one."""
    if not shutil.which(cc[0]):
        pytest.skip(f"no {cc[0]}")
    tmp_path.mkdir(exist_ok=True)
    (tmp_path / "poll.c").write_text(CLOCK_POLLER)
    (tmp_path / "stepped.c").write_text(STEPPED_CLOCK)
    link = {
        "fixed": lambda: execcount.detclock_link_args(execcount.detclock_object(cc, tmp_path / "detclock.o")),
        "stepped": lambda: ["stepped.c", "-Wl,--wrap=clock_gettime", "-Wl,--wrap=setitimer"],
        "real": lambda: [],
    }[clock]()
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
def counts_as_the_clock_changes(launcher, a, b):
    """`a` with the clock at 1 ms a read, then `b` at 2 ms: two runs whose wall clocks moved differently."""
    execcount.same_setup(a, b)
    (a.cwd / "clockstep").write_text("1000000")
    first = execcount.count(launcher, a)
    (b.cwd / "clockstep").write_text("2000000")
    return first, execcount.count(launcher, b)


@pytest.mark.parametrize(
    "launcher, cc",
    [((), ["cc"]), (("qemu-aarch64",), ["aarch64-linux-gnu-gcc", "-static"])],
    ids=["perf", "qemu"],
)
def test_a_clock_polling_a_a_pair_reads_equal_on_the_fixed_clock(tmp_path, launcher, cc):
    """QB's clock polls and SIGALRM tick spread an A/A of one m68k binary by 0.12%. On the fixed clock (1 ms a read)
    the poller polls 19 times and ticks 4 times a run, and both runs count the same however the clock outside moves.
    On a clock that moves differently between runs (the stepped one: 19 polls, then 9) they differ. The real clock
    made that half flaky: under load both runs could poll alike."""
    if not shutil.which(launcher[0] if launcher else "perf"):
        pytest.skip("no counter")
    fixed = poller_pair(tmp_path / "fixed", cc, "fixed")
    assert poller_output(launcher, fixed[0]) == "polls 19 ticks 4\n"
    a, b = counts_as_the_clock_changes(launcher, *fixed)
    assert a is not None and abs(a - b) <= 4  # glibc's malloc init reads getrandom, which no link can wrap
    stepped = poller_pair(tmp_path / "stepped", cc, "stepped")
    (stepped[0].cwd / "clockstep").write_text("2000000")
    assert poller_output(launcher, stepped[0]) == "polls 9 ticks 0\n"
    a, b = counts_as_the_clock_changes(launcher, *stepped)
    assert abs(a - b) > 100


def test_a_pair_on_two_clocks_is_refused(tmp_path):
    if not shutil.which("cc"):
        pytest.skip("no cc")
    fixed, real = poller_pair(tmp_path / "f", ["cc"], "fixed")[0], poller_pair(tmp_path / "r", ["cc"], "real")[0]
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


def test_a_set_with_an_exe_path_of_another_length_is_refused(tmp_path):
    """The set form counts each side once, so its guard is the pair's, held against every side."""
    for name in ("x0", "x1", "x22"):
        (tmp_path / name).write_bytes(b"")
    runs = [Run(tmp_path / "x0", (), tmp_path), Run(tmp_path / "x1", (), tmp_path), Run(tmp_path / "x22", (), tmp_path)]
    with pytest.raises(Refused):
        execcount.count_set((), runs)


def test_a_set_run_from_two_directories_is_refused(tmp_path):
    (tmp_path / "a").mkdir()
    for name in ("x0", "x1", "x2"):
        (tmp_path / name).write_bytes(b"")
    runs = [Run(tmp_path / "x0", (), tmp_path), Run(tmp_path / "x1", (), tmp_path), Run(tmp_path / "x2", (), tmp_path / "a")]
    with pytest.raises(Refused):
        execcount.count_set((), runs)


def test_the_set_and_pair_forms_count_a_b_and_the_spread_alike(tmp_path):
    """A, B and the A/A of the pair form (A counted three times) and of the set form (once each) agree on the fixed clock."""
    if not shutil.which("perf") or not shutil.which("cc"):
        pytest.skip("no counter")
    fixed = poller_pair(tmp_path / "fixed", ["cc"], "fixed")
    other = poller_pair(tmp_path / "other", ["cc"], "fixed")
    a, b, again = execcount.staged([fixed[0].exe, other[0].exe, fixed[0].exe], tmp_path / "s3")
    runs = [Run(one, (), tmp_path) for one in (a, b, again)]
    first, second = execcount.count_pair((), runs[0], runs[1])
    spread = execcount.count_pair((), runs[0], runs[2])[1]
    counted = execcount.count_set((), runs)
    assert all(abs(x - y) <= 4 for x, y in zip(counted, (first, second, spread)))


def test_a_run_that_never_exits_is_killed_at_the_cap_and_reported(tmp_path):
    """`proc.wait(timeout=)` ran after the loop that reads the guest's stream to its end: a guest that never exits (55_life.bas
    with its .in, 64_nicomachus.bas) froze a counter for 1.5 h. The cap kills the child's own group and says non-terminating."""
    import time

    spin = tmp_path / "spin"
    spin.write_text("#!/bin/sh\nwhile :; do :; done\n")
    spin.chmod(0o755)
    fake = tmp_path / "qemu"
    fake.write_text('#!/bin/sh\nwhile :; do sleep 1; done\n')
    fake.chmod(0o755)
    for launcher in ((), (str(fake),)):
        start = time.monotonic()
        with pytest.raises(execcount.NonTerminating):
            execcount.count(launcher, Run(spin, (), tmp_path), timeout=3)
        assert time.monotonic() - start < 15
