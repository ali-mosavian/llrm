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


# The main thread does fixed work and exits; a second thread spins for as long as the scheduler lets it.
BUSY_SECOND_THREAD = """
#include <pthread.h>
static volatile long sink;
static void *spin(void *a) { for (;;) sink++; return a; }
int main(void) { pthread_t t; pthread_create(&t, 0, spin, 0); for (long i = 0; i < 100000; i++) sink += i; return 0; }
"""


def busy_pair(tmp_path, compiler, *flags):
    if not shutil.which(compiler):
        pytest.skip(f"no {compiler}")
    (tmp_path / "busy.c").write_text(BUSY_SECOND_THREAD)
    subprocess.run([compiler, "-O1", "-pthread", *flags, "busy.c", "-o", "busy"], cwd=tmp_path, check=True)
    a, b = execcount.staged([tmp_path / "busy", tmp_path / "busy"], tmp_path / "s")
    return Run(a, (), tmp_path), Run(b, (), tmp_path)


def test_a_busy_second_thread_leaves_a_native_a_a_pair_equal(tmp_path):
    """perf stat counts every thread by default: the QB tick thread's share moved each x86 --instructions cell."""
    if not shutil.which("perf"):
        pytest.skip("no perf")
    a, b = execcount.count_pair((), *busy_pair(tmp_path, "cc"))
    assert a is not None and a == pytest.approx(b, abs=8)


def test_a_busy_second_thread_leaves_a_guest_a_a_pair_equal(tmp_path):
    """qemu logs every guest thread's blocks: an A/A of one m68k QB binary spread by up to 0.13% with the tick thread."""
    if not shutil.which("qemu-aarch64"):
        pytest.skip("no qemu-aarch64")
    a, b = execcount.count_pair(("qemu-aarch64",), *busy_pair(tmp_path, "aarch64-linux-gnu-gcc", "-static"))
    assert a is not None and a == b
