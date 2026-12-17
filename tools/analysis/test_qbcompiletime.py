"""qbcompiletime.py: a count is of the run and its children, and a missing tool or a failed run ends it."""
import os
import sys

import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qbcompiletime  # noqa: E402


def test_a_tiny_run_is_counted_with_its_children():
    alone = qbcompiletime.instrs(["true"])
    with_child = qbcompiletime.instrs(["sh", "-c", "true; true; true"])
    assert alone > 0 and with_child > alone


def test_a_missing_tool_ends_the_run_not_reads_as_zero():
    with pytest.raises(SystemExit):
        qbcompiletime.instrs(["qbcompiletime-no-such-tool"])


def test_a_failed_compile_is_not_a_measurement():
    with pytest.raises(SystemExit):
        qbcompiletime.instrs(["sh", "-c", "exit 3"])


def test_the_summary_names_the_dearest_module_against_the_best_column():
    rows = [("a.c", [10, 8, 20]), ("b.c", [30, 20, 15]), ("c.c", [5, 9, 9])]
    line = qbcompiletime.summary(rows)
    assert "sum(best) 32" in line and "dearer 2" in line and "worst b.c 2.000" in line, line
