"""A corpus run fed /dev/null stopped every program with a `.in` at its first prompt, in all columns: ftball read +1.1% against gcc
where the full run is +2.8%. A program's `.in` is its stdin, and columns that differ in output fail the run."""

import os
import stat

import qbwide


def fake_exe(tmp_path):
    """Prints a prompt, then echoes one line of stdin (nothing on EOF): what a QB INPUT program shows."""
    exe = tmp_path / "basic"
    exe.write_text('#!/bin/sh\necho "? "\nread line && echo "got $line"\n')
    exe.chmod(exe.stat().st_mode | stat.S_IXUSR)
    return str(exe)


def test_a_program_with_an_in_file_reads_it_past_its_first_prompt(tmp_path):
    prog = tmp_path / "ask.bas"
    prog.write_text("INPUT a$\n")
    (tmp_path / "ask.in").write_text("seven\n")
    _, fed, _ = qbwide.run(fake_exe(tmp_path), str(prog))
    prog.with_suffix(".in").unlink()
    _, unfed, _ = qbwide.run(fake_exe(tmp_path), str(prog))
    assert fed == qbwide.normalized(b"? \ngot seven\n")
    assert fed != unfed


def test_columns_that_differ_in_output_fail_the_run():
    cells = [("ours", "a.bas", 10, "x", 0), ("gcc", "a.bas", 10, "y", 0), ("ours", "b.bas", 5, "z", 1), ("gcc", "b.bas", 5, "z", 1)]
    assert set(qbwide.disagreements(cells)) == {"a.bas"}
