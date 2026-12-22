"""The clock bars were built with their own flag list, at m32 against gcc's i686 and clang's pentium4 (cmov, SSE2) while ours is an i486,
and a module llrm-cc refused was compiled by gcc, so 'ours' read as gcc's code. Every column carries external_flags' set; a refusal fails."""

import os
import shutil
import subprocess
import sys
import time

import pytest

HERE = os.path.dirname(__file__)
QBCC = os.path.join(HERE, "qbcc")
REAL_GCC = shutil.which("gcc")


def rig(tmp_path, refuse=False):
    dist, pin, bindir, log = tmp_path / "dist", tmp_path / "pin", tmp_path / "bin", tmp_path / "log"
    for one in (dist, pin, bindir):
        one.mkdir()
    spy = f'#!/bin/sh\ncase " $* " in *" -c "*) echo "$0 $*" >> {log};; esac\nexit 0\n'
    (bindir / "gcc-15").write_text(f'#!/bin/sh\ncase " $* " in *" -c "*) echo "$0 $*" >> {log};; esac\ncase "$1" in -dumpversion) exec {REAL_GCC} "$@";; esac\nexit 0\n')
    (pin / "clang").write_text(spy)
    (dist / "llrm-cc").write_text(spy.replace("exit 0", "echo refused >&2; exit 1") if refuse else spy)
    for one in (bindir / "gcc-15", pin / "clang", dist / "llrm-cc"):
        one.chmod(0o755)
    env = dict(os.environ, QBDIST=str(dist), PIN_BIN=str(pin), PATH=f"{bindir}:" + os.environ["PATH"])
    return env, log


def compile_line(env, arch, variant):
    env = dict(env, QBA=arch, QBV=variant, QBL="Os")
    return subprocess.run([QBCC, "-std=c23", "-O2", "-g", "-Wall", "-c", "x.c", "-o", "x.o"], env=env, capture_output=True, text=True)


def test_every_column_carries_the_shared_flags(tmp_path):
    env, log = rig(tmp_path)
    want = {
        "m64": ["-fomit-frame-pointer", "-fno-stack-protector", "-fcf-protection=none", "-fno-stack-clash-protection", "-fPIE"],
        "m32": ["-fomit-frame-pointer", "-fno-stack-protector", "-fcf-protection=none", "-fno-pic", "-fno-pie", "-march=i486"],
    }
    for arch, flags in want.items():
        log.write_text("")
        for variant in ("gcc", "clang", "ours"):
            assert compile_line(env, arch, variant).returncode == 0
        lines = log.read_text().splitlines()
        assert len(lines) == 3, lines
        for line in lines:
            for flag in flags:
                assert flag in line.split(), f"{arch}: {flag} missing in {line}"


def test_a_refused_module_fails_and_is_not_compiled_by_gcc(tmp_path):
    env, log = rig(tmp_path, refuse=True)
    run = compile_line(env, "m64", "ours")
    assert run.returncode != 0 and "refused" in run.stderr, run.stderr
    assert "bin/gcc-15" not in log.read_text(), "gcc compiled the refused module"


def test_gcc_at_m32_takes_fast_excess_precision(tmp_path):
    """A QB module's constexpr doubles do not compile for gcc -m32 under x87 excess precision (the gcc column built nothing)."""
    env, log = rig(tmp_path)
    assert compile_line(env, "m32", "gcc").returncode == 0
    assert "-fexcess-precision=fast" in log.read_text().split()


def test_the_gcc_bar_is_gcc_15_not_the_distro_gcc(tmp_path):
    """`gcc` is the distro's 13.4 here: it left hot helpers out of line and read 2.6x the cycles of ours at m32 Os (arrays.bas)."""
    env, log = rig(tmp_path)
    (tmp_path / "bin/gcc").write_text(f'#!/bin/sh\necho "$0 distro" >> {log}\n')
    (tmp_path / "bin/gcc").chmod(0o755)
    assert compile_line(env, "m64", "gcc").returncode == 0
    assert "bin/gcc-15" in log.read_text() and "distro" not in log.read_text()


def test_the_level_under_test_replaces_the_perf_builds_own(tmp_path):
    """build/hostperf appends -O2 and -g to every compile: a column built at -O2 whatever level was asked."""
    env, log = rig(tmp_path)
    for variant in ("gcc", "clang", "ours"):
        assert compile_line(env, "m64", variant).returncode == 0
    for line in log.read_text().splitlines():
        words = line.split()
        assert "-Os" in words and "-O2" not in words and "-g" not in words, line


