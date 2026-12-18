"""qbsizes.py and qbcodedata.py, the size tables of the real-mode QB runtime against BCOM45's.

Both crashed from 2026-10-12 to 2026-12-18: they passed differential_batch an archive where it had come to take candidates by
target (`'PosixPath' object has no attribute 'items'`), so no QB-DOS size table could be run."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402

HERE = Path(__file__).parent
PROGRAM = "FOR i = 1 TO 3\nPRINT i * i\nNEXT\nEND\n"


def tool(name: str, work: Path) -> list[str]:
    if not dosbatch.DOSBOX.exists():
        pytest.skip("DOSBox-X is unavailable")
    source = work / "SQUARES.BAS"
    source.write_text(PROGRAM)
    done = subprocess.run([sys.executable, str(HERE / name), "--work", str(work / "w"), str(source)], capture_output=True, text=True)
    assert done.returncode == 0, done.stderr[-2000:]
    return [line for line in done.stdout.splitlines() if line.startswith("SQUARES")]


def test_qbsizes_prints_a_program_s_linked_sizes_and_that_both_outputs_agree(tmp_path):
    (row,) = tool("qbsizes.py", tmp_path)
    _, bcom45, llrm, _, verdict = row.split()
    assert int(bcom45) > 0 and int(llrm) > 0
    assert verdict == "identical"


def test_qbcodedata_prints_a_program_s_code_in_every_column(tmp_path):
    (row,) = tool("qbcodedata.py", tmp_path)
    cells = [cell.split() for cell in row.split("|")[1:]]
    assert len(cells) == 4
    assert all(int(code) > 0 for code, _, _ in cells), row
