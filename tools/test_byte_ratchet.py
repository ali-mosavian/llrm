"""The byte ratchet's judgement. No gate step compared code bytes of the 8-bit target, so a shared-pass change grew its
programs unseen; each case here is a way such a growth, or a build that produced nothing, could pass."""
import sys
import tomllib
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import byte_ratchet  # noqa: E402

LEVELS = ["O1", "Os"]


def judge(ceilings, measured):
    return byte_ratchet.judge("t", LEVELS, ceilings, measured)


def test_growth_names_program_level_bytes_and_ceiling():
    failures, below = judge({"a": [10, 20]}, {"a": [10, 23]})
    assert failures == ["t a -Os: 23 B, ceiling 20 B (+3)"] and below == 0


def test_a_smaller_cell_passes_and_is_counted():
    assert judge({"a": [10, 20]}, {"a": [9, 20]}) == ([], 1)


def test_a_cell_that_no_longer_builds_is_not_zero_bytes():
    failures, _ = judge({"a": [10, 20]}, {"a": [10, byte_ratchet.Unbuilt("llc", "refused")]})
    assert failures == ["t a -Os: did not build (llc: refused), ceiling 20 B"]


def test_an_unbuilt_cell_cannot_be_listed(tmp_path):
    """A `no:clang` ceiling let 16 z80 cells go unmeasured (jpeg and stft, `llrm_os.h` not found) while the ratchet exited 0."""
    path = tmp_path / "c.tsv"
    path.write_text("program\tO1\tOs\na\tno:clang\t20\n")
    with pytest.raises(ValueError, match="no:clang"):
        byte_ratchet.read(path, LEVELS)


def test_an_update_refuses_an_unbuilt_cell(tmp_path, monkeypatch):
    monkeypatch.setattr(byte_ratchet, "HERE", tmp_path)
    monkeypatch.setattr(byte_ratchet, "tools", lambda config, bins: {})
    monkeypatch.setattr(byte_ratchet.pin_clang, "path", lambda which: "clang")
    monkeypatch.setattr(byte_ratchet, "measure", lambda config, names, jobs: {"a": [1, 1, 1, byte_ratchet.Unbuilt("clang", "x")]})
    monkeypatch.setattr(sys, "argv", ["byte_ratchet.py", "z80", "--update"])
    with pytest.raises(SystemExit, match="unbuilt"):
        byte_ratchet.main()
    assert not list(tmp_path.iterdir())


def test_a_program_without_a_row_and_a_row_without_a_program_fail():
    failures, _ = judge({"gone": [1, 1]}, {"new": [1, 1]})
    assert failures == ["t gone: listed, but not in the corpus", "t new: in the corpus, with no ceiling"]


def test_the_ceiling_file_reads_back(tmp_path):
    path = tmp_path / "c.tsv"
    rows = {"a": [10, 20]}
    byte_ratchet.write(path, LEVELS, rows)
    assert byte_ratchet.read(path, LEVELS) == rows


def test_a_ceiling_file_of_other_levels_is_refused(tmp_path):
    path = tmp_path / "c.tsv"
    byte_ratchet.write(path, ["O1", "O2"], {"a": [1, 2]})
    with pytest.raises(SystemExit):
        byte_ratchet.read(path, LEVELS)


def test_a_missing_compiler_stops_the_run(tmp_path):
    with pytest.raises(SystemExit, match="llrm-none-llc"):
        byte_ratchet.tools({"compiler": "llrm-none-llc", "needs": []}, tmp_path)


def test_a_missing_assembler_stops_the_run(tmp_path):
    (tmp_path / "cc").touch(mode=0o755)
    with pytest.raises(SystemExit, match="no-such-assembler"):
        byte_ratchet.tools({"compiler": "cc", "needs": ["no-such-assembler"]}, tmp_path)


def test_batch_rows_are_bytes_or_the_step_that_did_not_build():
    cells = byte_ratchet.batch_cells("# c\na\t1372\nb\tno:ours_cr:WRONG got [1] want [2]\n")
    assert cells["a"] == 1372
    assert (cells["b"].step, cells["b"].why) == ("ours_cr", "WRONG got [1] want [2]")


def test_a_batch_cell_one_byte_over_its_ceiling_fails():
    failures, _ = judge({"a": [1372, 1402]}, {"a": [1373, 1402]})
    assert failures == ["t a -O1: 1373 B, ceiling 1372 B (+1)"]


def test_a_batch_target_names_the_same_programs_at_every_level(tmp_path):
    script = tmp_path / "cells.py"
    script.write_text(
        "import sys\nopen(sys.argv[2], 'w').write('a\\t1\\nb\\t2\\n' if sys.argv[1] == 'O1' else 'a\\t1\\n')\n"
    )
    config = {"levels": {"O1": "O1", "Os": "Os"}, "batch": {"command": [sys.executable, str(script), "{level}", "{out}"]}}
    with pytest.raises(SystemExit, match="differ"):
        byte_ratchet.measure_batch(config, {}, ["O1", "Os"])


def test_a_batch_target_measures_every_level(tmp_path):
    script = tmp_path / "cells.py"
    script.write_text("import sys\nopen(sys.argv[2], 'w').write('a\\t' + ('10' if sys.argv[1] == 'O1' else '9') + '\\n')\n")
    config = {"levels": {"O1": "O1", "Os": "Os"}, "batch": {"command": [sys.executable, str(script), "{level}", "{out}"]}}
    assert byte_ratchet.measure_batch(config, {}, ["O1", "Os"]) == {"a": [10, 9]}


def test_the_z80_ceilings_are_written_back_byte_for_byte(tmp_path):
    z80 = tomllib.loads(byte_ratchet.TABLE.read_text())["z80"]
    levels = list(z80["levels"])
    path = byte_ratchet.HERE / "byte_ratchet_z80.tsv"
    again = tmp_path / "z80.tsv"
    byte_ratchet.write(again, levels, byte_ratchet.read(path, levels))
    assert again.read_bytes() == path.read_bytes()


def test_the_z80s_cells_are_compiled_by_its_own_front_end():
    """The pin's clang states alignments nobody asked for, which llrm-z80 now keeps: the cells would hold padding no z80 program has."""
    rows = tomllib.loads((byte_ratchet.ROOT / "crates/driver/llrm-cc/targets.toml").read_text())
    config = tomllib.loads(byte_ratchet.TABLE.read_text())["z80"]
    assert rows[config["corpus_target"]]["clang_env"] == f"LLRM_CLANG_{config['clang'].upper()}"


def test_the_6502_target_is_a_batch_of_the_four_levels():
    config = tomllib.loads(byte_ratchet.TABLE.read_text())["6502"]
    assert list(config["levels"]) == ["O1", "O2", "O3", "Os"] and "batch" in config


def test_a_clock_ceiling_is_reported_in_clocks():
    failures, _ = byte_ratchet.judge("t", LEVELS, {"a": [100, 200]}, {"a": [100, 201]}, "clk")
    assert failures == ["t a -Os: 201 clk, ceiling 200 clk (+1)"]


def test_a_ceiling_that_would_rise_is_named_and_needs_a_reason():
    """A ceiling seeded after the growth gated nothing (6502 -Os memory_expansion 22,432 -> 30,351 B, 2026-12-12): a rise is the cell, was and now."""
    levels = ["O1", "Os"]
    old = {"a": [10, 20], "c": [7, 7]}
    new = {"a": [10, 25], "c": [6, 7], "d": [1, 1]}
    assert byte_ratchet.raised(old, new, levels) == [("a", "Os", 20, 25)]
    assert byte_ratchet.raised(old, old, levels) == []