def test_arm64_columns_use_the_arm64_compilers_flags_and_link_static(tmp_path):
    """arm64 columns: aarch64 gcc, clang with its own headers and the cross glibc last, no x86 words, PAC/BTI off; the link is static (qemu-user needs no guest sysroot)."""
    env, log = rig(tmp_path)
    shutil.copy(tmp_path / "bin" / "gcc-15", tmp_path / "bin" / "aarch64-linux-gnu-gcc-15")
    env["LLRM_ARM64_SYSROOT"] = "/sys/root"
    for variant in ("gcc", "clang", "ours"):
        assert compile_line(env, "arm64", variant).returncode == 0
    gcc, clang, ours = (log.read_text().splitlines()[i].split() for i in (0, 1, 2))
    assert "aarch64-linux-gnu-gcc-15" in gcc[0] and "gcc-15" in gcc[0]
    for words in (gcc, clang, ours):
        assert "-mbranch-protection=none" in words and "-fPIE" in words, words
        assert not {"-m64", "-m32", "-fcf-protection=none", "-march=i486"} & set(words), words
    assert "--target=aarch64-linux-gnu" in clang and "-nostdinc" in clang and clang[clang.index("-idirafter") + 1] == "/sys/root/usr/aarch64-linux-gnu/include"
    every = tmp_path / "every"
    (tmp_path / "bin" / "aarch64-linux-gnu-gcc-15").write_text(f'#!/bin/sh\necho "$0 $*" >> {every}\nexit 0\n')
    link = subprocess.run([QBCC, "a.o", "-lm", "-o", "basic"], env=dict(env, QBA="arm64", QBV="gcc", QBL="Os"), capture_output=True, text=True)
    assert link.returncode == 0 and "-static" in every.read_text().split(), link.stderr


def test_the_guest_instruction_count_is_one_per_translation_block(tmp_path):
    """count() reads qemu's one-instruction-per-block `Trace 0:` lines from its log (stderr), not the program's output: a stub qemu logs 3."""
    (tmp_path / "qemu-aarch64").write_text('#!/bin/sh\nprintf "Trace 0: a\\nTrace 0: b\\nTrace 0: c\\n" >&2; echo "Trace 0: output"\n')
    (tmp_path / "qemu-aarch64").chmod(0o755)
    env = dict(os.environ, PATH=f"{tmp_path}:" + os.environ["PATH"])
    out = subprocess.run(["python3", os.path.join(HERE, "qbclock.py"), "count", "exe", "prog.bas", "--accept-real-clock-noise"], env=env, capture_output=True, text=True)
    assert out.stdout.strip() == "3", out


def test_the_table_runner_sets_the_linked_columns_itself(tmp_path):
    """qbbars.py read the linked columns from the environment and nothing set them: every table had them empty. `qbclock.py table` names the images `build` made and the link target."""
    import qbclock

    env = qbclock.table_env("m32", str(tmp_path), "/o/m32-Os", {})
    assert env["QB_LINKED_IMAGES"] == "ours=/o/m32-Os-ours/build/hostperf/basic,gcc=/o/m32-Os-gcc/build/hostperf/basic,clang=/o/m32-Os-clang/build/hostperf/basic"
    assert env["QB_LINK_TARGET"] == "build/hostperf/basic" and env["QB_TREE"] == str(tmp_path)
    assert "clang" not in qbclock.table_env("m68k-68020", str(tmp_path), "/o/p", {})["QB_LINKED_IMAGES"]


def test_a_read_only_tree_is_copied_writable(tmp_path):
    """The real-input run of `table` on the handoff QB tree: copytree kept 0555 and `make.log` was refused (PermissionError), so no image was built and every linked size read 0."""
    import qbclock

    src, out = tmp_path / "src", tmp_path / "out"
    (src / "sub").mkdir(parents=True)
    (src / "sub/a.c").write_text("int a;")
    (src / "sub/a.c").chmod(0o444)
    for folder in (src / "sub", src):
        folder.chmod(0o555)
    try:
        qbclock.copy_tree(str(src), str(out))
        (out / "make.log").write_text("ok")
        (out / "sub/b.o").write_text("ok")
        (out / "sub/a.c").write_text("edited")
    finally:
        for folder in (src, src / "sub"):
            folder.chmod(0o755)


def test_a_read_only_leftover_copy_is_replaced_by_the_next_run(tmp_path):
    """The rerun after the PermissionError: the first run's copy was 0555, `rmtree(ignore_errors)` left it, and the new copy landed on top of the old one."""
    import qbclock

    src, out = tmp_path / "src", tmp_path / "out"
    src.mkdir()
    (src / "a.c").write_text("new")
    (out / "old").mkdir(parents=True)
    (out / "old/stale.o").write_text("stale")
    for folder in (out / "old", out):
        folder.chmod(0o555)
    qbclock.copy_tree(str(src), str(out))
    assert sorted(p.name for p in out.iterdir()) == ["a.c"] and (out / "a.c").read_text() == "new"


def test_the_m64_os_table_asks_for_the_trial_cost_line_and_no_other_table_does(tmp_path):
    """COMBINER-OS-TRIAL's bar was enforced by no tier: only the m64 -Os table carries it (comp.c and the aggregate, +1.0%)."""
    import qbclock

    assert qbclock.table_env("m64", str(tmp_path), "/o/p", {}, "Os")["QB_TRIAL_COST"] == "1"
    assert "QB_TRIAL_COST" not in qbclock.table_env("m64", str(tmp_path), "/o/p", {}, "O2")
    assert "QB_TRIAL_COST" not in qbclock.table_env("m32", str(tmp_path), "/o/p", {}, "Os")


