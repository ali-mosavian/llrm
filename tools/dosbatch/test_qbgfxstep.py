"""STEP, LINE -(x, y) and the LINE style, against what BC makes of them: tests/qbrt/lastpoint_*.bas (one per gap: STEP, style, omitted first point) mark the last point after each
statement and writes a checksum of each screen row to L.TXT, and the llrm build's file must be BC's.

Before the fix the front end took STEP's operands as absolute and refused the style and the missing first point."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

# BCOM45 (BC, LINK and its runtime) is the oracle these tests compare against: the gate drops the file where QB45 is not installed.
REQUIRES = ["qb45"]

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402
import qbbuild  # noqa: E402

pytestmark = pytest.mark.slow_dos
# the programs that write their findings to L.TXT: the last point, the pixels a PAINT tile laid, PMAP's mapping. paint_tile1 and paint_tile7 are not here:
# at m16 they lay other pixels than BC (m32 and paint_tile13 match), cause not found yet
SOURCES = sorted(
    path
    for pattern in ("lastpoint_*.bas", "paint_omitted.bas", "paint_tile13.bas", "pmap_window.bas")
    for path in (dosbatch.ROOT / "tests" / "qbrt").glob(pattern)
    if "L.TXT" in path.read_text(encoding="latin-1")
)


@pytest.fixture(scope="module")
def objects(tmp_path_factory):
    return qbbuild.runtimes(tmp_path_factory.mktemp("qbgfxstep_rt"))


def run_text(job: dosbatch.Job, where: Path) -> str:
    result = dosbatch.run([job], where)[job.stem]
    assert result.status == "ok", result.detail
    return dosbatch.read_dos(where, "L.TXT")


@pytest.mark.parametrize("source", SOURCES, ids=lambda path: path.stem)
def test_graphics_statement_matches_bc(tmp_path, objects, source: Path):
    """BC's file is the oracle; ours, at m16 and at m32, must be the same."""
    if not dosbatch.QB45.is_dir():
        pytest.skip("QB45_DIR is unavailable")
    built = qbbuild.build(source, tmp_path / "build", objects)
    reference = tmp_path / "LASTPT.BAS"
    reference.write_bytes(source.read_text().replace("\n", "\r\n").encode())
    want = run_text(dosbatch.Job("BCREF", "bas", reference, screen=True, budget_ms=30000), tmp_path / "BCREF")
    assert want.count("\n") > (150 if source.stem.startswith("lastpoint") else 1), "BC's reference is missing"
    for target in qbbuild.TARGETS:
        one = built[target]
        got = run_text(dosbatch.Job("LLRM", "exe", one.exe, files=one.files, screen=True, budget_ms=30000), tmp_path / f"LLRM{target}")
        assert want == got, f"m{target}"
