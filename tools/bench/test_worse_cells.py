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
    """Code bytes alone hid a table in data: ours 100 B code + 300 B data read as better than a reference with 150 B code + 0 B data. m16's worse counts
    (c O1 4, O2 7, Os 2) were text-only until data and static (data + bss) joined the judgement."""
    folder(tmp_path, "tab", "[bcc.O1]\ncode_bytes = 150\nhelper_bytes = 0\nclocks = 10\ndata_bytes = 0\nbss_bytes = 0\n[bcc.O2]\ncode_bytes = 150\nhelper_bytes = 0\nclocks = 10\ndata_bytes = 0\nbss_bytes = 0\n")
    ours = {"code_bytes": 100, "clocks": 10, "data_bytes": 300, "bss_bytes": 0}
    for level in ("O1", "O2"):
        rows = worse_cells.worse({f"tab/c/{level}": ours}, tmp_path)[0]
        assert rows and "data B 300 vs 0(bcc)" in "; ".join(rows[0][1]), level


def test_bss_counts_only_through_static(tmp_path):
    """A zero table moved from data to bss leaves static equal: not worse; extra bss is worse as static, not as its own axis."""
    folder(tmp_path, "z", "[ow.Os]\ncode_bytes = 100\nhelper_bytes = 0\nclocks = 10\ndata_bytes = 40\nbss_bytes = 0\n")
    moved = {"code_bytes": 100, "clocks": 10, "data_bytes": 0, "bss_bytes": 40}
    assert worse_cells.worse({"z/c/Os": moved}, tmp_path)[0] == []
    grown = {**moved, "bss_bytes": 60}
    findings = worse_cells.worse({"z/c/Os": grown}, tmp_path)[0][0][1]
    assert findings == ["static B 60 vs 40(ow) +50.0%"]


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