def test_two_modes_of_one_program_print_bimodal_not_a_ratio_of_the_mean():
    """strings.bas at Os ran 86-92M cycles in one layout and 121.5M in the other (a 2x spread by run layout): two worst cells read mode luck as a loss. Ten runs of each mode print bimodal."""
    import qbclock

    modes = [86e6] * 10 + [122e6] * 10
    cell = qbclock.cycle_cell(modes)
    assert cell["bimodal"] and cell["min"] == 86e6 and cell["median"] == 104e6 and "bimodal" in qbclock.cell_text(cell)
    assert not qbclock.cycle_cell([100e6 + n * 1e5 for n in range(20)])["bimodal"]


def test_a_program_with_fewer_than_twenty_runs_prints_no_per_program_ratio():
    import qbclock

    text = qbclock.ratio_text("strings.bas", [90e6] * 3, [80e6] * 3)
    assert "no per-program ratio" in text and "3 runs" in text and "1." not in text
    assert "1.125" in qbclock.ratio_text("strings.bas", [90e6] * 20, [80e6] * 20)


def test_the_geomean_uses_the_mins_and_skips_programs_with_too_few_runs():
    import qbclock

    rows = {"a.bas": ([100.0] * 10 + [300.0] * 10, [200.0] * 20), "b.bas": ([400.0] * 3, [100.0] * 3), "c.bas": ([100.0] * 20, [100.0] * 20)}
    value, used = qbclock.geomean_of_mins(rows)
    assert used == 2 and abs(value - 0.5**0.5) < 1e-9


def test_two_modes_from_a_busy_smt_sibling_report_the_quiet_mode_for_both_sides():
    """A QB bench program at m64 O3 ran 121M cycles with the sibling idle and 290M with a job on it, at the same 143M instructions: the median ratio of equal code read 2.4."""
    import qbclock

    ours, other = [121e6] * 8 + [290e6] * 12, [121e6] * 12 + [290e6] * 8
    assert "cycles ours/other 1.000" in qbclock.ratio_text("bench.bas", ours, other)
    assert "instructions 1.000" in qbclock.ratio_text("bench.bas", ours, other, ([143e6] * 20, [143e6] * 20))
    assert qbclock.geomean_of_mins({"bench.bas": (ours, other)}) == (1.0, 1)


def stat(busy, window=100):
    """A /proc/stat whose cpus ran `busy[cpu]` of `window` jiffies (user); window 0 is the snapshot before."""
    return "cpu  0 0 0 0 0 0 0 0\n" + "".join(f"cpu{cpu} {busy.get(cpu, 0)} 0 0 {window - busy.get(cpu, 0)} 0 0 0 0\n" for cpu in range(32))


def test_a_core_whose_smt_sibling_is_busy_is_never_timed_on():
    """A QB bench program at m64 O3 went from 121M to 383M on every run with a spin loop on the sibling: the sibling must be quiet before each round."""
    import qbclock

    siblings = {cpu: [cpu ^ 16] for cpu in range(32)}
    snapshots = iter([stat({}, 0), stat({16: 100})])
    assert qbclock.quiet_core([0, 1], siblings, lambda: next(snapshots), lambda _: None) == 1
    snapshots = iter([stat({}, 0), stat({16: 100, 17: 100})])
    assert qbclock.quiet_core([0, 1], siblings, lambda: next(snapshots), lambda _: None) is None


def test_the_sides_alternate_on_one_quiet_core_and_no_quiet_core_refuses(tmp_path):
    """A side timed in its own block of runs can own every noisy round; each round runs every side once on the core just checked."""
    import pytest
    import qbclock

    topo = ([0, 1], {cpu: [cpu ^ 16] for cpu in range(32)})
    calls = []
    got = qbclock.measure({"ours": "a", "gcc": "b"}, "p.bas", tmp_path, runs=2, topo=topo, stat=iter([stat({}, 0), stat({16: 100})] + [stat({}, 0), stat({})] * 3).__next__, wait=lambda _: None, once=lambda exe, prog, cwd, cpu: calls.append((exe, cpu)) or (1.0, 2.0))
    assert calls == [("a", 1), ("b", 1), ("a", 0), ("b", 0)] and got == {"ours": ([1.0, 1.0], [2.0, 2.0]), "gcc": ([1.0, 1.0], [2.0, 2.0])}
    snapshots = iter([stat({}, 0), stat({16: 100, 17: 100})] * qbclock.PATIENCE)
    with pytest.raises(SystemExit, match="quiet SMT sibling"):
        qbclock.measure({"ours": "a"}, "p.bas", tmp_path, runs=1, topo=topo, stat=snapshots.__next__, wait=lambda _: None, once=lambda *_: calls.append("ran"))
    assert "ran" not in calls


def test_a_round_whose_sibling_turned_busy_while_it_ran_is_run_again(tmp_path):
    """The check before a round cannot see a job that starts during it: a round whose sibling turned busy is dropped and run again."""
    import qbclock

    topo = ([0], {0: [16]})
    windows = [stat({}, 0), stat({}), stat({}, 0), stat({16: 100}), stat({}, 0), stat({}), stat({}, 0), stat({})]
    cycles = iter([116e6, 82e6])
    got = qbclock.measure({"clang": "c"}, "strings.bas", tmp_path, runs=1, topo=topo, stat=iter(windows).__next__, wait=lambda _: None, once=lambda *_: (next(cycles), 284e6))
    assert got == {"clang": ([82e6], [284e6])}


