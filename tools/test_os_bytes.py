"""The -Os bytes gate: net growth, a grown program without a row, and a stale base cache are refused."""

from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import os_bytes  # noqa: E402

BASE = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 200}


@pytest.fixture(autouse=True)
def _no_measured_trees_leak(monkeypatch):
    """A tree measured here stayed in the runner's _OS_MEASURED: the squash tests after it fetched a fake sha to store its bytes and died."""
    import parity_squash as ps

    monkeypatch.setattr(ps, "_OS_MEASURED", {})


def row(program: str, level: str = "Os", metric: str = "bytes", owner: str = "w9", cause: str = "a cause") -> str:
    return f"+| OS-1 | {program} | {level} | {metric} | 100 | 110 | +10 | {cause} | {owner} | 2026-12-31 | #1 |"


def test_net_growth_is_refused_though_a_row_names_every_grown_program():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 200}, os_bytes.waived(row("`tests/run/c/a.c`")))
    assert refusals == ["net -Os bytes grow by 10 B over 2 programs"]


def test_a_grown_program_a_row_names_passes_when_the_net_does_not_grow():
    refusals, summary = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 180}, os_bytes.waived(row("`tests/run/c/a.c`")))
    assert refusals == [] and "net -10 B" in summary


def test_a_grown_program_no_row_names_is_refused():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 180}, set())
    assert refusals == ["tests/run/c/a.c: 100 -> 110 B; a row added to docs/working/above-main-rows.md (level Os, metric bytes, cause, owner, exit) naming tests/run/c/a.c excuses it"]


def test_a_row_names_a_program_by_its_whole_path():
    assert os_bytes.excused("tests/run/c/a.c#1234abcd -mfoo", {"`tests/run/c/a.c`, b"}) and not os_bytes.excused("tests/run/c/a.c#1234abcd", {"tests/run/c/a.cpp"})


def test_a_row_that_is_not_an_os_bytes_row_with_an_owner_excuses_nothing():
    for line in (row("tests/run/c/a.c", level="O2"), row("tests/run/c/a.c", metric="clocks"), row("tests/run/c/a.c", owner="")):
        assert os_bytes.waived(line) == set()


def test_a_row_already_on_the_base_is_not_in_the_diff_and_excuses_nothing():
    unchanged = " " + row("tests/run/c/a.c")[1:]
    assert os_bytes.waived(unchanged) == set()


def test_a_program_the_base_built_and_the_head_does_not_is_refused():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": "refused: link: x", "tests/run/c/b.c": 150}, set())
    assert refusals == ["tests/run/c/a.c: built on the base, not on the head (link: x)"]


def test_the_cache_key_is_the_exact_base_sha(tmp_path, monkeypatch):
    """Another landing in between (a new base) or a changed toolchain must measure the base again."""
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang-1")
    key = os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path)
    assert os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path) == key
    assert os_bytes.cache_key("b" * 40, ["x86-m16"], tmp_path) != key
    assert os_bytes.cache_key("a" * 40, ["x86-m16", "x86-m32"], tmp_path) != key
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang-2")
    assert os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path) != key


def test_the_targets_are_the_ones_whose_description_opts_in():
    assert "x86-m16" in os_bytes.gated_targets() and "arm64" not in os_bytes.gated_targets()


def _runner(monkeypatch, tmp_path):
    import parity_squash as ps

    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    answers = {"merge-base": "a" * 40 + "\n", "rev-parse": "tree\n", "diff": "", "show": "[gate]\nos_bytes = false\n"}
    monkeypatch.setattr(ps, "git", lambda *args, cwd=None: answers[args[0]])
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang")
    return ps, answers


def test_the_runner_refuses_a_batch_that_grows_net_bytes_and_skips_a_doc_change(tmp_path, monkeypatch):
    ps, _ = _runner(monkeypatch, tmp_path)
    grown = ps.pre_merge_os_bytes(["crates/x/src/a.rs"], build=lambda: None, base=lambda *args: BASE, measure=lambda *args: {"tests/run/c/a.c": 100, "tests/run/c/b.c": 201})
    assert grown[0] == "net -Os bytes grow by 1 B over 2 programs" and grown[1].startswith("tests/run/c/b.c: 200 -> 201 B;")
    assert ps.pre_merge_os_bytes(["docs/working/x.md", "README.md"], build=lambda: None, base=lambda *args: BASE, measure=lambda *args: {}) == []


