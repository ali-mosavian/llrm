"""root_reds: every red of a root run is owned by exactly one row, or the run says which is not."""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import root_reds as rr  # noqa: E402

ROWS = """| test | target | owner | tests |
|---|---|---|---|
| computed_goto | x86-m16 | w9 | run_tests:c/computed_goto.c |
| stale llrm-cc tests | x86-m32 | m32-b | *::x86_32_select_arm_order, *::x86_32_lsr_unsaturated_loop |
| summary | - | w9 | |
"""
RUN = """     Running tests/run.rs (target/debug/deps/run-1)
test accumulator_forms ... FAILED
test fine ... ok
     Running tests/llrm_cc.rs (target/debug/deps/llrm_cc-2)
test x86_32_select_arm_order ... FAILED
FAIL  c/computed_goto.c [-O1]: line 3: want '11', got '0'
"""


def test_a_run_with_one_unmapped_red_exits_nonzero_and_names_it(tmp_path):
    """A red no row claims used to be an unlabelled line in a pasted log: the evidence of "no new reds" hid it."""
    run, rows = tmp_path / "run.txt", tmp_path / "rows.md"
    run.write_text(RUN)
    rows.write_text(ROWS)
    lines, code = rr.owners(rr.reds(RUN), rr.rows(ROWS))
    assert code == 1
    assert "UNOWNED run::accumulator_forms" in lines
    assert "OWNED llrm_cc::x86_32_select_arm_order: stale llrm-cc tests (m32-b)" in lines
    assert "OWNED run_tests:c/computed_goto.c: computed_goto (w9)" in lines
    assert rr.main([str(run), "--rows", str(rows)]) == 1


def test_a_name_in_two_rows_is_an_error_not_a_pick():
    both = ROWS + "| second | x86-m16 | m16-b | run_tests:c/*.c |\n"
    lines, code = rr.owners({"run_tests:c/computed_goto.c"}, rr.rows(both))
    assert code == 2 and lines[0].startswith("AMBIGUOUS run_tests:c/computed_goto.c")


def test_a_run_whose_reds_are_all_owned_exits_zero(tmp_path):
    run, rows = tmp_path / "run.txt", tmp_path / "rows.md"
    run.write_text("FAIL  c/computed_goto.c [-O2]: x\n")
    rows.write_text(ROWS)
    assert rr.main([str(run), "--rows", str(rows)]) == 0


def test_diff_names_new_and_gone_reds_and_a_new_one_fails(tmp_path, capsys):
    run, parent, rows = tmp_path / "run.txt", tmp_path / "parent.txt", tmp_path / "rows.md"
    run.write_text("FAIL  c/computed_goto.c [-O2]: x\n")
    parent.write_text("     Running tests/llrm_cc.rs (x)\ntest x86_32_lsr_unsaturated_loop ... FAILED\n")
    rows.write_text(ROWS)
    assert rr.main([str(run), "--rows", str(rows), "--diff", str(parent)]) == 1
    out = capsys.readouterr().out
    assert "NEW run_tests:c/computed_goto.c" in out and "GONE llrm_cc::x86_32_lsr_unsaturated_loop" in out


def test_a_rows_file_without_a_tests_column_is_refused(tmp_path):
    rows = tmp_path / "rows.md"
    rows.write_text("| test | owner |\n|---|---|\n| a | w9 |\n")
    try:
        rr.rows(rows.read_text())
    except SystemExit as stop:
        assert "no `tests` column" in str(stop)
    else:
        raise AssertionError("a rows file with no tests column mapped nothing and said so to no one")


def test_a_fail_line_with_a_target_glued_to_the_name_is_named_without_it():
    """`FAIL  nbody_single/nbody_single.nib[x86-m32]: ...` was named with its target and no row could own it (the first real corpus run: 1 of 19 UNOWNED)."""
    assert rr.reds("FAIL  nbody_single/nbody_single.nib[x86-m32]: x\n") == {"run_tests:nbody_single/nbody_single.nib"}


def test_a_missing_rows_file_is_an_explicit_error_not_an_empty_table(tmp_path):
    """An absent rows file read as no rows would call every red UNOWNED, or with no reds, say nothing is wrong."""
    run = tmp_path / "run.txt"
    run.write_text("FAIL  c/computed_goto.c [-O2]: x\n")
    try:
        rr.main([str(run), "--rows", str(tmp_path / "absent.md")])
    except SystemExit as stop:
        assert "rows file not found" in str(stop) and "ROOT_REDS_ROWS" in str(stop)
    else:
        raise AssertionError("a missing rows file did not stop the run")


def test_a_rows_file_with_no_rows_is_an_error(tmp_path):
    try:
        rr.rows("| test | owner | tests |\n|---|---|---|\n")
    except SystemExit as stop:
        assert "no rows" in str(stop)
    else:
        raise AssertionError("an empty table mapped every red to nothing")


def test_a_gone_red_alone_is_printed_and_exits_zero(tmp_path, capsys):
    run, parent, rows = tmp_path / "run.txt", tmp_path / "parent.txt", tmp_path / "rows.md"
    run.write_text("FAIL  c/computed_goto.c [-O2]: x\n")
    parent.write_text("FAIL  c/computed_goto.c [-O2]: x\nFAIL  c/div8_os.c [-O2]: y\n")
    rows.write_text(ROWS + "| div8 | x86-m16 | w9 | run_tests:c/div8_os.c |\n")
    assert rr.main([str(run), "--rows", str(rows), "--diff", str(parent)]) == 0
    assert "GONE run_tests:c/div8_os.c" in capsys.readouterr().out


def test_no_rows_file_is_an_error_and_the_tool_names_no_home_directory(tmp_path, monkeypatch):
    """The default rows path baked a machine layout into a tracked tool: the caller passes the file."""
    monkeypatch.delenv("ROOT_REDS_ROWS", raising=False)
    run = tmp_path / "run.txt"
    run.write_text("FAIL  c/computed_goto.c [-O2]: x\n")
    try:
        rr.main([str(run)])
    except SystemExit as stop:
        assert "rows file not found" in str(stop) and "ROOT_REDS_ROWS" in str(stop)
    else:
        raise AssertionError("with no rows file named the tool read a default")
    assert "Path.home" not in Path(rr.__file__).read_text()