def test_a_run_perf_read_nothing_from_refuses_instead_of_printing_zero_runs(tmp_path):
    """A relative OUT_PREFIX ran every binary from the scratch directory: perf read nothing and each program printed `0 runs`."""
    import pytest
    import qbclock

    topo = ([0], {0: [16]})
    with pytest.raises(SystemExit, match="perf read no cycles from m64-Os-ours/basic"):
        qbclock.measure({"ours": "m64-Os-ours/basic"}, "p.bas", tmp_path, runs=1, topo=topo, stat=iter([stat({}, 0), stat({})] * 2).__next__, wait=lambda _: None, once=lambda *_: None)


def test_a_relative_prefix_is_timed_by_its_absolute_paths(tmp_path, monkeypatch):
    import qbclock

    bench = tmp_path / "m64-Os-gcc" / "tools" / "bench"
    bench.mkdir(parents=True)
    (bench / "a.bas").write_text("")
    for variant in ("ours", "gcc", "clang"):
        (tmp_path / f"m64-Os-{variant}/build/hostperf").mkdir(parents=True)
        (tmp_path / f"m64-Os-{variant}/build/hostperf/basic").write_text(variant)
    seen = []
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(qbclock, "measure", lambda exes, prog, cwd: seen.append((exes, prog)) or {v: ([1.0] * 20, [1.0] * 20) for v in exes})
    monkeypatch.setattr(qbclock.qbdrivers, "lines", lambda *a: [])
    qbclock.bench(["m64-Os"])
    exes, prog = seen[0]
    assert all(os.path.isabs(one) for one in [*exes.values(), prog]) and prog == str(bench / "a.bas")


def test_the_instructions_bench_reports_ours_against_the_best_column_without_a_quiet_core(tmp_path, monkeypatch, capsys):
    """At load 28 every SMT pair had a busy thread: bench refused every m64 program, so the O1-O3 rows (judged by instructions:u) came from a scratch script."""
    import qbclock

    bench = tmp_path / "m64-O2-gcc" / "tools" / "bench"
    bench.mkdir(parents=True)
    for name in ("a.bas", "b.bas"):
        (bench / name).write_text("")
    for variant in ("ours", "gcc", "clang"):
        (tmp_path / f"m64-O2-{variant}/build/hostperf").mkdir(parents=True)
        (tmp_path / f"m64-O2-{variant}/build/hostperf/basic").write_text(variant)
    counts = {("ours", "a.bas"): 90.0, ("gcc", "a.bas"): 100.0, ("clang", "a.bas"): 120.0, ("ours", "b.bas"): 110.0, ("gcc", "b.bas"): 200.0, ("clang", "b.bas"): 100.0}
    monkeypatch.setattr(qbclock, "instructions_once", lambda exe, prog, cwd, launcher=(): counts[(open(exe).read(), os.path.basename(prog))], raising=False)
    monkeypatch.setattr(qbclock, "quiet_core", lambda *a, **k: pytest.fail("the instructions bench asked for a quiet core"))
    monkeypatch.chdir(tmp_path)
    assert qbclock.bench(["--instructions", "m64-O2"]) == 0
    out = capsys.readouterr().out
    assert "a.bas: instructions ours/best(gcc) 0.9000" in out and "b.bas: instructions ours/best(clang) 1.1000" in out
    assert f"GEOMEAN ours/best instructions {(0.9 * 1.1) ** 0.5:.4f} over 2 programs; worse 1 beyond the A/A noise, ties 0; worst b.bas 1.100" in out


def test_the_instructions_bench_runs_every_column_from_one_directory_under_one_path_length(tmp_path, monkeypatch):
    """Each column ran from its own `{prefix}-{ours,gcc,clang}` build path: argv[0] lengths differ, which moves a count."""
    import qbclock

    bench = tmp_path / "m64-O2-gcc" / "tools" / "bench"
    bench.mkdir(parents=True)
    (bench / "a.bas").write_text("")
    for variant in ("ours", "gcc", "clang"):
        (tmp_path / f"m64-O2-{variant}/build/hostperf").mkdir(parents=True)
        (tmp_path / f"m64-O2-{variant}/build/hostperf/basic").write_text(variant)
    seen = []
    monkeypatch.setattr(qbclock, "instructions_once", lambda exe, prog, cwd, launcher=(): seen.append(exe) or 1.0)
    monkeypatch.chdir(tmp_path)
    qbclock.bench(["--instructions", "m64-O2"])
    assert len({os.path.dirname(one) for one in seen}) == 1 and len({len(one) for one in seen}) == 1


def test_an_ab_line_states_its_noise_and_conditions():
    """A ratio inside the program's own A/A spread is a tie, and a line without its conditions is no judge."""
    import qbclock

    assert qbclock.ab_line(1000, 1001, 1002).startswith("1000 1001 1.00100 noise 0.00200 tie (one cwd,")
    assert " tie" not in qbclock.ab_line(1000, 1010, 1002)


