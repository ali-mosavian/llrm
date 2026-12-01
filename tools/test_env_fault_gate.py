"""A test that reports `environment fault:` (a missing binary or variable of the gate's machine) is refused as the gate's fault, naming what is missing, never as the batch's failure.
The prefix is written once, in crates/driver/llrm-cc/tests/common/env_fault.rs, and the runner reads it from there."""

import re
from pathlib import Path

import parity_smoke
import parity_squash as ps

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "crates/driver/llrm-cc/tests/common/env_fault.rs"
FAULT = "environment fault: /t/debug/llrm-wasm-llc is missing; build it with `cargo build --workspace --bins`"


def test_the_runner_reads_the_prefix_from_the_one_place_that_writes_it():
    written = re.search(r'pub const PREFIX: &str = "([^"]+)";', SOURCE.read_text())[1]
    assert parity_smoke.env_fault_prefix() == written == "environment fault:"


def test_no_test_source_copies_the_prefix():
    """A copied string drifts: the reporter says one thing and the runner looks for another, and the fault reads as a code failure again."""
    copies = [
        str(path.relative_to(ROOT))
        for path in (ROOT / "crates").rglob("*.rs")
        if path != SOURCE and path.name != "env_fault.rs" and "environment fault:" in path.read_text(errors="replace")
    ]
    assert copies == []


def test_a_test_that_reports_an_environment_fault_is_refused_as_the_gates_fault(monkeypatch):
    """wasm_store_run_lsr with llrm-wasm-llc unbuilt was refused as `the batch fails wasm_store_run_lsr`: its author was sent to debug code that was right."""
    monkeypatch.setitem(parity_smoke.CAUSES, "integration llrm-cc::wasm_store_run_lsr", FAULT)
    line = ps.refused_tests_line(["integration llrm-cc::wasm_store_run_lsr"], {})
    assert "the batch fails" not in line
    assert "the gate" in line and "llrm-wasm-llc is missing" in line and "cargo build --workspace --bins" in line


def test_a_code_failure_beside_a_fault_is_still_the_batchs(monkeypatch):
    monkeypatch.setitem(parity_smoke.CAUSES, "integration llrm-cc::a", FAULT)
    monkeypatch.setitem(parity_smoke.CAUSES, "integration llrm-cc::b", "the even step falls through")
    line = ps.refused_tests_line(["integration llrm-cc::a", "integration llrm-cc::b"], {})
    assert "the batch fails integration llrm-cc::b" in line and "integration llrm-cc::a" not in line.split("the batch fails")[1]


def test_an_environment_fault_is_no_failed_unit_and_names_no_pr(monkeypatch):
    """A fault-only batch counted its fault test in `failed_units` and blamed it on the batch's PRs: the false blame behind the llrm-cc refusals."""
    monkeypatch.setitem(parity_smoke.CAUSES, "unit llrm-cc::wasm_store_run_lsr", FAULT)
    monkeypatch.setitem(parity_smoke.CAUSES, "unit llrm-cc::models", "assertion failed")
    assert ps.batch_failures(["unit llrm-cc::wasm_store_run_lsr"]) == []
    assert ps.batch_failures(["unit llrm-cc::wasm_store_run_lsr", "unit llrm-cc::models"]) == ["unit llrm-cc::models"]


def test_a_batch_whose_only_failure_is_a_fault_blames_no_pr_and_asks_for_a_retry(monkeypatch, capsys):
    """The runner's decision for a failed test stage, driven as the batch drives it: the fault leaves `failed_units` empty (so no PR is offending), the blame is asked about nothing, RETRY is printed."""
    monkeypatch.setitem(parity_smoke.CAUSES, "unit llrm-cc::wasm_store_run_lsr", FAULT)
    units, blamed = set(), []
    assert ps.refuse_failed_tests(["unit llrm-cc::wasm_store_run_lsr"], lambda: {}, units, blamed.extend) is False
    out = capsys.readouterr().out
    assert units == set() and blamed == []
    assert "a gate fault, not the batch's" in out and ps.RETRY in out and "the batch fails" not in out


