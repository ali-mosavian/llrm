"""The behavioural tier: a merge touching the allocator, coalescer, liveness, selector, peephole or frame is followed by a run of the call-shaped programs, and a wrong one is a red line."""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import behavioural as b  # noqa: E402

# What run_tests.py printed on the tree of #4152 (f73d0874e0), 2026-10-23, and on its parent.
RED = """FAIL  c/regparm3_matrix_22.c [-O2]: line 1: want '33853', got '0'
FAIL  c/regparm3_matrix_31.c [-O2]: line 13: want '-1099918129', got '0'
FAIL  c/regparm3_matrix_4.c [-O2]: line 7: want '653', got '2552'
3 programs: 0 pass, 0 known, 3 fail
"""
GREEN = "3 programs: 3 pass, 0 known, 0 fail\n"


def test_a_tree_with_the_4152_bug_turns_the_tier_red_and_its_parent_does_not(monkeypatch):
    """The 22:00 sweep was green and #4152 landed 22:42; the 23:00 sweep found three wrong outputs. The tier names them as soon as the bins are built."""
    monkeypatch.setattr(b, "merges", lambda old, new: [("f73d0874e0aa", "feat(coalescer): a dead copy goes through eliminateDeadDefs", True)])
    lines = b.check("f73d0874e0aa", "bc0e5e9f79", build=lambda tip: RED)
    assert [line.rsplit(" ", 1)[1] for line in lines] == ["regparm3_matrix_22", "regparm3_matrix_31", "regparm3_matrix_4"]
    assert all(line.startswith("BEHAVIOURAL RED: f73d0874e feat(coalescer)") for line in lines), lines
    assert b.check("bc0e5e9f79", "x", build=lambda tip: GREEN) == []


def test_a_range_of_merges_that_touch_no_tier_path_runs_nothing(monkeypatch):
    monkeypatch.setattr(b, "merges", lambda old, new: [("aaa", "docs(x): y", False), ("bbb", "feat(opt): z", False)])
    assert b.check("bbb", "ooo", build=lambda tip: ran.append(tip) or RED) == []


def test_the_paths_are_code_of_the_allocator_coalescer_liveness_selector_peephole_and_frame():
    assert b.touches(["crates/codegen/llrm-codegen/src/backend/coalesce.rs"])
    assert b.touches(["crates/codegen/llrm-codegen/src/liveness/liverangecalc.rs", "docs/x.md"])
    assert b.touches(["crates/target/llrm-x86/src/isel/peephole.peep"]), "a peephole rule changes the code"
    # #4146 changed these and no earlier path rule named either: the tier skipped it
    assert b.touches(["crates/codegen/llrm-codegen/src/backend/machinesched.rs", "crates/codegen/llrm-codegen/src/flow.rs"])
    assert not b.touches(["docs/working/regalloc-plan.md", "crates/codegen/llrm-codegen/src/backend/coalesce_tests.rs", "tools/parity_squash.py"])
    assert not b.touches(["crates/codegen/llrm-codegen/src/backend/selectiondag/emit.rs"]), "the DAG path is not the default compile"


def test_a_mid_end_pass_is_checked_with_a_program_it_once_broke():
    """#8174 changed only crates/opt (DSE): the tier skipped it, and LINE drew nothing on DOS for three weeks."""
    assert b.touches(["crates/opt/llrm-transforms/src/deadstore.rs"])
    assert not b.touches(["crates/opt/llrm-transforms/src/dse_tests.rs"])
    assert "initialized_then_escapes" in b.PROGRAMS


def test_the_red_programs_are_read_from_run_tests_output():
    assert b.red_programs(RED) == ["regparm3_matrix_22", "regparm3_matrix_31", "regparm3_matrix_4"]
    assert b.red_programs(GREEN) == []


def test_a_batch_with_4146s_files_is_refused_and_a_docs_batch_builds_nothing():
    """#4146 changed machinesched.rs and flow.rs and landed red on regparm3_matrix_22/_31/_4; a batch of only docs or DAG-shadow files must not pay a build."""
    import parity_squash as ps

    built = []
    red = ps.pre_merge_behavioural(["crates/codegen/llrm-codegen/src/backend/machinesched.rs", "crates/codegen/llrm-codegen/src/flow.rs"], build=lambda: built.append(1), run=lambda: RED)
    assert red == ["regparm3_matrix_22", "regparm3_matrix_31", "regparm3_matrix_4"] and built
    built.clear()
    assert ps.pre_merge_behavioural(["docs/working/x.md", "crates/codegen/llrm-codegen/src/backend/selectiondag/emit.rs"], build=lambda: built.append(1), run=lambda: RED) == [] and not built