def test_a_ratio_inside_its_aa_noise_is_a_tie_not_worse(tmp_path, monkeypatch, capsys):
    """The worse count took every ratio over 1: a program 1% over its best inside a 2% A/A spread counted as worse."""
    import qbclock

    bench = tmp_path / "m64-O2-gcc" / "tools" / "bench"
    bench.mkdir(parents=True)
    for name in ("a.bas", "b.bas"):
        (bench / name).write_text("")
    for variant in ("ours", "gcc"):
        (tmp_path / f"m64-O2-{variant}/build/hostperf").mkdir(parents=True)
        (tmp_path / f"m64-O2-{variant}/build/hostperf/basic").write_text(variant)
    counts = {("ours", "a.bas"): 101.0, ("again", "a.bas"): 99.0, ("gcc", "a.bas"): 100.0, ("ours", "b.bas"): 110.0, ("again", "b.bas"): 110.0, ("gcc", "b.bas"): 100.0}
    column = lambda exe: "again" if os.path.basename(exe) == "x2" else open(exe).read()
    monkeypatch.setattr(qbclock, "instructions_once", lambda exe, prog, cwd, launcher=(): counts[(column(exe), os.path.basename(prog))])
    monkeypatch.chdir(tmp_path)
    assert qbclock.bench(["--instructions", "m64-O2"]) == 0
    out = capsys.readouterr().out
    assert "a.bas: instructions ours/best(gcc) 1.0100 noise" in out and "a.bas" in out.split(" tie")[0]
    assert "worse 1 beyond the A/A noise, ties 1; worst b.bas 1.100" in out


def test_the_module_drivers_run_from_one_directory_under_one_path_length(tmp_path, monkeypatch):
    """qbdrivers links each column's driver as WORK/ours, WORK/gcc, WORK/clang: three path lengths, which move a count."""
    import qbclock

    work = tmp_path / "work"
    work.mkdir()
    for v in ("ours", "gcc", "clang"):
        (work / v).write_text(v)
    seen = []
    monkeypatch.setattr(qbclock, "measure", lambda exes, prog, cwd: seen.append(exes) or {v: ([1.0], [1.0]) for v in exes})
    monkeypatch.setattr(qbclock.qbdrivers, "lines", lambda prefix, variants, measure, ratio_text: [measure({v: str(work / v) for v in variants}, "in", str(work))] and [])
    monkeypatch.setattr(qbclock, "staged_columns", lambda prefix, variants, into: {v: str(work / v) for v in variants})
    monkeypatch.setattr(qbclock, "column_conditions", lambda exes: "")
    (tmp_path / "m-gcc/tools/bench").mkdir(parents=True)
    for v in ("ours", "clang"):
        (tmp_path / f"m-{v}").mkdir()
    qbclock.bench([str(tmp_path / "m")])
    paths = list(seen[-1].values())
    assert len({len(p) for p in paths}) == 1 and len({os.path.dirname(p) for p in paths}) == 1, paths
    assert [open(p).read() for p in paths] == ["ours", "gcc", "clang"]


# QB's music in small: realtime, a tick thread plays it beside the program; on the simulated clock
# (`qbrt_realtime(false)`, qbsimclock.c) the program's own polls do, one tick a beat.
SONG_LIKE = r"""
#include <pthread.h>
#include <stdbool.h>
#include <stdio.h>
#include <time.h>
static bool realtime = true;
static volatile int stop;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static long notes;
void qbrt_realtime(bool yes) { realtime = yes; }
static void *ticking(void *a) {
    while (!stop) {
        pthread_mutex_lock(&lock);
        notes++;
        pthread_mutex_unlock(&lock);
        struct timespec wait = {0, 1000000};
        nanosleep(&wait, 0);
    }
    return a;
}
int main(void) {
    pthread_t t;
    if (realtime) pthread_create(&t, 0, ticking, 0);
    long work = 0;
    for (int beat = 0; beat < 40; beat++) {
        for (int i = 0; i < 20000; i++) work += i ^ beat;
        if (pthread_mutex_trylock(&lock) == 0) {
            if (!realtime) notes++;
            work += notes;
            pthread_mutex_unlock(&lock);
        }
    }
    stop = 1;
    if (realtime) pthread_join(t, 0);
    printf("notes %ld\n", realtime ? -1 : notes);
    return (int)(work & 1);
}
"""


@pytest.mark.parametrize(
    "launcher, cc",
    [((), ["cc"]), (("qemu-aarch64",), ["aarch64-linux-gnu-gcc", "-static"])],
    ids=["perf", "qemu"],
)
def test_a_music_program_counts_the_same_every_run_on_the_simulated_clock(tmp_path, launcher, cc):
    """song.bas on detclock still spread 0.5%: the host tick thread played its music. Linked with qbsimclock.c the
    program plays its 40 notes from its own polls, one thread, and an A/A reads equal; realtime is refused."""
    import qbclock

    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    tool = launcher[0] if launcher else "strace"
    if not shutil.which(tool) or not shutil.which(cc[0]):
        pytest.skip(f"no {tool} or {cc[0]}")
    (tmp_path / "song.c").write_text(SONG_LIKE)
    simulated = execcount.object_once(cc, qbclock.SIMCLOCK_SRC, tmp_path / "qbsimclock.o")
    for name, extra in (("real", []), ("sim", [str(simulated)])):
        subprocess.run([*cc, "-O1", "-pthread", "song.c", *extra, "-o", name], cwd=tmp_path, check=True)
    out = subprocess.run([*launcher, str(tmp_path / "sim")], capture_output=True, text=True).stdout
    assert out == "notes 40\n"
    a, b = execcount.staged([tmp_path / "sim", tmp_path / "sim"], tmp_path / "s")
    first, second = execcount.count_pair(launcher, execcount.Run(a, (), tmp_path), execcount.Run(b, (), tmp_path))
    assert first is not None and abs(first - second) <= 4  # glibc's malloc init reads getrandom
    with pytest.raises(execcount.Refused, match="threaded"):
        execcount.count(launcher, execcount.Run(tmp_path / "real", (), tmp_path))


