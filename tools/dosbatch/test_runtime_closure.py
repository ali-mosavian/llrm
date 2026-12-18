"""The runtime objects a QB program links, at both targets: the linker takes whole objects, so an object that holds two
statements' entries links what each needs into a program that uses one.

varargs.asm held DIM's entries with CLOSE's and SCREEN's: a DIM linked the file and screen code, 5.6 KB of the 9.9 KB
of runtime code in bintree, sieve and nine more bench programs (2026-12-18). console.c, linked by every program, held
the bell, which linked the clock and the speaker: 624 B in every program."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402
import qb32  # noqa: E402
import qbbuild  # noqa: E402

PROGRAM = "n = 10\nDIM a(n)\nFOR i = 1 TO n\na(i) = i\nNEXT\nPRINT a(n)\nEND\n"


@pytest.fixture(scope="module")
def linked(tmp_path_factory) -> dict[str, set[str]]:
    """The runtime objects, by name, PROGRAM links at each target."""
    work = tmp_path_factory.mktemp("closure")
    source = work / "DIMONLY.BAS"
    source.write_text(PROGRAM)
    runtime = qbbuild.runtimes(work)
    found = {}
    for target in qbbuild.TARGETS:
        obj = work / f"dimonly.{target}.obj"
        done = subprocess.run(dosbatch.with_isel([str(dosbatch.BIN / "llrm-qb"), *qbbuild.compile_arguments(source, ("-O2",), target, obj)]), capture_output=True, text=True)
        assert done.returncode == 0, done.stderr[-400:]
        found[target] = {one.stem for one in qb32.closure(obj, runtime[target])}
    return found


@pytest.mark.parametrize("target", qbbuild.TARGETS)
def test_a_program_that_dims_and_prints_links_no_file_or_screen_code(linked, target):
    assert {"array", "blockdim"} <= linked[target], linked[target]
    assert not linked[target] & {"file", "screen", "cntext", "text", "key", "inkey", "blockclose", "blockscreen"}, linked[target]


@pytest.mark.parametrize("target", qbbuild.TARGETS)
def test_a_program_that_prints_to_standard_output_links_no_bell(linked, target):
    assert not linked[target] & {"bell", "tone", "clock"}, linked[target]