def test_a_code_failure_beside_a_fault_still_blames_and_never_retries(monkeypatch, capsys):
    monkeypatch.setitem(parity_smoke.CAUSES, "unit llrm-cc::a", FAULT)
    monkeypatch.setitem(parity_smoke.CAUSES, "unit llrm-cc::b", "assertion failed")
    units, blamed = set(), []
    ps.refuse_failed_tests(["unit llrm-cc::a", "unit llrm-cc::b"], lambda: {}, units, blamed.extend)
    assert units == {"unit llrm-cc::b"} and blamed == ["unit llrm-cc::b"] and ps.RETRY not in capsys.readouterr().out


def test_every_test_stage_of_the_batch_refuses_through_the_one_function():
    """merge_batch needs gh, git and cargo and cannot run in a unit test; its four test stages must not count failures themselves."""
    source = Path(ps.__file__).read_text()
    batch = source[source.index("def merge_batch("):]
    assert batch.count("return refuse_tests(new)") == 4 and "failed_units.update(new)" not in batch


TOOL_FAULT_OUTPUT = [
    "E   SystemExit: environment fault: uv is not on PATH; install it or set LLRM_UV",
    "FAILED tools/test_row_exit.py::test_a_good_build - SystemExit: environment fault: uv is not on PATH; install it or set LLRM_UV",
    "1 failed in 0.4s",
]


def test_a_pytest_output_whose_only_failures_are_faults_is_a_fault():
    """#11012 was refused as "tools tests" on a SystemExit whose whole text was `environment fault:`; the stage printed REFUSED and held the PR."""
    assert ps.only_environment_faults(TOOL_FAULT_OUTPUT).startswith("environment fault: uv")
    assert ps.only_environment_faults([*TOOL_FAULT_OUTPUT, "E   AssertionError: want 1"]) is None
    assert ps.only_environment_faults(["1 passed"]) is None


def test_a_tool_tests_failure_that_is_only_a_fault_prints_retry_and_holds_nothing(monkeypatch, capsys):
    """The stage's refusal goes through refuse_failed_tests with its own line: RETRY, no failed unit, no blame."""
    monkeypatch.setitem(parity_smoke.CAUSES, "tools tests", ps.only_environment_faults(TOOL_FAULT_OUTPUT))
    units, blamed = set(), []
    assert ps.refuse_failed_tests(["tools tests"], {}, units, blamed.extend, line="REFUSED: the batch fails the tests of the tools it changes: x") is False
    out = capsys.readouterr().out
    assert "RETRY" in out and units == set() and blamed == []


def test_a_tool_tests_failure_with_a_code_failure_still_holds_and_blames(monkeypatch, capsys):
    monkeypatch.setitem(parity_smoke.CAUSES, "tools tests", "an assertion")
    units, blamed = set(), []
    ps.refuse_failed_tests(["tools tests"], {}, units, blamed.extend, line="REFUSED: the batch fails the tests of the tools it changes: x")
    assert units == {"tools tests"} and blamed == ["tools tests"] and "RETRY" not in capsys.readouterr().out


def test_the_tool_tests_and_build_stages_refuse_through_the_one_function():
    source = Path(ps.__file__).read_text()
    batch = source[source.index("def merge_batch("):]
    assert "return refuse_tool_tests(" in batch and 'refuse_if_environment_fault("build"' in batch
    assert 'failed_units.add("tools tests")' not in batch


