"""root_env: a root run with a stale llc or a missing tool variable stops with `environment fault:` lines, not 9 red tests."""
from __future__ import annotations

import stat
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import parity_smoke  # noqa: E402
import root_env as re_  # noqa: E402


def llc(tmp_path: Path, stamp: str) -> Path:
    path = tmp_path / "llrm-llc"
    path.write_text(f"#!/bin/sh\necho llrm-llc {stamp}\n")
    path.chmod(path.stat().st_mode | stat.S_IEXEC)
    return path


def full_env(tmp_path: Path, stamp: str) -> dict[str, str]:
    tool = tmp_path / "tool"
    tool.mkdir(exist_ok=True)
    return {**dict.fromkeys(re_.REQUIRED, str(tool)), "LLRM_LLC": str(llc(tmp_path, stamp))}


def test_a_complete_env_with_a_fresh_llc_has_no_fault(tmp_path):
    assert re_.faults(full_env(tmp_path, "abc1234567"), "abc1234567") == []


def test_an_llc_built_from_another_commit_is_an_environment_fault(tmp_path):
    """m64-b's 6 tip reds were a target/debug llrm-llc `cargo test` does not rebuild: all passed fresh."""
    (line,) = re_.faults(full_env(tmp_path, "0000000000"), "abc1234567")
    assert line.startswith(parity_smoke.env_fault_prefix()) and "LLRM_LLC" in line and "cargo build --workspace --bins" in line


def test_a_missing_variable_and_a_variable_naming_nothing_are_each_named(tmp_path):
    env = full_env(tmp_path, "abc1234567")
    del env["LLRM_CLANG_M16"]
    env["LLRM_PIN_CLANG"] = str(tmp_path / "nowhere")
    said = "\n".join(re_.faults(env, "abc1234567"))
    assert "LLRM_CLANG_M16 is unset" in said and "LLRM_PIN_CLANG=" in said and "does not exist" in said


def test_a_dirty_or_absent_llc_is_a_fault(tmp_path):
    env = full_env(tmp_path, "abc1234567+dirty")
    assert any("with changes" in line for line in re_.faults(env, "abc1234567"))
    env["LLRM_LLC"] = str(tmp_path / "absent")
    assert any("does not exist" in line for line in re_.faults(env, "abc1234567"))