def test_a_measurement_of_no_program_is_refused_not_passed():
    """A bad clang made every program refuse on both sides: 0 programs measured, "244 refused on both", and the gate returned no refusal."""
    refused = {key: "refused: clang" for key in ("tests/run/c/a.c", "tests/run/c/b.c")}
    for base, head in ((refused, refused), ({}, {}), (BASE, refused), (refused, BASE)):
        refusals, _ = os_bytes.judge(base, head, set())
        assert len(refusals) >= 1 and "nothing was measured" in refusals[0]
    assert os_bytes.judge(BASE, BASE, set())[0] == []


def test_a_change_to_a_link_or_build_tool_alone_is_measured():
    """The m16 link (tools/wat_link.py) and the runtime's flags (tools/dosbatch/qbruntime.py) move bytes as much as the compiler."""
    assert os_bytes.relevant(["tools/wat_link.py"]) and os_bytes.relevant(["tools/dosbatch/qbruntime.py"]) and not os_bytes.relevant(["docs/x.md"])


def test_a_target_the_base_opts_in_is_measured_though_the_head_drops_it(tmp_path, monkeypatch):
    ps, answers = _runner(monkeypatch, tmp_path)
    monkeypatch.setattr(os_bytes, "gated_targets", lambda description=None: ["x86-m16"] if description else [])
    asked = []
    ps.pre_merge_os_bytes(["crates/target/llrm-x86-m16/src/machines/object.toml"], build=lambda: None, base=lambda sha, targets, bin_dir: asked.append(targets) or BASE, measure=lambda *args: BASE)
    assert asked == [["x86-m16"]]


def test_a_measurement_fault_names_no_pr(tmp_path, monkeypatch):
    """A base that does not build, or a tool that dies, is the tools' fault: it raises to the batch's RETRY line, never a refusal list that blames members."""
    ps, _ = _runner(monkeypatch, tmp_path)

    def broken(*args):
        raise os_bytes.Fault("the base does not build")

    with pytest.raises(os_bytes.Fault):
        ps.pre_merge_os_bytes(["crates/x/src/a.rs"], build=lambda: None, base=broken, measure=lambda *args: BASE)
    with pytest.raises(os_bytes.Fault):
        ps.base_os_bytes("a" * 40, ["x86-m16"], tmp_path, build=lambda tree, target, sha: (_ for _ in ()).throw(OSError("disk full")), measure=lambda *args: BASE)


def test_a_base_without_the_tool_skips_the_stage(tmp_path, monkeypatch):
    ps, _ = _runner(monkeypatch, tmp_path)
    assert ps.pre_merge_os_bytes(["crates/x/src/a.rs"], build=lambda: None, base=lambda *args: None, measure=lambda *args: {"x": 1}) == []


def test_the_base_cache_hits_on_the_same_base_and_misses_on_another(tmp_path, monkeypatch, capsys):
    """Keyed by the exact base sha: a landing in between, or a hand fix, is a new base and is measured again."""
    ps, _ = _runner(monkeypatch, tmp_path)
    measured = []
    measure = lambda tree, bin_dir, targets, work: measured.append(tree) or dict(BASE)  # noqa: E731
    for sha in ("a" * 40, "a" * 40, "b" * 40):
        assert ps.base_os_bytes(sha, ["x86-m16"], tmp_path, build=lambda tree, target, sha: None, measure=measure) == BASE
    lines = [line for line in capsys.readouterr().out.splitlines() if line.startswith("os bytes:")]
    assert len(measured) == 2
    assert lines == [
        f"os bytes: base {'a' * 10} cache miss (last cached base none): measuring it",
        f"os bytes: base {'a' * 10} cache hit",
        f"os bytes: base {'b' * 10} cache miss (last cached base {'a' * 10}): measuring it",
    ]


