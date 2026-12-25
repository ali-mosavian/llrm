"""tools/e2e/float_calls.py: a seed names one program, and each way a compile can fail is reported at its level."""
from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent / "e2e"))

import float_calls  # noqa: E402

OURS, CLANG = Path("ours"), Path("clang")


def runner(fails: dict[str, tuple[int | None, str]]):
    """Runs nothing: every command succeeds and every program prints `1`, but for the names in `fails`."""

    def run(command):
        if Path(command[0]) in (OURS, CLANG):
            made = Path(command[-1]).name
            return fails.get(f"make {made}", (0, ""))
        return fails.get(Path(command[0]).name, (0, "1\n"))

    return run


def test_a_seed_is_one_program():
    assert float_calls.program(7) == float_calls.program(7)
    assert float_calls.program(7) != float_calls.program(8)


def test_each_failure_is_reported_at_its_level(tmp_path):
    run = runner({"make 3-O1.o": (1, ""), "make 3-O2": (1, ""), "3-O3": (0, "2\n"), "3-Os": (None, "")})
    assert float_calls.failures(3, "x86_64-linux", OURS, CLANG, tmp_path, run) == [
        "seed 3 -O1: not compiled",
        "seed 3 -O2: not linked",
        "seed 3 -O3: wrong output",
        "seed 3 -Os: wrong output",
    ]
    assert float_calls.failures(3, "x86_64-linux", OURS, CLANG, tmp_path, runner({})) == []


def test_a_reference_that_does_not_run_is_an_error_not_a_pass(tmp_path):
    with pytest.raises(RuntimeError, match="seed 3: the reference"):
        float_calls.failures(3, "x86_32-linux", OURS, CLANG, tmp_path, runner({"3.ref": (0, "")}))
