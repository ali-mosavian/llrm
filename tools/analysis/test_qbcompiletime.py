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


def _plain():
    return {"ours": ["llrm-cc", "-DX", "-O2", "-c", "a.c"], "gcc": ["gcc", "-DX", "-O2", "-c", "a.c"]}


def test_parity_accepts_the_same_work():
    qbcompiletime.check_parity(_plain(), "O2", ["-DX"])


@pytest.mark.parametrize("bad", ["-fsyntax-only", "-S", "-E"])
def test_a_column_that_is_not_a_full_compile_is_refused(bad):
    cmds = _plain()
    cmds["gcc"] = [*cmds["gcc"], bad]
    with pytest.raises(SystemExit):
        qbcompiletime.check_parity(cmds, "O2", ["-DX"])


def test_a_cache_wrapper_or_another_level_or_other_words_is_refused():
    for edit in (lambda c: c.__setitem__("gcc", ["ccache", *c["gcc"]]),
                 lambda c: c.__setitem__("gcc", [w.replace("-O2", "-O1") for w in c["gcc"]]),
                 lambda c: c.__setitem__("gcc", [w for w in c["gcc"] if w != "-DX"])):
        cmds = _plain()
        edit(cmds)
        with pytest.raises(SystemExit):
            qbcompiletime.check_parity(cmds, "O2", ["-DX"])


def test_a_column_at_another_level_names_the_differing_flag():
    cmds = _plain()
    cmds["gcc"] = ["gcc", "-DX", "-Os", "-O2", "-c", "a.c"]
    with pytest.raises(SystemExit) as why:
        qbcompiletime.check_parity(cmds, "O2", ["-DX"])
    assert "-Os" in str(why.value)


def test_the_driver_words_of_a_column_are_not_a_difference():
    cmds = _plain()
    cmds["gcc"] = ["gcc", "-std=c2x", "-D__cdecl=", "-DX", "-O2", "-c", "a.c", "-o", "g.o"]
    cmds["clang"] = ["clang", "--target=aarch64-linux-gnu", "-nostdinc", "-isystem", "/inc", "-DX", "-O2", "-c", "a.c"]
    qbcompiletime.check_parity(cmds, "O2", ["-DX"])


def test_m68k_target_words_are_the_drivers_not_a_flag_difference():
    """m68k: gcc needs -m68020 -msoft-float where llrm-cc takes its CPU from LLRM_CC_TARGET; the table names those words as gcc's alone (`gcc_cc`)."""
    cmds = _plain()
    cmds["gcc"] = ["gcc", "-DX", "-m68020", "-msoft-float", "-O2", "-c", "a.c"]
    qbcompiletime.check_parity(cmds, "O2", ["-DX"], gcc_only=["-m68020", "-msoft-float"])


def _count(refusing):
    def count(cmd, env, cwd):
        if cmd[0] in refusing:
            raise SystemExit("refused")
        return 100
    return count


def test_a_module_one_column_refuses_is_left_out_and_named():
    """A QB module at m68k-68000: gcc refuses it; the run died on it and measured nothing."""
    cmds = _plain()
    rows = [("a.c", qbcompiletime.measure(cmds, {}, None, False, _count({"gcc"}))),
            ("b.c", qbcompiletime.measure(cmds, {}, None, False, _count(set())))]
    kept, left = qbcompiletime.measured(rows)
    assert [m for m, _ in kept] == ["b.c"] and kept[0][1] == [100, 100]
    assert left == ["qbcompiletime: a.c left out: refused by gcc"]


def test_every_module_refused_still_ends_the_run():
    cmds = _plain()
    rows = [("a.c", qbcompiletime.measure(cmds, {}, None, False, _count({"gcc", "llrm-cc"})))]
    with pytest.raises(SystemExit) as why:
        qbcompiletime.measured(rows)
    assert "every module was refused" in str(why.value) and "a.c" in str(why.value)


def test_gcc_may_carry_exactly_the_words_the_table_names():
    cmds = _plain()
    cmds["gcc"] = ["gcc", "-DX", "-O2", "-fexcess-precision=fast", "-c", "a.c"]
    qbcompiletime.check_parity(cmds, "O2", ["-DX"], gcc_only=["-fexcess-precision=fast"])
    with pytest.raises(SystemExit) as why:
        qbcompiletime.check_parity(cmds, "O2", ["-DX"])
    assert "-fexcess-precision=fast" in str(why.value)


def test_an_undocumented_gcc_word_or_a_gcc_only_word_on_ours_still_refuses():
    cmds = _plain()
    cmds["gcc"] = ["gcc", "-DX", "-O2", "-fexcess-precision=fast", "-ffast-math", "-c", "a.c"]
    with pytest.raises(SystemExit) as why:
        qbcompiletime.check_parity(cmds, "O2", ["-DX"], gcc_only=["-fexcess-precision=fast"])
    assert "-ffast-math" in str(why.value)
    cmds = _plain()
    cmds["ours"] = [*cmds["ours"], "-fexcess-precision=fast"]
    with pytest.raises(SystemExit):
        qbcompiletime.check_parity(cmds, "O2", ["-DX"], gcc_only=["-fexcess-precision=fast"])