def test_release_pass_runs_the_os_bytes_stage_after_behavioural_and_before_stale():
    import inspect

    import parity_squash as ps

    source = inspect.getsource(ps)
    body = source[source.index("def release_pass()") :]
    body = body[: body.index("if OVERLAP:")]
    assert body.index('stage("behavioural")') < body.index('stage("os bytes")') < body.index('stage("stale")')
    assert "pre_merge_os_bytes(files)" in body


def test_the_refusal_names_every_grown_exe_not_the_first_two(tmp_path, monkeypatch):
    """#11058 grew 20 programs and the refusal printed 2: it was cut at 600 characters, each entry carrying the same row hint, so 18 owners could not see theirs."""
    ps, _ = _runner(monkeypatch, tmp_path)
    base = {f"tests/run/c/p{n:02d}.c": 100 for n in range(20)}
    refusals, _ = os_bytes.judge(base, {key: 101 for key in base}, set())
    line = ps.grown_line(refusals)
    assert all(key in line for key in base), line
    assert line.count("above-main-rows.md") == 1, "the row hint is said once, not per program"


def test_the_head_bytes_are_saved_beside_the_bases(tmp_path, monkeypatch):
    """The refusal's full list must be readable after the run: the head's measurement is kept next to the base's under land-tmp/os-bytes."""
    ps, _ = _runner(monkeypatch, tmp_path)
    sizes = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 201}
    ps.pre_merge_os_bytes(["crates/x/src/a.rs"], build=lambda: None, base=lambda *args: BASE, measure=lambda *args: sizes)
    saved = list((tmp_path / "os-bytes").glob("head-*.json"))
    assert len(saved) == 1 and json.loads(saved[0].read_text()) == sizes


WRONG = "base miscompile: jump_to(1,10) folded to report(0)"


def test_a_program_whose_base_was_a_miscompile_is_left_out_of_the_net():
    """#11102 (+30 B at m16 Os, computed_goto 2022 -> 2052) was refused: the base dropped the body, so the head's bytes are the right program. A row whose cause starts `base miscompile` takes the program out of the net and prints both sides."""
    base = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 2022}
    head = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 2052}
    diff = row("`tests/run/c/b.c`", cause=WRONG)
    refusals, summary = os_bytes.judge(base, head, os_bytes.waived(diff), os_bytes.unjudged(diff))
    assert refusals == [] and "1 excluded: base miscompile or abi change" in summary and "tests/run/c/b.c 2022 -> 2052 B" in summary, (refusals, summary)
    assert os_bytes.judge(base, head, os_bytes.waived(diff))[0] == ["net -Os bytes grow by 30 B over 2 programs"], "without the exclusion the same pair refuses"


def test_a_row_without_the_base_miscompile_cause_excuses_no_more_than_before():
    base = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 2022}
    head = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 2052}
    for cause in ("a cause", "the base miscompile was fixed", "Base miscompile?"):
        diff = row("`tests/run/c/b.c`", cause=cause)
        assert os_bytes.unjudged(diff) == set()
        assert os_bytes.judge(base, head, os_bytes.waived(diff), os_bytes.unjudged(diff))[0] == ["net -Os bytes grow by 30 B over 2 programs"]


def test_the_exclusion_takes_only_the_program_the_row_names():
    base = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 2022}
    head = {"tests/run/c/a.c": 110, "tests/run/c/b.c": 2052}
    diff = row("`tests/run/c/b.c`", cause=WRONG)
    refusals, _ = os_bytes.judge(base, head, os_bytes.waived(diff), os_bytes.unjudged(diff))
    assert refusals and "net -Os bytes grow by 10 B over 1 programs" in refusals[0] and any(r.startswith("tests/run/c/a.c: 100 -> 110 B") for r in refusals)


def test_a_program_a_row_says_changed_abi_is_left_out_of_the_net():
    """The ruling that made cdecl the Watcom rows' default grows 133 of 148 programs: no row could pass it, the net being refused whatever the rows say. A row whose cause starts `abi change` takes its named programs out of the net and prints both sides."""
    base = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 200, "tests/run/c/c.c": 300}
    head = {"tests/run/c/a.c": 99, "tests/run/c/b.c": 230, "tests/run/c/c.c": 340}
    diff = row("`tests/run/c/b.c`, `tests/run/c/c.c`", cause="abi change: the default is cdecl")
    refusals, summary = os_bytes.judge(base, head, os_bytes.waived(diff), os_bytes.unjudged(diff))
    assert refusals == [], refusals
    assert "net -1 B" in summary and "2 excluded" in summary and "+70 B" in summary, summary
    assert "tests/run/c/b.c 200 -> 230 B" in summary and "tests/run/c/c.c 300 -> 340 B" in summary, summary


