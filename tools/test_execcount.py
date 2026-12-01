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
