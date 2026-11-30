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