def test_the_offender_is_the_one_backend_pr_or_the_one_that_is_red_alone():
    import parity_squash as ps

    files = {"4146": ["crates/codegen/llrm-codegen/src/backend/machinesched.rs"], "4170": ["docs/a.md"], "4171": ["crates/codegen/llrm-codegen/src/backend/coalesce.rs"]}
    probed = []
    assert ps.behavioural_culprits(["4146", "4170"], files.__getitem__, lambda n: probed.append(n) or True) == ["4146"] and probed == ["4146"], "one backend PR: blamed only after it is run alone"
    assert ps.behavioural_culprits(["4146", "4170"], files.__getitem__, lambda n: False) == [], "green alone: the batch's red was not its"
    assert ps.behavioural_culprits(["4146", "4170", "4171"], files.__getitem__, lambda n: n == "4146") == ["4146"], "two backend PRs: each merged alone and asked"


def test_a_red_among_many_backend_prs_is_found_by_halving_not_one_by_one():
    """The 23:53 batch tested its backend members alone at ~2 min each; a 48-PR batch would take 48 runs. Halving finds the one red member in about 2 log2(n)."""
    import parity_squash as ps

    members = [str(n) for n in range(5000, 5048)]
    files = {n: ["crates/codegen/llrm-codegen/src/backend/machinesched.rs"] for n in members}
    asked = []
    alone = []

    def red_with(subset):
        asked.append(len(subset))
        return "5031" in subset

    assert ps.behavioural_culprits(members, files.__getitem__, lambda n: alone.append(n) or False, red_with) == ["5031"]
    assert len(asked) <= 2 * 6 + 1 and not alone, "about 2 log2(48) runs, no alone runs"


def test_halving_that_finds_no_red_half_falls_back_to_alone():
    import parity_squash as ps

    files = {"1": ["crates/codegen/llrm-codegen/src/backend/a.rs"], "2": ["crates/codegen/llrm-codegen/src/backend/b.rs"]}
    assert ps.behavioural_culprits(["1", "2"], files.__getitem__, lambda n: n == "2", lambda subset: False) == ["2"], "an interaction: no subset is red, each is asked alone"


def test_a_red_integration_test_among_28_members_is_found_in_a_dozen_runs_not_28():
    """The 00:34 batch named #5563 for target_facts after 21 minutes of serial alone runs (28 members, ~45 s each); halving names it in about 2 log2(28) runs."""
    import parity_squash as ps

    members = [str(n) for n in range(5500, 5528)]
    asked = []
    alone = []

    def red_with(subset):
        asked.append(len(subset))
        return "5507" in subset

    assert ps.red_members(members, red_with, lambda n: alone.append(n) or False) == ["5507"]
    assert len(asked) <= 2 * 5 + 1 and not alone, asked


# What run_tests.py printed for PROGRAMS on the tree of #4146 (a1d904596), 2026-10-24: 10 of 68 configurations, the 10 the 01:00 sweep counted (1004/1014).
FOUR_ONE_FOUR_SIX = """FAIL  c/memfuncs_runtime.c [-O2 -march=i486 -m32 -mabi=sysv]: line 1: want '0', got '56'
FAIL  c/regparm3_matrix_22.c: line 13: want '45840', got '11208'
FAIL  c/regparm3_matrix_31.c: line 3: want '-49', got '96'
FAIL  c/regparm3_matrix_4.c: line 7: want '653', got '2552'
FAIL  qb/bounds.bas: line 1: want 'local 4905  9  6  5', got 'error 9'
FAIL  qb/range_power.bas [-O1]: line 16: want '-8  .3333333333333333 error 5', got '-8  .3333333333333333 ok'
FAIL  qb/range_power.bas [-Os]: line 16: want '-8  .3333333333333333 error 5', got '-8  .3333333333333333 ok'
FAIL  examples/channels.nib: line 2: want 'open b', got 'open a'
FAIL  examples/level.nib: line 1: want '3 planes 3 nodes 5 faces, 62 bytes', got 'LEVEL.DAT is not a level'
FAIL  grep/grep.bas: line 1: want '4745', got 'Subscript out of range in line No line number in module GREP
68 programs: 58 pass, 0 known, 10 fail
"""


