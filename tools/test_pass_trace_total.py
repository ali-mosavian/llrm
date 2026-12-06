import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import pass_trace_diff as ptd  # noqa: E402
import pass_trace_total as total  # noqa: E402


def trace(start, **events):
    out = ptd.Trace()
    out.begin({f: ptd.Snap(n) for f, n in start.items()})
    for function, steps in events.items():
        for name, insts in steps:
            out.record(function, ptd.normalize(name), name, insts)
    return out


def test_the_deficit_of_a_pass_is_ours_minus_the_pin_over_the_functions_in_both():
    run = ptd.Run(
        Path("m.ll"),
        trace({"f": 100, "g": 50}, f=[("InstCombinePass", 80)], g=[("InstCombinePass", 40)]),
        trace({"f": 100, "g": 50}, f=[("instcombine", 90)], g=[("instcombine", 40)]),
        ptd.Counter(), {}, {}, "", 0,
    )
    for function in ("f", "g"):
        run.pin.final[function] = ptd.Snap(0)
        run.ours.final[function] = ptd.Snap(0)
    assert total.pass_deltas(run) == {"instcombine": (-30, -20, 1)}


def test_a_gap_that_belongs_to_a_partial_slot_is_tagged_with_it(tmp_path):
    registry = tmp_path / "parity.rs"
    registry.write_text(
        'entry("sroa@1179", Early, "sroa<modify-cfg>", Translated, ""),\n'
        'partial(\n"combine@1242", Cleanup, "instcombine", "note"),\n'
        'entry("slp@1455", Late, "slp-vectorizer", Missing, ""),\n'
    )
    kinds = ptd.kinds_by_pass(registry)
    rows = total.ranked({"instcombine": (-100, -60, 5), "sroa": (-50, -50, 0), "slpvectorizer": (-9, 0, 2), "licm": (0, 4, 1)}, kinds)
    assert [(name, deficit, kind) for deficit, name, _, _, _, kind in rows] == [
        ("instcombine", 40, "Partial"), ("slpvectorizer", 9, "Missing"), ("licm", 4, "none"), ("sroa", 0, "Translated"),
    ]
    assert total.by_kind(rows) == {"Partial": 40, "Missing": 9, "none": 4}


def test_a_registry_slot_that_names_no_pin_pass_is_not_a_pass_of_the_pin(tmp_path):
    registry = tmp_path / "parity.rs"
    registry.write_text('entry("backthread@1243", Cleanup, "none (DEVIATE X)", Old, ""),\n')
    assert ptd.kinds_by_pass(registry) == {}


def test_always_inline_and_the_interprocedural_passes_are_one_group():
    """The pin's alwaysinliner and ipsccp run apart from its inliner, ours does all three in two stages: counted apart, the
    sums read +4555 for ours at alwaysinliner and -788 for the pin at ipsccp, and the inliner row held neither."""
    assert {ptd.normalize(name) for name in ("AlwaysInlinerPass", "always-inline", "IPSCCPPass", "InlinerPass", "walk")} == {"inliner"}


def test_the_compile_lines_of_a_make_run_give_each_module_its_own_flags(monkeypatch):
    made = "cc -DA=1 -Isrc -isystem /x -O2 -MMD -c src/a.c -o a.o\nld a.o -o prog\ncc -DB -c src/b.c -o b.o\n"
    monkeypatch.setattr(total.subprocess, "run", lambda *a, **k: type("R", (), {"stdout": made})())
    assert total.compile_lines(".", "all") == [("src/a.c", ["-DA=1", "-Isrc", "-isystem", "/x"]), ("src/b.c", ["-DB"])]