def test_the_tool_tests_fill_unset_tool_vars_from_runner_env_and_print_names_only(tmp_path, monkeypatch, capsys):
    """#11012 was refused four times on tool vars the tests read from runner.env's keys, which conftest scrubbed and a launch path did not export."""
    import tool_env

    runner = tmp_path / "runner.env"
    runner.write_text("LAND_FAST=1\nLLRM_PIN_CLANG=/opt/secret/clang\nexport GCC_M68K='/opt/gcc'\nLLRM_CLANG_M16=/already\n")
    for name in tool_env.TOOL_VARS:
        monkeypatch.delenv(name, raising=False)
    monkeypatch.setenv("LLRM_CLANG_M16", "/set-by-the-launch")
    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    monkeypatch.setattr(ps, "tool_tests_for", lambda files, root=None: ["tools/test_x.py"])
    seen = {}

    def run(argv, **kwargs):
        seen.update(kwargs["env"])
        return type("Done", (), {"returncode": 0, "stdout": "", "stderr": ""})()

    assert ps.tool_test_failures(["tools/x.py"], run=run, ensure=lambda: None) == []
    assert seen["LLRM_PIN_CLANG"] == "/opt/secret/clang" and seen["GCC_M68K"] == "/opt/gcc"
    assert seen["LLRM_CLANG_M16"] == "/set-by-the-launch", "a variable already set is kept"
    assert "LAND_FAST" not in seen or seen.get("LAND_FAST") != "1" or "LAND_FAST" in __import__("os").environ
    out = capsys.readouterr().out
    assert "tool-tests: tool vars: present" in out and "LLRM_PIN_CLANG" in out and "missing LLRM_CLANG_M68K" in out
    assert "/opt/secret" not in out, "values are never printed"


def test_conftest_keeps_the_tool_vars_when_it_scrubs_the_runners_keys(tmp_path):
    """The scrub popped every runner.env key, the tool vars among them: a test that needs a clang saw `environment fault:`."""
    import subprocess
    import sys

    here = Path(__file__).resolve().parent
    probe = tmp_path / "test_probe.py"
    probe.write_text("import os\n\ndef test_probe():\n    assert os.environ.get('LLRM_PIN_CLANG') == '/x' and 'GRACE' not in os.environ\n")
    (tmp_path / "conftest.py").write_text((here / "conftest.py").read_text())
    (tmp_path / "tool_env.py").write_text((here / "tool_env.py").read_text())
    env = {**__import__("os").environ, "RUNNER_ENV_KEYS": "LLRM_PIN_CLANG GRACE", "LLRM_PIN_CLANG": "/x", "GRACE": "0"}
    done = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", str(probe)], cwd=tmp_path, env=env, capture_output=True, text=True)
    assert done.returncode == 0, done.stdout[-500:]


TRUNCATED_FAULT_OUTPUT = [
    "E       SystemExit: environment fault: llrm-cc not found; set LLRM_ARM64_CC or build the bin",
    "FAILED tools/test_external_flags_arm64.py::test_a - SystemExit: enviro...",
    "1 failed in 0.3s",
]


def test_a_pytest_summary_line_cut_short_does_not_hide_the_fault():
    """pytest -q cuts the `FAILED ... - message` line to the terminal width (`SystemExit: enviro...`): the prefix was gone, the line counted as a code failure, and #11012 was refused
    for a missing llrm-cc instead of printing RETRY."""
    assert ps.only_environment_faults(TRUNCATED_FAULT_OUTPUT).startswith("environment fault: llrm-cc")
    assert ps.only_environment_faults([*TRUNCATED_FAULT_OUTPUT, "E       assert 1 == 2"]) is None


def test_the_tool_tests_find_llrm_cc_on_the_path_of_the_batchs_release_bins(monkeypatch, tmp_path):
    """The stage's PATH had no llrm-cc and no LLRM_ARM64_CC, so a test that needs our compiler exited on a fault; the freshly built release dir is put on PATH once, in the stage."""
    (tmp_path / "llrm-cc").write_text("#!/bin/sh\n")
    (tmp_path / "llrm-cc").chmod(0o755)
    monkeypatch.setenv("PARITY_BIN", str(tmp_path))
    monkeypatch.setenv("PATH", "/usr/bin")
    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    monkeypatch.setattr(ps, "tool_tests_for", lambda files, root=None: ["tools/test_x.py"])
    seen = {}

    def run(argv, **kwargs):
        seen.update(kwargs["env"])
        return type("Done", (), {"returncode": 0, "stdout": "", "stderr": ""})()

    assert ps.tool_test_failures(["tools/x.py"], run=run, ensure=lambda: None) == []
    import shutil

    assert shutil.which("llrm-cc", path=seen["PATH"]) == str(tmp_path / "llrm-cc")
    assert seen["PATH"].endswith("/usr/bin"), "the rest of PATH is kept"