def test_the_set_covers_all_ten_wrong_outputs_of_4146_across_frontends():
    """The 21 C programs saw 3 of the 10; the QB, Nib and memfuncs programs saw the rest."""
    wrong = b.red_programs(FOUR_ONE_FOUR_SIX)
    assert wrong == ["bounds", "channels", "grep", "level", "memfuncs_runtime", "range_power", "regparm3_matrix_22", "regparm3_matrix_31", "regparm3_matrix_4"]
    assert set(wrong) <= set(b.PROGRAMS)
    assert FOUR_ONE_FOUR_SIX.count("\nFAIL") + 1 == 10


def test_a_red_that_is_green_on_the_second_run_refuses_nothing():
    """#5785 was refused for 23 wrong programs 100 s after the same tree ran 0 wrong (Open Watcom tree missing in one run): one red run is no proof."""
    import parity_squash as ps

    runs = iter([RED, GREEN])
    assert ps.pre_merge_behavioural(["crates/codegen/llrm-codegen/src/backend/machinesched.rs"], build=lambda: None, run=lambda: next(runs)) == []


def test_a_red_both_times_names_a_missing_open_watcom_tree(monkeypatch, capsys):
    import parity_squash as ps

    monkeypatch.setenv("HOME", "/nonexistent")
    assert ps.pre_merge_behavioural(["crates/codegen/llrm-codegen/src/backend/machinesched.rs"], build=lambda: None, run=lambda: RED)
    assert "tools/ow-fetch.sh" in capsys.readouterr().out


def test_paint_sun_and_the_shift_scan_fill_paths_are_in_the_tier_and_are_real_qbrt_programs():
    """x87's paint_sun was wrong output (a shared shift-count register, m32) and no stage ran it. The set is one table; qbrt_run takes no gfx_* program (it KeyError'd on the first real run), the
    pictures run through test_qbgfx, and every name is a tests/qbrt file."""
    qbrt, gfx = b.qbrt_set(), b.qbgfx_set()
    assert qbrt == ["paint_sun"] and len(gfx) == len(set(gfx)) == 6
    assert not [name for name in qbrt if name.startswith("gfx_")] and all(name.startswith("gfx_") for name in gfx)
    assert [name for name in [*qbrt, *gfx] if not (b.ROOT / "tests/qbrt" / f"{name}.bas").exists()] == []


def test_a_qbrt_program_that_does_not_pass_is_red_and_one_in_the_run_tests_part_is_not_read_as_qbrt():
    out = f"FAIL  c/shift_two_counts.c [x86-m32]: wrong\n{b.QBRT_HEADER}\nNOTPASS paint_sun m32 ok ok differs\nCOMPILE-FAIL gfx_getput1 -O2: x\nRESULT 5 of 14 pass\n"
    assert b.red_programs(out) == ["gfx_getput1", "paint_sun", "shift_two_counts"]
    gfx = f"{b.QBRT_HEADER}\nRESULT 2 of 2 pass\n{b.QBGFX_HEADER}\nFAILED tools/dosbatch/test_qbgfx.py::test_graphics_probe_has_no_pixel_different_from_bcom45[gfx_paint_sweep] - x\n"
    assert b.red_programs(gfx) == ["gfx_paint_sweep"]
    assert b.red_programs("NOTPASS before_the_header m32\n") == []


def test_a_qbrt_run_that_fails_with_no_program_named_is_red_not_silent(monkeypatch, tmp_path):
    """qbrt_run exiting nonzero with no NOTPASS line (a crash, a missing dosbox) must not read as a pass."""
    class Done:
        def __init__(self, code, out=""):
            self.returncode, self.stdout, self.stderr = code, out, ""

    calls = []
    monkeypatch.setattr(b.subprocess, "run", lambda argv, **kw: calls.append(argv) or (Done(0) if "run_tests.py" in " ".join(map(str, argv)) else Done(2, "Traceback: no dosbox\n")))
    assert b.red_programs(b.run_all(tmp_path, {})) == ["native@x86_32-linux", "native@x86_64-linux", "qbgfx", "qbrt"]
    assert any("qbrt_run.py" in " ".join(map(str, argv)) and "paint_sun" in argv for argv in calls)
    assert any("slow_dos" in argv and "[gfx_paint_sweep]" in " ".join(map(str, argv)) for argv in calls)


def test_the_tier_runs_on_existing_binaries_and_names_the_red_program(capsys, tmp_path):
    """The positive control the stage needs on real input: red on a head whose paint_sun fails, ok on the tip."""
    red = f"{b.QBRT_HEADER}\nNOTPASS paint_sun m32 ok ok byte 14 want 51 got 48\n"
    assert b.run_bins(tmp_path, run=lambda cwd, env: red) == 1 and "BEHAVIOURAL RED: paint_sun" in capsys.readouterr().out
    assert b.run_bins(tmp_path, run=lambda cwd, env: f"{b.QBRT_HEADER}\nRESULT 14 of 14 pass\n") == 0 and "behavioural: ok" in capsys.readouterr().out


