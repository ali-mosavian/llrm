import fputable


def test_a_row_with_a_missing_reference_column_is_refused():
    """z80's table understated gaps by up to 1.7 kB when a row was judged against the next-best column."""
    assert fputable.missing_reference([(100, 10), None])
    assert fputable.missing_reference([None, (100, 10)])
    assert fputable.missing_reference([])
    assert not fputable.missing_reference([(100, 10), (90, 12)])


def test_the_speed_levels_are_clocks_alone():
    """Values are (clocks, bytes): a swapped pair would judge the bytes."""
    for level in ("O1", "O2", "O3"):
        assert not fputable.worse(level, (1000, 900), [(1000, 200), (1100, 190)])
        assert fputable.worse(level, (1005, 100), [(1000, 200), (1100, 190)])


def test_os_is_bytes_then_clocks_on_a_tie():
    assert fputable.worse("Os", (1, 163), [(999, 162)])
    assert not fputable.worse("Os", (999, 161), [(1, 162)])
    assert fputable.worse("Os", (2, 162), [(1, 162)])


def test_wired_o1_is_clocks_alone_and_os_breaks_a_byte_tie_on_clocks():
    """Values are (clocks, bytes). O1 was worse on either axis; an -Os byte tie passed whatever its clocks."""
    assert fputable.verdict("O1", (990, 900), (1000, 200), (1100, 195)) == "ok"
    assert fputable.verdict("Os", (999, 162), (1, 162), (1, 170)) == "WORSE"
