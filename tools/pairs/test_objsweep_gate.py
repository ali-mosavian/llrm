"""The gate's objects leg: a leg passes on the changes it lists and on nothing else."""
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import objsweep_gate as gate


def line(changed=0, identical=140, both=2, one=0, cells=142):
    return f"objsweep --isel=dag old a new b: {changed} objects changed (m64, O2,Os); {identical} identical, {both} failed on both sides, {one} failed on one side of {cells}"


def test_a_leg_with_no_change_and_no_listing_passes():
    assert gate.verdict("m64", line(), {}) is None


def test_a_change_nobody_listed_fails():
    """A refactor that moved 57 m64 objects passed because the sweep was never run over m64."""
    assert "57 objects changed, 0 expected" in gate.verdict("m64 debug", line(changed=57, identical=83), {})


def test_a_listed_change_passes_and_a_different_count_fails():
    expected = {"m64 debug": {"changed": 57, "why": "entry values"}}
    assert gate.verdict("m64 debug", line(changed=57, identical=83), expected) is None
    assert "58 objects changed, 57 expected" in gate.verdict("m64 debug", line(changed=58, identical=82), expected)


def test_a_leg_that_compiled_little_proves_nothing():
    """Half the compiles failing on both sides is not a pass: they are neither identical nor changed."""
    assert "only 20 of 142" in gate.verdict("m32", line(identical=20, both=122), {})


def test_an_object_compiled_on_one_side_fails():
    assert "one side only" in gate.verdict("m32", line(one=1, identical=139), {})


def test_a_seeded_bad_object_is_caught():
    """The control: one flipped byte must be a different object, and a leg that saw it must fail."""
    assert gate.seeded(b"\x7fELF\x01\x02") is None


def test_the_m16_clang_on_path_reaches_llrm_cc(tmp_path, monkeypatch):
    """Without LLRM_CLANG_M16 every m16 cell failed on both sides: the m16 legs measured nothing. The clang is the one on PATH that lists the m16 target."""
    import llrmbin
    import tool_default

    target = tool_default.entries()["LLRM_CLANG_M16"][2]
    exe = tool_default.entries()["LLRM_CLANG_M16"][0]
    clang = tmp_path / exe
    clang.write_text(f"#!/bin/sh\necho '    {target}  - m16'\n")
    clang.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}{os.pathsep}{os.environ['PATH']}")
    monkeypatch.delenv("LLRM_CLANG_M16", raising=False)
    assert llrmbin.cc_environment()["LLRM_CLANG_M16"] == str(clang)


def test_every_target_objsweep_compiles_has_a_gate_leg_or_a_named_reason():
    """The gate swept m16, m32 and m64 only: a change to arm64's Mach-O or ELF bytes (or its -g sections) passed the objects step unseen."""
    import objsweep

    legs = {leg for leg, _, _ in gate.LEGS}
    for target in objsweep.FLAGS:
        if target in gate.PENDING:
            assert gate.PENDING[target].strip(), target
            continue
        assert target in legs, target
        assert (f"{target} debug" in legs) == (target in objsweep.DEBUG_LEGS), target


def test_a_head_with_the_compilers_sources_of_its_base_is_not_swept(tmp_path, monkeypatch):
    """A tools-only branch swept its compiler against itself: every leg died on VOID PAIR (1274 s of builds first, and an earlier PASS read as evidence)."""
    run = lambda *a: subprocess.run(["git", "-C", str(tmp_path), *a], check=True, capture_output=True)
    run("init", "-q"); run("config", "user.email", "a@b"); run("config", "user.name", "a")
    (tmp_path / "crates").mkdir(); (tmp_path / "crates/a.rs").write_text("1"); (tmp_path / "tools.py").write_text("1")
    run("add", "."); run("commit", "-qm", "base")
    base = run("rev-parse", "HEAD").stdout.decode().strip()
    (tmp_path / "tools.py").write_text("2"); run("commit", "-qam", "tools only")
    monkeypatch.setattr(gate, "ROOT", tmp_path)
    assert gate.same_compiler(base)
    (tmp_path / "crates/a.rs").write_text("2"); run("commit", "-qam", "compiler")
    assert not gate.same_compiler(base)


def test_a_skipped_step_exits_with_the_gates_skipped_code_not_zero(monkeypatch, capsys):
    """A skip that exited 0 would be counted ok in the gate summary, a PASS that swept nothing."""
    import llrmbin
    import measure

    monkeypatch.setattr(llrmbin, "cc_environment", lambda: {})
    monkeypatch.setattr(subprocess, "run", lambda *a, **k: subprocess.CompletedProcess(a, 0, "x\n", ""))
    monkeypatch.setattr(measure, "base_of", lambda *a: "b" * 40)
    monkeypatch.setattr(measure, "base_with_cc", lambda *a: "b" * 40)
    monkeypatch.setattr(gate, "same_compiler", lambda *a: True)
    assert gate.main() == 77 == gate.SKIPPED
    assert "SKIPPED: no crates diff" in capsys.readouterr().out