def test_a_count_on_the_simulated_clock_says_so(tmp_path):
    """count-ab lines named the fixed clock only: a song.bas line on the simulated clock misstated its conditions,
    and a pair with the shim on one side only was not refused."""
    import qbclock

    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    if not shutil.which("cc"):
        pytest.skip("no cc")
    (tmp_path / "p.c").write_text("#include <stdbool.h>\nvoid qbrt_realtime(bool yes) { (void)yes; }\nint main(void) { return 0; }\n")
    simulated = execcount.object_once(["cc"], qbclock.SIMCLOCK_SRC, tmp_path / "qbsimclock.o")
    subprocess.run(["cc", "p.c", str(simulated), "-o", "sim"], cwd=tmp_path, check=True)
    subprocess.run(["cc", "p.c", "-o", "real"], cwd=tmp_path, check=True)
    assert "QB simulated clock" in execcount.conditions(tmp_path / "sim")
    assert "QB simulated clock" not in execcount.conditions(tmp_path / "real")
    a, b = execcount.staged([tmp_path / "sim", tmp_path / "real"], tmp_path / "s")
    with pytest.raises(execcount.Refused):
        execcount.same_setup(execcount.Run(a, (), tmp_path), execcount.Run(b, (), tmp_path))


def test_a_stripped_build_still_reads_as_on_both_clocks(tmp_path):
    """The clocks were found by symbol name (`simulated_clock`, a static): a stripped image read as on the real clock."""
    import qbclock

    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    if not shutil.which("cc") or not shutil.which("strip"):
        pytest.skip("no cc or strip")
    (tmp_path / "p.c").write_text("#include <stdbool.h>\n#include <time.h>\nvoid qbrt_realtime(bool yes) { (void)yes; }\nint main(void) { struct timespec t; return clock_gettime(CLOCK_MONOTONIC, &t); }\n")
    simulated = execcount.object_once(["cc"], qbclock.SIMCLOCK_SRC, tmp_path / "qbsimclock.o")
    fixed = execcount.detclock_link_args(execcount.detclock_object(["cc"], tmp_path / "detclock.o"))
    subprocess.run(["cc", "p.c", str(simulated), *fixed, "-o", "both"], cwd=tmp_path, check=True)
    subprocess.run(["strip", "both"], cwd=tmp_path, check=True)
    said = execcount.conditions(tmp_path / "both")
    assert "fixed clock (detclock)" in said and "QB simulated clock" in said, said


def test_a_build_linked_with_the_first_shims_still_reads_as_on_both_clocks(tmp_path):
    """The marker strings replaced #11152's marker symbols: builds linked under #11152 would read as on the real clock
    and need a second relink."""
    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    if not shutil.which("cc"):
        pytest.skip("no cc")
    (tmp_path / "old.c").write_text(
        "const int llrm_detclock_step_ns = 1000000;\n"
        "__attribute__((constructor, used)) static void simulated_clock(void) {}\n"
        "int main(void) { return 0; }\n"
    )
    subprocess.run(["cc", "old.c", "-o", "old"], cwd=tmp_path, check=True)
    said = execcount.conditions(tmp_path / "old")
    assert "fixed clock (detclock)" in said and "QB simulated clock" in said, said


def test_a_set_line_names_its_form_and_old_lines_say_pair():
    """The line of the set form: `set (A×2, B, C)`; the pair form's reads `pair`."""
    import qbclock

    line = qbclock.set_line(1000, [1001, 1100], 1002)
    assert line.startswith("1000 1001 1100 1.00100 tie 1.10000 noise 0.00200 (one cwd,"), line
    assert line.endswith("set (A×2, B, C)"), line
    assert qbclock.ab_line(1000, 1001, 1002).endswith(") pair")


def test_an_arm64_instruction_count_runs_the_guest_under_qemu_and_x86_natively(monkeypatch):
    """`bench --instructions` counted only x86 (native perf): an arm64 build ran natively and failed, so arm64 had no instruction bar."""
    sys.path.insert(0, HERE)
    import qbclock

    assert qbclock.launcher_of("/t/arm64-O2") == ("qemu-aarch64",)
    assert qbclock.launcher_of("/t/m64-O2") == () and qbclock.launcher_of("/t/m32-O3") == ()
    seen = []
    monkeypatch.setattr(qbclock.execcount, "count", lambda launcher, run, timeout=0: seen.append(launcher) or 1)
    qbclock.instructions_once("/x", "p.bas", "/tmp", qbclock.launcher_of("/t/arm64-O2"))
    assert seen == [("qemu-aarch64",)]


