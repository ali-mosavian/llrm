"""fib built for each target (x86-m16 real, x86-m32 flat) prints what BCOM45 prints.

#11017 reserved the call argument area in frames that cannot hold it at the stack top: `$QB$MAIN` has no prologue and
`FIB` pushes its registers below its locals, so each argument stored at [esp] overwrote a return address or a saved
register (DOS/32A exception 06h, byte 1 "want 54 got 68").
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402
import qbrt_programs  # noqa: E402


def test_fib_prints_what_bcom45_prints_on_each_target(tmp_path):
    if not dosbatch.QB45.is_dir():
        pytest.skip("QB45_DIR is unavailable")
    source = dosbatch.ROOT / "bench" / "fib" / "fib.bas"
    for target, result in qbrt_programs.differential({"fib": source}, tmp_path)["fib"].items():
        assert result.candidate.status == "ok", f"{target}: {result.candidate.detail}"
        assert result.difference == "", f"{target}: {result.difference}"
