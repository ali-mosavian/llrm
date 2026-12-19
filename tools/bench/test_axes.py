"""No table loses an axis. Putting worse_cells on tools/verdict.py dropped its data and static axes: a table moved to data, or a bss that
grew, read as nothing worse. verdict.py decides which of bytes and clocks rules at a level; worse_cells notes data and static, the gate judges
them against the base."""
import pytest

import bench
import m16_owner_table
import m64_worse_cells
import worse_cells

BASE = {"instructions": 100, "memory_operands": 40, "clocks": 1000, "code_bytes": 100, "data_bytes": 10, "bss_bytes": 4}
GREW = {"data_bytes": "data B", "bss_bytes": "static B"}  # the counter that grows -> the axis that must say so


def gate(got, level, language):
    return "; ".join(bench.against("x", got, BASE, level=level, language=language))


@pytest.mark.parametrize("level", ("O1", "O2", "Os"))
@pytest.mark.parametrize("grown", sorted(GREW))
def test_worse_cells_notes_data_and_static_and_lists_only_the_judged_axis(tmp_path, level, grown):
    """switch/bq16 -O2 (data 25 vs 19) and switch/c -Os (data 12 vs 0) were listed worse while they won the verdict's clocks and total."""
    where = tmp_path / "p"
    where.mkdir()
    (where / "expected.toml").write_text(f"[bcc.{level}]\nhelper_bytes = 0\n" + "".join(f"{k} = {v}\n" for k, v in BASE.items()))
    smaller = BASE["code_bytes"] - 2 if level == "Os" else BASE["code_bytes"]
    rows, _, notes = worse_cells.worse({f"p/c/{level}": {**BASE, grown: BASE[grown] + 1, "code_bytes": smaller, "clocks": 1}}, tmp_path)
    assert rows == [] and GREW[grown] in "; ".join(notes), (rows, notes)


@pytest.mark.parametrize("level", ("O1", "O2", "O3", "Os"))
@pytest.mark.parametrize("grown", sorted(GREW))
def test_the_gate_judges_data_and_static_at_every_level(level, grown):
    counter = "data_bytes" if grown == "data_bytes" else "static_bytes"
    assert counter in gate({**BASE, grown: BASE[grown] + 1, "clocks": 1}, level, "c")


def test_the_m16_owner_table_counts_data_in_os_bytes():
    ours = {"total": 111, "clocks": 1, "priced": 1, "code": 100}
    assert m16_owner_table.findings("Os", ours, {"ow": {"total": 110, "clocks": 1000, "priced": 1000, "code": 100}}) == ["total 111>110(ow)"]
    assert m16_owner_table.counts({"code_bytes": 100, "data_bytes": 11, "clocks": 1})["total"] == 111


@pytest.mark.parametrize("level", ("O1", "Os"))
def test_the_m64_table_keeps_code_and_code_plus_data(level):
    row = lambda c, code, data: f"x86-m64\tp\t{level}\t{c}\t{code}\t{code}\t{data}\t\n"
    rows, _ = m64_worse_cells.worse(m64_worse_cells.cells((row("ours", 11, 5) + row("gcc", 10, 0) + row("clang", 12, 0)).splitlines()))
    assert [r[0] for r in rows] == ["code", "code+data"]


def test_wired_the_gate_takes_code_and_clocks_from_verdict():
    """-O2 priced bytes against clocks (500 milliclocks a byte) and -Os was strict on both: a faster, bigger -O2 cell and a smaller,
    slower -Os cell failed."""
    assert gate({**BASE, "code_bytes": 105, "clocks": 999}, "O2", "c") == ""
    assert gate({**BASE, "code_bytes": 99, "clocks": 9000, "instructions": 900}, "Os", "c") == ""
    assert "clocks 1001 > 1000" in gate({**BASE, "code_bytes": 1, "clocks": 1001}, "O2", "c")
    assert "code_bytes 101 > 100" in gate({**BASE, "code_bytes": 101, "clocks": 1}, "Os", "c")
    assert "clocks 1001 > 1000" in gate({**BASE, "clocks": 1001}, "Os", "c")
    ratio = lambda got, level: bench.ratio_problems("x", "ow", got, BASE, {**BASE, "code_bytes": 300}, level=level, language="c")
    assert ratio({**BASE, "code_bytes": 105}, "O2") == []
    assert "code_bytes vs ow" in ratio({**BASE, "code_bytes": 260}, "Os")[0]


def test_wired_the_m64_report_says_which_levels_bytes_decide():
    assert m64_worse_cells.status("Os") == "judged" and m64_worse_cells.status("O2") == "reported"


def test_wired_the_gate_caps_m16_code_growth_at_speed_levels():
    """A -O2 change that bought 1 clock with any number of bytes passed."""
    grown = {**BASE, "code_bytes": 106, "clocks": 999}
    for language in ("c", "nib", "bas", "bq16"):
        assert bench.against("x", grown, BASE, level="O2", language=language) == ["x: code_bytes 106 > 100: over the 5% growth cap"]
    assert gate({**BASE, "code_bytes": 105, "clocks": 999}, "O2", "c") == ""
    assert gate(grown, "O2", "bq32") == ""
    waiver = [{"label": "x", "counter": "code_bytes", "to": 106, "reason": "r", "file": "w.toml"}]
    assert bench.against("x", grown, BASE, waiver, level="O2") == []


@pytest.mark.parametrize("level", ("Os", "O2"))
def test_a_missing_code_size_fails_the_gate_where_bytes_are_judged(level):
    """A row with no code_bytes passed: -Os is judged on bytes, and m16's speed levels are capped on them."""
    without = {k: v for k, v in BASE.items() if k != "code_bytes"}
    assert bench.against("x", without, BASE, level=level) == ["x: unmeasured: head has no code_bytes (not judged)"]
    assert "x: unmeasured: base has no code_bytes (not judged; regenerate the base)" in bench.against("x", BASE, without, level=level)
    if level == "Os":
        assert len(bench.against("x", without, without, level=level)) == 2
