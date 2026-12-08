import json
import os
import subprocess
import tempfile
from pathlib import Path

RUNCELLS = os.environ.get("RUNCELLS_SH", str(Path(__file__).with_name("runcells.sh")))


def test_a_program_that_cannot_be_built_fails_the_run_and_names_its_cell():
    """The 2026-11-09 matrix had 9 blank cells: a parallel driver swallowed each failed variant and exited 0, so the table read as complete."""
    with tempfile.TemporaryDirectory() as work:
        env = dict(os.environ, VSGCC_WORK=work)
        run = subprocess.run(["bash", RUNCELLS, f"{work}/out.jsonl", "no_such_program_xyz"], capture_output=True, text=True, env=env)
        assert run.returncode != 0
        assert "FAILED no_such_program_xyz" in run.stdout


def test_a_call_without_programs_is_a_usage_error():
    run = subprocess.run(["bash", RUNCELLS, "/dev/null"], capture_output=True, text=True)
    assert run.returncode == 2


def ours_variants(target):
    """The llrm variants runcells.sh asks the harness for at `target`, with the build and the harness faked."""
    with tempfile.TemporaryDirectory() as tree:
        here = Path(tree, "crates/target/m32/vsgcc")
        here.mkdir(parents=True)
        (here / "runcells.sh").write_text(Path(RUNCELLS).read_text())
        (here / "build.sh").write_text("exit 0\n")
        uv = Path(tree, "uv")
        uv.write_text('#!/bin/sh\nfor v; do :; done\necho "{\\"variant\\": \\"$v\\"}"\n')
        uv.chmod(0o755)
        env = dict(os.environ, PATH=f"{tree}:{os.environ['PATH']}", VSGCC_TARGET=target)
        out = Path(tree, "out.jsonl")
        subprocess.run(["bash", str(here / "runcells.sh"), str(out), "p"], check=True, env=env)
        return [v for v in (json.loads(line)["variant"] for line in out.read_text().splitlines()) if v.startswith("llrm")]


def test_an_elf_target_row_runs_its_elf_variants():
    """At x86_32-linux the OMF variants were run, so ELF objects went to the OMF linker: KeyError '_main', no 16-byte reading."""
    assert ours_variants("x86_32-linux") == ["llrmElfO1", "llrmElfO2", "llrmElfO3", "llrmElfOs"]
    assert ours_variants("x86_32-wat") == ["llrmO1", "llrm", "llrmO3", "llrmOs"]