def test_the_tier_on_binaries_without_the_pinned_clang_is_an_environment_fault_not_every_program_red(monkeypatch, capsys, tmp_path):
    """The first positive control read 29 programs red: llrm-cc refused every compile for want of LLRM_CLANG_M16. A missing environment is the gate's fault, not the programs'."""
    import parity_squash

    monkeypatch.delenv("LLRM_CLANG_M16", raising=False)
    monkeypatch.setattr(parity_squash, "with_pinned_clang", lambda env, root: None)
    assert b.run_bins(tmp_path, run=None) == 2
    out = capsys.readouterr().out
    assert out.startswith("environment fault:") and "LLRM_CLANG_M16" in out and "BEHAVIOURAL RED" not in out


def test_a_gfx_run_that_skipped_its_probes_is_red_not_ok(monkeypatch, tmp_path):
    """The first positive control printed `behavioural: ok` while all 7 probes were SKIPPED (they need -m slow_dos): a skip is not a pass."""
    class Done:
        def __init__(self, code, out=""):
            self.returncode, self.stdout, self.stderr = code, out, ""

    def fake(argv, **kw):
        text = " ".join(map(str, argv))
        if "test_qbgfx.py" in text:
            return Done(0, "ssssss\n6 skipped in 1.8s\n" if "slow_dos" not in text else "6 passed in 90s\n")
        return Done(0, "RESULT 2 of 2 pass\n")

    monkeypatch.setattr(b.subprocess, "run", fake)
    assert b.red_programs(b.run_all(tmp_path, {})) == []  # -m slow_dos is passed, so the probes run
    monkeypatch.setattr(b.subprocess, "run", lambda argv, **kw: Done(0, "6 skipped in 1.8s\n") if "test_qbgfx.py" in " ".join(map(str, argv)) else Done(0, "RESULT 2 of 2 pass\n"))
    assert b.red_programs(b.run_all(tmp_path, {})) == ["qbgfx"]


def test_a_native_cell_that_is_wrong_names_the_program_and_target_and_a_compile_fail_is_not_red():
    """The same tests/run/c programs as processes on the host: a shared shift-count register is allocator output on every x86 target, so a wrong host run is red without a DOS screen."""
    out = f"{b.NATIVE_HEADER}\nNATIVE-TARGET x86_64-linux\n('-O1', 'ok') 12\nCOMPILE-FAIL -O1 sysv_abi.c\nNATIVE-TARGET x86_32-linux\nWRONG        -O2 shift_two_counts.c\nTIMEOUT      -O1 call_keeps.c\nFAILED-NATIVE x86_64-linux\n"
    assert b.red_programs(out) == ["call_keeps@x86_32-linux", "native@x86_64-linux", "shift_two_counts@x86_32-linux"]


def test_the_native_run_names_the_programs_that_are_c_and_asks_each_host_target(monkeypatch, tmp_path):
    (tmp_path / "tests/run/c").mkdir(parents=True)
    (tmp_path / "tests/run/c/call_keeps.c").write_text("")
    calls = []

    class Done:
        returncode, stdout, stderr = 0, "", ""

    monkeypatch.setattr(b.subprocess, "run", lambda argv, **kw: calls.append(argv) or Done())
    text = b.run_native(tmp_path, {"LLRM_BIN": "/bins"})
    targets = [argv[argv.index("--target") + 1] for argv in calls]
    assert targets == b.native_targets() == ["x86_64-linux", "x86_32-linux"] and all(argv[argv.index("--only") + 1] == "call_keeps" for argv in calls)
    assert text.count("NATIVE-TARGET") == 2


def test_the_build_command_names_no_home_directory_and_runs_cargo_directly_without_a_slot_tool(monkeypatch):
    """The build slot was found at a fixed home-directory path in a tracked tool: LLRM_BUILDSLOT, then PATH, then cargo directly."""
    monkeypatch.delenv("LLRM_BUILDSLOT", raising=False)
    monkeypatch.setenv("PATH", "/nonexistent")
    assert b.build_command() == ["nice", "-n", "10", "cargo", "build", "--release", "-q", "--bins"]
    monkeypatch.setenv("LLRM_BUILDSLOT", "/opt/slot")
    assert b.build_command()[3:5] == ["/opt/slot", "cargo"]
    assert ".local/bin/buildslot" not in Path(b.__file__).read_text()
