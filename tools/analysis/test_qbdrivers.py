"""Module drivers time a QB module no bench program executes (synth.c: 0 instructions in all 14), with only that module varying."""

import os
import shutil
import subprocess

import pytest
import qbdrivers

needs_tools = pytest.mark.skipif(not (shutil.which("valgrind") and shutil.which("gcc-15")), reason="valgrind and gcc-15")

NEVER = """
int reached(int x) { return x * 3 + 1; }
int never(int x) { return x * 5 - 2; }
"""
DRIVER = """
#include <stdio.h>
int reached(int);
int main(void) { printf("%d\\n", reached(4)); return 0; }
"""


@needs_tools
def test_a_driver_whose_entry_is_not_reached_is_refused(tmp_path):
    """A driver that never calls an entry measures nothing of it: callgrind reads 0 for `never`, and the row is refused before any clock."""
    (tmp_path / "m.c").write_text(NEVER)
    (tmp_path / "d.c").write_text(DRIVER)
    subprocess.run(["gcc-15", "-O2", "-fno-inline", str(tmp_path / "d.c"), str(tmp_path / "m.c"), "-o", str(tmp_path / "x")], check=True)
    counts = qbdrivers.reached(str(tmp_path / "x"), (), ("reached", "never"))
    assert counts["reached"] > 0 and counts["never"] == 0, counts
    why = qbdrivers.refusal({"ours": "a", "gcc": "a"}, {"ours": counts, "gcc": counts})
    assert why == "entries not reached: gcc:never ours:never", why


def test_columns_whose_outputs_differ_are_refused():
    why = qbdrivers.refusal({"ours": "aaaaaaaaaaaaaaaa", "gcc": "bbbbbbbbbbbbbbbb"}, {"ours": {"voice": 1}, "gcc": {"voice": 1}})
    assert why.startswith("outputs differ: ours aaaaaaaaaaaa, gcc bbbbbbbbbbbb"), why
    assert qbdrivers.refusal({"ours": "a", "gcc": "a"}, {"ours": {"voice": 1}, "gcc": {"voice": 2}}) == ""


def test_a_gcc_clone_counts_as_its_function():
    """gcc splits `voice` into `voice.part.0`: the clone's instructions are the function's."""
    text = "90,768,139 (100.0%)  PROGRAM TOTALS\n54,757,369 (60.33%)  ???:voice.part.0 [/x]\n25,983,215 (28.63%)  ???:voices [/x]\n   872,584 ( 0.96%)  ???:render [/x]\n"
    assert qbdrivers.entry_counts(text, ("voice", "voices", "render")) == {"voice": 54757369, "voices": 25983215, "render": 872584}


def test_the_module_object_is_the_bar_builds_own():
    assert qbdrivers.module_object("/o/m64-O2", "ours", "src/plat/synth/synth.c") == "/o/m64-O2-ours/build/hostperf/obj/plat/synth/synth.o"


def test_every_driver_row_names_its_module_entries_and_an_existing_driver():
    for row in qbdrivers.DRIVERS:
        assert row["module"].startswith("src/") and row["entries"] and os.path.isfile(os.path.join(qbdrivers.HERE, row["driver"]))


def test_a_refused_driver_prints_a_row_outside_the_geomean_and_no_clock(monkeypatch):
    monkeypatch.setattr(qbdrivers, "check", lambda *a, **k: ({}, "entries not reached: ours:voice"))
    lines = qbdrivers.lines("/o/m64-O2", ["ours", "gcc"], lambda *a: pytest.fail("clocked a refused driver"), None)
    assert lines == ["module drivers (not in the geomean): synth.c: refused: entries not reached: ours:voice"]


def test_a_checked_driver_prints_one_ratio_per_bar(monkeypatch):
    monkeypatch.setattr(qbdrivers, "check", lambda *a, **k: ({"ours": "o", "gcc": "g", "clang": "c"}, ""))
    import qbclock

    runs = {"o": [110.0] * 20, "g": [100.0] * 20, "c": [100.0] * 20}
    lines = qbdrivers.lines("/o/m64-O2", ["ours", "gcc", "clang"], lambda exes, arg, work: {v: (runs[exe], runs[exe]) for v, exe in exes.items()}, qbclock.ratio_text)
    assert len(lines) == 2 and "synth.c: cycles ours/gcc 1.100" in lines[0] and "ours/clang 1.100" in lines[1], lines


@needs_tools
def test_the_fixed_compiler_is_found_for_a_host_object(tmp_path):
    """readelf names x86-64 `Advanced Micro Devices X86-64`: a table keyed on a shorter name found no compiler for any object."""
    (tmp_path / "m.c").write_text(NEVER)
    subprocess.run(["gcc-15", "-c", str(tmp_path / "m.c"), "-o", str(tmp_path / "m.o")], check=True)
    assert qbdrivers.machine(str(tmp_path / "m.o")) in qbdrivers.FIXED


SMALL = """
#include <stdio.h>
__attribute__((noinline)) int tiny(int x) { return x + 1; }
__attribute__((noinline)) long hot(long n) { long s = 0; for (long i = 0; i < n; i++) s += i * i % 7; return s; }
int main(void) { printf("%ld %d\\n", hot(2000000), tiny(4)); return 0; }
"""


@needs_tools
def test_an_entry_far_under_one_percent_of_the_run_reads_nonzero(tmp_path):
    """callgrind_annotate lists by default only the functions making 99% of the run: an entry of a few instructions beside a hot loop read 0, as if never reached."""
    (tmp_path / "d.c").write_text(SMALL)
    subprocess.run(["gcc-15", "-O1", str(tmp_path / "d.c"), "-o", str(tmp_path / "x")], check=True)
    counts = qbdrivers.reached(str(tmp_path / "x"), (), ("tiny", "hot"))
    assert counts["hot"] > 1000 * max(counts["tiny"], 1), counts
    assert counts["tiny"] > 0, counts