def test_an_abi_change_row_hides_no_growth_it_does_not_name():
    base = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 200}
    head = {"tests/run/c/a.c": 104, "tests/run/c/b.c": 230}
    diff = row("`tests/run/c/b.c`", cause="abi change: the default is cdecl")
    refusals, _ = os_bytes.judge(base, head, os_bytes.waived(diff), os_bytes.unjudged(diff))
    assert "net -Os bytes grow by 4 B over 1 programs" in refusals[0], refusals
    assert os_bytes.unjudged(row("`tests/run/c/b.c`", cause="an abi change elsewhere")) == set()


def test_the_name_the_running_gate_calls_stays():
    """The landing runner holds its parity_squash from before the merge and then imports the merged tree's os_bytes: a renamed function would crash the landing of the rename itself."""
    import os_bytes

    assert os_bytes.base_wrong is os_bytes.unjudged


def test_an_unknown_target_name_exits_2_naming_the_valid_ones(tmp_path, monkeypatch, capsys):
    """`os_bytes.py --work D x86_16-dos` (an llrm-cc row, not a target) printed {} and exit 0: no program measured read as no growth."""
    monkeypatch.setattr(sys, "argv", ["os_bytes.py", "--work", str(tmp_path), "x86_16-dos"])
    assert os_bytes.main() == 2
    said = capsys.readouterr()
    assert said.out == "" and "x86_16-dos" in said.err and "x86-m16" in said.err, said


def test_a_known_target_that_measures_no_program_exits_2(tmp_path, monkeypatch, capsys):
    """An empty result is never a measurement: it exits 2 instead of printing {}."""
    monkeypatch.setattr(os_bytes, "PRODUCERS", (lambda target, first, work: {},))
    monkeypatch.setattr(sys, "argv", ["os_bytes.py", "--work", str(tmp_path), "x86-m16"])
    assert os_bytes.main() == 2
    said = capsys.readouterr()
    assert said.out == "" and "no program" in said.err, said


def le_image(code: int, stack: int = 0x20000) -> bytes:
    """A flat EXE as jwlink writes it: an LE image of `code` bytes padded to whole pages, then 70 bytes of data below a stack."""
    pages = -(-code // 4096)
    header, table, start = 0x40, 0x40 + 0xB0, 0x200
    out = bytearray(start)
    out[:2], out[0x3C:0x40] = b"MZ", struct.pack("<I", header)
    out[header : header + 2] = b"LE"
    for at, value in ((0x14, pages + 1), (0x28, 4096), (0x2C, 70), (0x40, table - header), (0x44, 2), (0x80, start)):
        struct.pack_into("<I", out, header + at, value)
    struct.pack_into("<6I", out, table, code, 0x10000, 0x2005, 1, pages, 0)
    struct.pack_into("<6I", out, table + 24, stack + 70, 0x20000, 0x2003, pages + 1, 1, 0)
    return bytes(out + b"\x90" * code + bytes(pages * 4096 - code) + b"d" * 70)


def test_a_flat_exe_is_measured_without_the_padding_of_its_code_pages(tmp_path):
    """613 B of -Os code left 54 m32 programs and the EXE sizes showed 8 B: the code is padded to whole 4096 B pages."""
    sizes = {}
    for code in (4100, 4000, 3900):
        (exe := tmp_path / f"{code}.exe").write_bytes(le_image(code))
        sizes[code] = os_bytes.exe_bytes(exe)
    assert (sizes[4100] - sizes[4000], sizes[4000] - sizes[3900]) == (100, 100)


def test_a_real_mode_exe_is_its_file_size(tmp_path):
    (exe := tmp_path / "a.exe").write_bytes(b"MZ" + bytes(98))
    assert os_bytes.exe_bytes(exe) == 100
