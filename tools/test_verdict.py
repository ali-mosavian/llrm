"""tools/verdict.py: the one judge. Eight tools judged by eight rules: the same arm64 table read 128 of 176 or 149."""
import pytest

import verdict


def sign(target, level, ours, refs, **kw):
    return verdict.judge(target, level, ours, {str(i): ref for i, ref in enumerate(refs)}, **kw).sign


@pytest.mark.parametrize("target", sorted(verdict.RULES))
def test_at_os_bytes_decide_and_clocks_only_break_a_byte_tie(target):
    assert sign(target, "Os", (9, 900), [(10, 100)]) == -1
    assert sign(target, "Os", (11, 1), [(10, 100)]) == 1
    assert sign(target, "Os", (10, 101), [(10, 100)]) == 1
    assert sign(target, "Os", (10, 100), [(10, 100)]) == 0


def test_the_byte_tie_is_against_the_clocks_of_the_references_holding_the_best_bytes():
    refs = [(10, 100), (10, 90), (20, 5)]
    assert sign("arm64", "Os", (10, 95), refs) == 1
    assert sign("arm64", "Os", (10, 90), refs) == 0


@pytest.mark.parametrize("level", ("O1", "O2", "O3"))
def test_z80_is_bytes_first_at_every_level(level):
    assert sign("z80", level, (9, 900), [(10, 100)]) == -1
    assert sign("z80", level, (11, 1), [(10, 100)]) == 1


def test_6502_is_bytes_first_at_o1_and_three_clocks_a_byte_at_o2_o3():
    assert sign("6502", "O1", (9, 900), [(10, 100)]) == -1
    for level in ("O2", "O3"):
        assert sign("6502", level, (11, 97), [(10, 100)]) == 0
        assert sign("6502", level, (11, 98), [(10, 100)]) == 1


@pytest.mark.parametrize("target", sorted(set(verdict.RULES) - {"z80", "6502"}))
def test_the_other_targets_judge_o1_to_o3_by_clocks_alone(target):
    for level in ("O1", "O2", "O3"):
        assert sign(target, level, (999, 100), [(1, 100)]) == 0
        assert sign(target, level, (1, 101), [(999, 100)]) == 1


def test_a_missing_number_is_unmeasured_only_on_the_axis_that_decides():
    assert sign("m68k", "Os", (9, None), [(10, 100)]) == -1
    assert sign("m68k", "Os", (10, None), [(10, 100)]) is None
    assert sign("m68k", "O2", (10, None), [(10, 100)]) is None
    assert sign("m68k", "Os", (10, 1), []) is None


def test_names_as_the_harnesses_write_them_and_nothing_else():
    """A row labelled `s` fell to the speed rule."""
    assert verdict.rule("m68k-68000", "s") == verdict.BYTES_FIRST
    assert verdict.rule("65c02", "2") == verdict.rule("6502-65c02", "O2") == (verdict.NET,)
    for target, level in (("pdp11", "Os"), ("arm64", "Omax"), ("arm64", "")):
        with pytest.raises(ValueError):
            verdict.rule(target, level)


def test_the_target_names_of_the_matrix_tables():
    """The tables write `wasm32` and `x86-m32-linux`: both were refused as unknown."""
    assert verdict.target_of("wasm32") == "wasm"
    assert verdict.target_of("x86-m32-linux") == "x86-m32"
    with pytest.raises(ValueError):
        verdict.target_of("x86-m65")


def test_an_m16_speed_level_may_grow_code_by_five_percent():
    """The user's cap (11-27). With clocks alone judging -O1..-O3, nothing stopped a speed change from growing the code at all."""
    for level in ("O1", "O2", "O3"):
        assert not verdict.over_growth_cap("x86-m16", level, 105, 100)
        assert verdict.over_growth_cap("x86-m16", level, 106, 100)
    assert not verdict.over_growth_cap("x86-m16", "Os", 200, 100)  # -Os: bytes decide, no cap beside it
    assert not verdict.over_growth_cap("x86-m32", "O2", 200, 100)
