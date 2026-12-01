"""A tool is its variable, else its executable on PATH; toolchain/tool-defaults names no machine path."""

import os
import stat
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tool_default  # noqa: E402

DEFAULTS = Path(__file__).resolve().parents[1] / "toolchain/tool-defaults"


def test_the_tracked_defaults_name_no_machine_path():
    """`$HOME/scratch/...` in a tracked file is one machine's layout: another machine read a path that is not there."""
    text = DEFAULTS.read_text()
    assert "$HOME" not in text and "/home/" not in text and "scratch" not in text and "~" not in text


def test_the_variable_wins_over_the_path(monkeypatch, tmp_path):
    monkeypatch.setenv("LLRM_PIN_CLANG", "/set/by/variable")
    assert tool_default.resolve("LLRM_PIN_CLANG") == "/set/by/variable"


def test_the_executable_on_path_is_found_when_the_variable_is_unset(monkeypatch, tmp_path):
    exe = tmp_path / "llrm-pin-clang"
    exe.write_text("#!/bin/sh\n")
    exe.chmod(exe.stat().st_mode | stat.S_IXUSR)
    monkeypatch.delenv("LLRM_PIN_CLANG", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    assert tool_default.resolve("LLRM_PIN_CLANG") == str(exe)


def test_neither_is_a_fault_naming_the_variable(monkeypatch, tmp_path):
    monkeypatch.delenv("LLRM_PIN_CLANG", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    with pytest.raises(SystemExit) as fault:
        tool_default.require("LLRM_PIN_CLANG")
    message = str(fault.value)
    assert message.startswith("environment fault:") and "LLRM_PIN_CLANG" in message and "put llrm-pin-clang on PATH" in message


def test_a_directory_tool_has_no_path_form(monkeypatch):
    monkeypatch.delenv("LLRM_ARM64_SYSROOT", raising=False)
    assert tool_default.resolve("LLRM_ARM64_SYSROOT") is None
    assert tool_default.hint("LLRM_ARM64_SYSROOT") == "set LLRM_ARM64_SYSROOT"


def test_collecting_the_tool_tests_needs_no_tool(tmp_path):
    """cc_cost resolved the pin clang when imported: with it unset and off PATH, `pytest` aborted collection (INTERNALERROR) and the runner refused the PR for every test of the changed tools."""
    root = Path(__file__).resolve().parents[1]
    tests = ["test_cc_cost.py", "test_elfsize.py", "test_external_flags_arm64.py", "test_slotscan.py", "test_llrmbin.py", "test_tool_default.py"]
    env = {"PATH": "/usr/bin:/bin", "HOME": str(tmp_path)}
    run = subprocess.run([sys.executable, "-m", "pytest", "--collect-only", "-q", *(f"tools/{name}" for name in tests)], cwd=root, env=env, capture_output=True, text=True)
    assert run.returncode == 0 and "environment fault" not in run.stdout + run.stderr, run.stdout[-800:] + run.stderr[-800:]


def fake_clang(directory, name, targets):
    """A clang that registers `targets` and nothing else."""
    exe = directory / name
    listing = "\\n".join(f"    {t} - {t}" for t in targets)
    exe.write_text(f'#!/bin/sh\necho "  Registered Targets:"\necho "{listing}"\n')
    exe.chmod(exe.stat().st_mode | stat.S_IXUSR)
    return exe


def test_an_x86_only_clang_is_no_arm64_clang(monkeypatch, tmp_path):
    """The runner's LLRM_PIN_CLANG lists x86 only: the arm64 probe took it and died in the compile (`unable to create target`), refused #11012 a fifth time."""
    x86 = fake_clang(tmp_path, "x86-clang", ["x86", "x86-64"])
    monkeypatch.setenv("LLRM_ARM64_CLANG", str(x86))
    monkeypatch.setenv("PATH", str(tmp_path))
    with pytest.raises(SystemExit) as fault:
        tool_default.require("LLRM_ARM64_CLANG")
    message = str(fault.value)
    assert message.startswith("environment fault:") and "LLRM_ARM64_CLANG" in message and "aarch64" in message


def test_the_path_clang_that_lists_the_target_is_the_arm64_clang(monkeypatch, tmp_path):
    clang = fake_clang(tmp_path, "clang", ["x86-64", "aarch64"])
    monkeypatch.delenv("LLRM_ARM64_CLANG", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    assert tool_default.require("LLRM_ARM64_CLANG") == str(clang)


def test_the_path_clang_without_the_target_is_a_fault_naming_the_variable(monkeypatch, tmp_path):
    fake_clang(tmp_path, "clang", ["x86-64"])
    monkeypatch.delenv("LLRM_ARM64_CLANG", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    with pytest.raises(SystemExit) as fault:
        tool_default.require("LLRM_ARM64_CLANG")
    assert "LLRM_ARM64_CLANG" in str(fault.value)


def test_the_arm64_probe_asks_for_an_arm64_clang_not_the_pin(monkeypatch, tmp_path):
    """test_external_flags_arm64 compiled for aarch64 with LLRM_PIN_CLANG: an x86-only pin reached the compile instead of a fault."""
    import test_external_flags_arm64 as probe

    x86 = fake_clang(tmp_path, "x86-clang", ["x86-64"])
    monkeypatch.setenv("LLRM_PIN_CLANG", str(x86))
    monkeypatch.delenv("LLRM_ARM64_CLANG", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    with pytest.raises(SystemExit) as fault:
        probe.pin()
    assert "LLRM_ARM64_CLANG" in str(fault.value)
    arm = fake_clang(tmp_path, "arm-clang", ["aarch64"])
    monkeypatch.setenv("LLRM_ARM64_CLANG", str(arm))
    assert probe.pin() == str(arm)
