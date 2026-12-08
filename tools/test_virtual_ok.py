import virtual_ok as v

REFS = [(12, 90), (20, 70), (8, 100)]  # (bytes, clocks): bars (8, 70), no reference has both


def test_a_cell_no_single_reference_attains_is_virtual():
    assert v.is_virtual(REFS)


def test_a_cell_one_reference_attains_is_not_virtual():
    assert not v.is_virtual([(12, 90), (8, 70)])
    assert not v.is_virtual([(8, 70), (8, 70)])


def test_gcc_equal_to_clang_on_both_axes_is_never_virtual():
    assert not v.is_virtual([(100, 10), (100, 10)])
