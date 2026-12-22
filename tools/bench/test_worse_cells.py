import pytest

import worse_cells


def folder(root, name, expected=None, mark=None):
    where = root / name
    where.mkdir(parents=True)
    if mark is not None:
        (where / "bench.toml").write_text(f"references = {mark}\n")
    if expected is not None:
        (where / "expected.toml").write_text(expected)


def test_a_program_under_parity_finds_its_references(tmp_path):
    """The first table skipped the 11 parity programs: it looked for bench/parity/expected.toml, not bench/parity/<name>/."""
    folder(tmp_path, "parity/loop", "[ow.O2]\ncode_bytes = 171\nhelper_bytes = 0\nclocks = 900\n")
    rows, none, _ = worse_cells.worse({"parity/loop/c/O2": {"code_bytes": 202, "clocks": 900}}, tmp_path)
    assert rows == [] and none == []
    rows, _, _ = worse_cells.worse({"parity/loop/c/O2": {"code_bytes": 202, "clocks": 901}}, tmp_path)
    assert rows == [("parity/loop/c/O2", ["clk 901 vs 900(ow) +0.1%"])]


def test_a_program_without_references_is_listed_as_no_ref(tmp_path):
    folder(tmp_path, "sfm16_dbg", mark="false")
    rows, none, _ = worse_cells.worse({"sfm16_dbg/c/O2": {"code_bytes": 10, "clocks": 10}}, tmp_path)
    assert rows == [] and none == ["sfm16_dbg"]


def test_a_program_with_no_lookup_and_no_mark_fails_loudly(tmp_path):
    folder(tmp_path, "mystery")
    with pytest.raises(worse_cells.NoReferenceLookup):
        worse_cells.worse({"mystery/c/O2": {"code_bytes": 10, "clocks": 10}}, tmp_path)


def test_a_missing_reference_column_is_reported_not_skipped(tmp_path):
    """z80's table took the next-best SDCC column when -ma was missing and understated the gap by up to 1.7 kB. Here tc has no stored cell: the
    best of ow, bcc and tcpp stands in, and the row says so."""
    folder(tmp_path, "huge", "[ow.Os]\ncode_bytes = 200\nhelper_bytes = 0\nclocks = 10\n[bcc.Os]\ncode_bytes = 190\nhelper_bytes = 0\nclocks = 10\n[tcpp.Os]\ncode_bytes = 250\nhelper_bytes = 0\nclocks = 10\n")
    rows, _, missing = worse_cells.worse({"huge/c/Os": {"code_bytes": 195, "clocks": 10}}, tmp_path)
    assert rows == [("huge/c/Os", ["B 195 vs 190(bcc) +2.6%"])]
    assert missing == ["huge/c/Os: no stored tc"]


def test_a_constant_table_kept_outside_the_code_counts(tmp_path):
    """Code bytes alone hid a table in data: ours 100 B code + 300 B data read as better than a reference with 150 B code + 0 B data. The
    -Os total counts it; at a speed level clocks decide and the data is a note."""
    reference = "code_bytes = 150\nhelper_bytes = 0\nclocks = 10\ndata_bytes = 0\nbss_bytes = 0\n"
    folder(tmp_path, "tab", "".join(f"[bcc.{level}]\n{reference}" for level in ("O2", "Os")))
    ours = {"code_bytes": 100, "clocks": 10, "data_bytes": 300, "bss_bytes": 0}
    rows, _, notes = worse_cells.worse({"tab/c/Os": ours}, tmp_path)
    assert rows == [("tab/c/Os", ["B 400 vs 150(bcc) +166.7%"])], rows
    rows, _, notes = worse_cells.worse({"tab/c/O2": ours}, tmp_path)
    assert rows == [] and "data B 300 vs 0(bcc)" in "; ".join(notes), notes


def test_bss_counts_only_through_static(tmp_path):
    """A zero table moved from data to bss leaves static equal: no note; extra bss is a static note, not its own axis."""
    folder(tmp_path, "z", "[ow.Os]\ncode_bytes = 100\nhelper_bytes = 0\nclocks = 10\ndata_bytes = 40\nbss_bytes = 0\n")
    moved = {"code_bytes": 100, "clocks": 10, "data_bytes": 0, "bss_bytes": 40}
    notes = lambda got: [one for one in got[2] if one.startswith("note: ")]
    assert notes(worse_cells.worse({"z/c/Os": moved}, tmp_path)) == []
    grown = {**moved, "bss_bytes": 60}
    assert notes(worse_cells.worse({"z/c/Os": grown}, tmp_path)) == ["note: z/c/Os: static B 60 vs 40(ow) +50.0%"]


def test_a_stored_c_reference_without_helper_bytes_is_refused(tmp_path):
    """tc's recpow -O1 was stored as 211 B: the 188 B of LXMUL and LDIV it links were in no object, so it read as the best column and ours as +35 B.
    A cell measured before helpers were counted is refused, not compared."""
    folder(tmp_path, "recpow", "[tc.O1]\ncode_bytes = 211\nclocks = 2918405\n")
    with pytest.raises(worse_cells.NoHelperBytes):
        worse_cells.worse({"recpow/c/O1": {"code_bytes": 246, "clocks": 585609}}, tmp_path)