def test_a_column_whose_build_failed_is_reported_missing_not_run(tmp_path):
    """arm64 clang failed to build (a clang without the AArch64 target) and left its directory: `bench --instructions` then crashed on the missing image."""
    sys.path.insert(0, HERE)
    import qbclock

    for column, image in (("ours", True), ("gcc", True), ("clang", False)):
        base = tmp_path / f"arm64-O2-{column}"
        (base / "build/hostperf").mkdir(parents=True)
        if image:
            (base / qbclock.BUILD_TARGET).write_text("x")
    assert qbclock.present_columns(str(tmp_path / "arm64-O2")) == (["ours", "gcc"], ["clang"])


def test_a_guest_count_is_taken_once_per_column_and_a_native_one_three_times(tmp_path, monkeypatch, capsys):
    """arm64 under qemu took 3 runs of a count that does not move on the fixed clock: 8 hours for the bench instead of 3."""
    sys.path.insert(0, HERE)
    import qbclock

    calls = []
    monkeypatch.setattr(qbclock, "instructions_once", lambda exe, prog, cwd, launcher=(): calls.append(launcher) or 1.0)
    for arch, expected in (("arm64", 1), ("m64", qbclock.INSN_RUNS)):
        calls.clear()
        for column in ("ours", "gcc"):
            base = tmp_path / f"{arch}-O2-{column}"
            (base / "tools/bench").mkdir(parents=True)
            (base / "tools/bench/p.bas").write_text("")
            (base / qbclock.BUILD_TARGET).parent.mkdir(parents=True, exist_ok=True)
            (base / qbclock.BUILD_TARGET).write_text("x")
        qbclock.instructions_bench([str(tmp_path / f"{arch}-O2")], accept=True)
        assert len(calls) == 3 * expected, (arch, len(calls))


def test_guest_columns_are_counted_at_once_and_host_columns_in_turn(tmp_path, monkeypatch):
    """arm64 counted its columns one after another: 33 min a program, 6 h a level. Guests overlap; host timing runs must not."""
    import threading

    sys.path.insert(0, HERE)
    import qbclock

    live, peak, lock = [0], [0], threading.Lock()

    def once(exe, prog, cwd, launcher=()):
        with lock:
            live[0] += 1
            peak[0] = max(peak[0], live[0])
        time.sleep(0.05)
        with lock:
            live[0] -= 1
        return 1.0

    monkeypatch.setattr(qbclock, "instructions_once", once)
    for arch, expected in (("arm64", 3), ("m64", 1)):
        peak[0] = 0
        for column in ("ours", "gcc"):
            base = tmp_path / f"{arch}-O2-{column}"
            (base / "tools/bench").mkdir(parents=True)
            (base / "tools/bench/p.bas").write_text("")
            (base / qbclock.BUILD_TARGET).parent.mkdir(parents=True, exist_ok=True)
            (base / qbclock.BUILD_TARGET).write_text("x")
        qbclock.instructions_bench([str(tmp_path / f"{arch}-O2")], accept=True)
        assert peak[0] == expected, (arch, peak[0])


def test_a_real_clock_pair_is_refused_by_count_ab(tmp_path, monkeypatch):
    """count-ab printed `real clock` in its line and still returned numbers: a +0.04..0.10% for a change that moved
    0.001% of the app's code (the tz and tick code the wall clock drives). A pair that does not link the fixed clock
    exits 2 with the reason, `--accept-real-clock-noise` counts it anyway, a fixed-clock pair counts."""
    import qbclock

    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    real_a, real_b, fixed = tmp_path / "ra", tmp_path / "rb", tmp_path / "fixed"
    real_a.write_bytes(b"\x7fELF no clock")
    real_b.write_bytes(b"\x7fELF no clock")
    fixed.write_bytes(b"\x7fELF llrm-clock-marker:detclock")
    prog = tmp_path / "p.bas"
    seen = []
    monkeypatch.setattr(qbclock, "count_ab", lambda a, b, p, cwd=".": seen.append((a, b)) or (100, 101, 100))
    assert qbclock.count_ab_command([str(real_a), str(real_b), str(prog)]) == 2
    assert seen == []
    assert qbclock.count_ab_command([str(real_a), str(real_b), str(prog), execcount.ACCEPT_REAL_CLOCK]) == 0
    assert qbclock.count_ab_command([str(fixed), str(fixed), str(prog)]) == 0
    assert len(seen) == 2
    assert qbclock.count_ab_command(["--set", str(fixed), str(real_a), str(prog)]) == 2


def test_the_clang_column_refuses_an_unset_pin_bin(tmp_path):
    """PIN_BIN unset joined to "clang" and ran the PATH's clang (system 20.1.8): every m32 'vs pin clang' number was against the wrong compiler."""
    env, log = rig(tmp_path)
    env = {k: v for k, v in env.items() if k != "PIN_BIN"}
    made = compile_line(env, "m32", "clang")
    assert made.returncode != 0 and "PIN_BIN" in made.stderr, made.stderr
    assert not log.exists() or "clang" not in log.read_text(), log.read_text()