BARE_FAULT_OUTPUT = [  # sq-11087.log: pytest.fail(..., pytrace=False) prints the message with no `E` prefix
    "___ test_the_trial_costs_at_most_one_percent_of_the_largest_qb_module_at_os ____",
    "environment fault: QB_TREE is not set",
    "=========================== short test summary info ============================",
    "FAILED tools/analysis/test_combiner_trial_cost.py::test_the_trial_costs_at_most_one_percent_of_the_largest_qb_module_at_os - Failed: environment fault: QB_TREE is n...",
    "!!!!!!!!!!!!!!!!!!!!!!!!!! stopping after 1 failures !!!!!!!!!!!!!!!!!!!!!!!!!!!",
    "1 failed, 12 passed in 3.1s",
]


def test_a_fault_reported_without_an_e_prefix_is_still_a_fault():
    """#11087 was refused again after #11095: `pytest.fail(..., pytrace=False)` prints a bare `environment fault:` line, so no E line existed and the cut summary line decided: REFUSED, not RETRY."""
    assert ps.only_environment_faults(BARE_FAULT_OUTPUT) == "environment fault: QB_TREE is not set"
    assert ps.only_environment_faults([*BARE_FAULT_OUTPUT[:3], "FAILED tools/x.py::test_b - AssertionError: want 1", *BARE_FAULT_OUTPUT[4:]]) is None, "a failing test that is no fault stays the batch's"
    assert ps.only_environment_faults([BARE_FAULT_OUTPUT[1], "FAILED tools/x.py::test_a - Failed: environment fault: QB_TREE is n...", "FAILED tools/x.py::test_b - Failed: environment fault: PIN_BIN is not set"]) is None, "two failures and one fault line: one is not one"


def test_the_tool_tests_keep_the_fault_line_whatever_the_tail_is(monkeypatch, tmp_path):
    """The stage kept the E lines and the last 6 lines: a bare fault line far above the tail never reached the classifier."""
    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    monkeypatch.setattr(ps, "tool_tests_for", lambda files, root=None: ["tools/test_x.py"])
    text = "\n".join(["environment fault: QB_TREE is not set", *[f"filler {n}" for n in range(30)], "FAILED tools/x.py::t - Failed: environment fault: QB_TREE is n...", "1 failed in 1s"])
    done = type("Done", (), {"returncode": 1, "stdout": text, "stderr": ""})()
    got = ps.tool_test_failures(["tools/x.py"], run=lambda *a, **k: done, ensure=lambda: None)
    assert ps.only_environment_faults(got) == "environment fault: QB_TREE is not set", got


def test_the_trial_cost_test_is_gate_only_so_a_landing_never_runs_it(monkeypatch, tmp_path):
    """#11087's test needs QB_TREE, PIN_BIN and LLRM_BIN: the landing stage has none, and the entry cannot ride in #11087 itself (the runner reads this file from release/next)."""
    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    monkeypatch.setattr(ps, "tool_tests_for", lambda files, root=None: ["tools/analysis/test_combiner_trial_cost.py"])
    seen = []
    done = type("Done", (), {"returncode": 0, "stdout": "", "stderr": ""})()
    ps.tool_test_failures(["tools/x.py"], run=lambda argv, **k: seen.append(argv) or done, ensure=lambda: None)
    assert "--deselect=analysis/test_combiner_trial_cost.py::test_the_trial_costs_at_most_one_percent_of_the_largest_qb_module_at_os" in seen[0]