def test_a_reference_that_links_a_helper_is_compared_with_the_helper(tmp_path):
    """recpow -O1: tc 211 + 188 of helpers = 399 and bcc 223 with none (it divides inline): the bar is bcc's, +23 B, not tc's, +35 B."""
    folder(tmp_path, "recpow", "[bcc.Os]\ncode_bytes = 223\nhelper_bytes = 0\nclocks = 634017\n[tc.Os]\ncode_bytes = 399\nhelper_bytes = 188\nclocks = 2918405\n")
    rows, _, _ = worse_cells.worse({"recpow/c/Os": {"code_bytes": 246, "clocks": 585609}}, tmp_path)
    assert rows == [("recpow/c/Os", ["B 246 vs 223(bcc) +10.3%"])]


def test_wired_at_os_bytes_decide_and_at_o1_clocks_do(tmp_path):
    """-Os and -O1 were strict on every axis: a smaller, slower -Os cell and a bigger, faster -O1 cell read worse."""
    cell = "code_bytes = 100\nhelper_bytes = 0\nclocks = 100\n"
    folder(tmp_path, "p", f"[bcc.Os]\n{cell}[bcc.O1]\n{cell}")
    rows = worse_cells.worse({"p/c/Os": {"code_bytes": 90, "clocks": 900}, "p/c/O1": {"code_bytes": 900, "clocks": 90}}, tmp_path)[0]
    assert rows == []


def test_a_cell_equal_in_clocks_but_worse_priced_is_listed(tmp_path):
    """bench/grep~bounds -O2: 3 clk per misaligned operand (priced_clocks) is the verdict column (oversight, 2026-12-17). Equal clocks, ours 3 priced over: listed."""
    cell = "code_bytes = 100\nhelper_bytes = 0\nclocks = 100\npriced_clocks = 100\n"
    folder(tmp_path, "p", f"[bcc.O2]\n{cell}")
    ours = {"code_bytes": 100, "clocks": 100, "priced_clocks": 103}
    rows, _, missing = worse_cells.worse({"p/c/O2": ours}, tmp_path)
    assert [key for key, _ in rows] == ["p/c/O2"] and "clk 103 vs 100(bcc)" in rows[0][1][0], rows
    assert not [line for line in missing if line.startswith("note: ")], missing


def test_stored_references_without_priced_clocks_are_judged_on_clocks_and_say_so(tmp_path):
    """Both sides must be read in one unit: ours priced against a reference's unpriced clocks would call every misaligned cell worse. Until the references are
    re-blessed with priced_clocks the cell is judged on clocks, and the report says so."""
    cell = "code_bytes = 100\nhelper_bytes = 0\nclocks = 100\n"
    folder(tmp_path, "p", f"[bcc.O2]\n{cell}")
    rows, _, missing = worse_cells.worse({"p/c/O2": {"code_bytes": 100, "clocks": 100, "priced_clocks": 103}}, tmp_path)
    assert rows == []
    assert any(line.startswith("note: ") and "priced_clocks" in line for line in missing), missing


def test_a_basic_os_cell_is_judged_against_the_references_one_level(tmp_path):
    """The BASICs have one level, /O, stored as O2: all 32 -Os cells of the QB table read MISSING, exit 2, and the comparison was done by hand."""
    cell = "code_bytes = 100\nclocks = 100\ndata_bytes = 0\nbss_bytes = 0\n"
    folder(tmp_path, "p", "".join(f"[{name}.O2]\n{cell}" for name in ("bc", "pds71", "vbdos")))
    ours = {"code_bytes": 99, "clocks": 900, "data_bytes": 0, "bss_bytes": 0}
    assert worse_cells.worse({"p/bq16/Os": ours}, tmp_path) == ([], [], [])
    rows, _, missing = worse_cells.worse({"p/bq16/Os": {**ours, "code_bytes": 101}}, tmp_path)
    assert rows == [("p/bq16/Os", ["B 101 vs 100(bc) +1.0%"])] and missing == []


def test_the_summary_prints_the_count_and_the_spread(tmp_path):
    """"0 worse" is a count of judged cells, not of cells found; the geomean goes with the ends of the range."""
    cell = "code_bytes = 100\nhelper_bytes = 0\nclocks = 100\n"
    folder(tmp_path, "p", f"[bcc.O2]\n{cell}")
    folder(tmp_path, "q", f"[bcc.O2]\n{cell}")
    judged = worse_cells.ratios({"p/c/O2": {"code_bytes": 1, "clocks": 25}, "q/c/O3": {"code_bytes": 1, "clocks": 101}, "q/c/O2": {"code_bytes": 1, "clocks": 100}}, tmp_path)
    assert [key for key, _ in judged] == ["p/c/O2", "q/c/O2", "q/c/O3"]
    assert worse_cells.summary(judged) == ["judged O2: 2 cells, 0 worse, ours/best geomean 0.500, 0.250 to 1.000", "judged O3: 1 cells, 1 worse, ours/best geomean 1.010, 1.010 to 1.010"]