def test_a_program_with_an_in_file_is_counted_fed_not_on_an_empty_stdin(tmp_path):
    """count/count-ab/instructions_once ran `exe prog` on an empty stdin: every corpus game with a `.in` stopped at its first prompt
    (01_aceyducey 728,619 instructions against 1,045,878 fed; ftball ours/gcc +1.1% against +2.8%)."""
    sys.path.insert(0, HERE)
    import qbclock

    exe = tmp_path / "game"
    exe.write_text('#!/bin/sh\nwhile read line; do echo "$line" > /dev/null; done\n')
    exe.chmod(0o755)
    prog = tmp_path / "ask.bas"
    prog.write_text("INPUT a$\n")
    unfed = qbclock.instructions_once(str(exe), str(prog), tmp_path)
    prog.with_suffix(".in").write_text("seven\n" * 400)
    fed = qbclock.instructions_once(str(exe), str(prog), tmp_path)
    assert fed > unfed * 1.2, (fed, unfed)
    assert qbclock.program_stdin(str(prog), tmp_path) == b"seven\n" * 400


def test_a_compile_is_counted_twice_under_perf_when_asked(tmp_path):
    """The compile-time table: instructions:u of the whole compiler process tree, a first and an A/A run, one csv each."""
    env, log = rig(tmp_path)
    where = tmp_path / "counts"
    where.mkdir()
    env["QBCLOCK_COUNT"] = str(where)
    for variant in ("gcc", "clang", "ours"):
        assert compile_line(env, "m64", variant).returncode == 0
        for tag in ("a", "b"):
            text = (where / f"x.o.{variant}.{tag}.csv").read_text()
            assert "instructions:u" in text, text
    assert len(log.read_text().splitlines()) == 6, "each compile runs twice: counted and A/A"


def test_two_units_of_one_basename_are_counted_apart(tmp_path):
    """The Gi table keyed units by basename: QB has app/console.c and plat/host/console.c, one csv overwrote the other and 124 of 126 units were read."""
    env, _ = rig(tmp_path)
    where = tmp_path / "counts"
    where.mkdir()
    env["QBCLOCK_COUNT"] = str(where)
    env = dict(env, QBA="m64", QBV="gcc", QBL="Os")
    for sub in ("app", "plat"):
        (tmp_path / sub).mkdir()
        subprocess.run([QBCC, "-c", "x.c", "-o", f"{sub}/x.o"], env=env, capture_output=True, text=True)
    assert sorted(p.name for p in where.glob("*.a.csv")) == ["app__x.o.gcc.a.csv", "plat__x.o.gcc.a.csv"]


def bench_with_durations(tmp_path, monkeypatch, durations, arch="arm64"):
    """`bench --instructions` over programs that take `durations` seconds each, on a fake clock: a run past the cap it is given stops."""
    sys.path.insert(0, HERE)
    import qbclock

    def count(launcher, run, timeout=None):
        if durations[run.argv[0].rsplit("/", 1)[-1]] > timeout:
            raise qbclock.execcount.NonTerminating(f"{run.exe} ran past {timeout} s")
        return 1000

    monkeypatch.setattr(qbclock.execcount, "count", count)
    monkeypatch.setattr(qbclock, "program_stdin", lambda prog, cwd: b"")
    for column in ("ours", "gcc"):
        base = tmp_path / f"{arch}-O2-{column}"
        (base / "tools/bench").mkdir(parents=True)
        for name in durations:
            (base / "tools/bench" / name).write_text("")
        (base / qbclock.BUILD_TARGET).parent.mkdir(parents=True, exist_ok=True)
        (base / qbclock.BUILD_TARGET).write_text("x")
    return qbclock.instructions_bench([str(tmp_path / f"{arch}-O2")], accept=True)


def test_a_guest_run_past_300_s_is_counted_and_a_hung_one_is_unmeasured(tmp_path, monkeypatch, capsys):
    """qbclock cut every guest run at 300 s: gcc's run of a QB program under qemu at load 18 ran longer, and the exception stopped the whole arm64 level."""
    monkeypatch.delenv("LLRM_EXEC_TIMEOUT", raising=False)
    assert bench_with_durations(tmp_path, monkeypatch, {"quick.bas": 1, "slow.bas": 600, "hung.bas": float("inf")}) == 0
    out = capsys.readouterr().out
    assert "slow.bas: instructions ours/best" in out and "quick.bas: instructions ours/best" in out, out
    assert "hung.bas: UNMEASURED: timed out after 3600 s" in out, out
    assert "over 2 programs" in out, out


def test_the_run_cap_follows_the_launcher_and_the_environment(tmp_path, monkeypatch, capsys):
    """One cap per launcher kind, LLRM_EXEC_TIMEOUT over it: a native run keeps 300 s."""
    sys.path.insert(0, os.path.join(HERE, ".."))
    import execcount

    assert execcount.cap((), {}) == 300 and execcount.cap(("qemu-aarch64",), {}) == 3600
    monkeypatch.setenv("LLRM_EXEC_TIMEOUT", "50")
    bench_with_durations(tmp_path, monkeypatch, {"quick.bas": 1, "slow.bas": 60})
    assert "slow.bas: UNMEASURED: timed out after 50 s" in capsys.readouterr().out
