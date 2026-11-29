"""`LLRM_BIN=<dist> python -m pytest tools/test_data_alignment.py`

A dword is read whole only where its address is a multiple of 4: the 486 adds 3 clocks to each read that crosses one. The data
segment starts where the code ends, so its dword items stay aligned whatever the code's size only where the segment says so."""

import os
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(Path(__file__).parent / "dosbatch"))
sys.path.insert(0, str(Path(__file__).parents[1] / "crates/target/llrm-x86-m16/bench"))

try:
    import icount
except ImportError as why:  # the emulator's module (unicorn) is not installed
    pytest.skip(f"skipped test_data_alignment: unicorn is missing: {why}", allow_module_level=True)
try:
    import dosbatch
    import llrmbin
    import sizes
except SystemExit as why:  # stale or missing binaries: a failure, not a skip that reads as green
    raise RuntimeError(str(why)) from None

PROGRAM = """extern void report(long);
char tag = 1;
long table[8] = {1, 2, 3, 4, 5, 6, 7, 8};
int main(void){ long s = tag; int i; for (i = 0; i < 8; i++) s += table[i]; report(s); return 0; }
"""
ZEROED = """extern void report(long);
char tag = 1;
long acc[8];
int main(void){ long s = tag; int i; for (i = 0; i < 8; i++) acc[i] = i; for (i = 0; i < 8; i++) s += acc[i]; report(s); return 0; }
"""
POOLED = """extern void report(long);
short tag[2] = {3, 0};
int main(void){ float f = tag[0]; int i; for (i = 0; i < 10; i++) f = f * 1.37f; report((long)f); return 0; }
"""
# Two bytes of code in a segment of their own: everything the linker places after the code moves by 2.
PAD = ".model medium\n.code\n    nop\n    nop\nend\n"


def misaligned(work: Path, level: str, padded: bool, program: str = PROGRAM) -> tuple[int, str]:
    (work / "t.c").write_text(program)
    obj, exe = work / "t.obj", work / "t.exe"
    include = ["-I", str(dosbatch.c_include(dosbatch.REAL_MODE, work))]
    command = [str(dosbatch.BIN / "llrm-cc"), f"-{level}", *llrmbin.c_args(16)[1:], "--target=x86_16-dos", "-c", *include, str(work / "t.c"), "-o", str(obj)]
    subprocess.run(command, env={**os.environ, **llrmbin.cc_environment()}, check=True, capture_output=True)
    after = ()
    if padded:
        (work / "pad.asm").write_text(PAD)
        dosbatch.assemble(work / "pad.asm", work / "pad.obj")
        after = (work / "pad.obj",)
    dosbatch.link_target(dosbatch.REAL_MODE, obj, exe, work, work / "t.map", defines=dosbatch.entry_defines(dosbatch.REAL_MODE, None), objects_after=after)
    run = icount.run(exe, None, work, whole=True)
    return run.region.misaligned, run.output.decode("latin1").strip()


@pytest.mark.parametrize("level", ["O1", "O2"])
def test_two_more_bytes_of_code_misaligned_every_dword_the_data_segment_holds(tmp_path, level):
    """The `long` table was aligned 2 and its segment word-aligned: the data started 2 B later past a code
    size of 2 mod 4, and each dword read paid 3 clocks (sfm16_float_i2f/c O1 +10.7%, 0 -> 400 misaligned, from a 2 B smaller start-up)."""
    (tmp_path / "a").mkdir()
    (tmp_path / "b").mkdir()
    plain, padded = misaligned(tmp_path / "a", level, False), misaligned(tmp_path / "b", level, True)
    assert plain[1] == padded[1] == "37"
    assert (plain[0], padded[0]) == (0, 0)


def test_at_os_two_more_bytes_of_code_misaligned_the_zero_longs_whose_alignment_costs_no_byte(tmp_path):
    """-Os skipped the raise to the emitted alignment outright, even for zero data the image stores no byte of: the `long` array in
    _BSS kept 2 and moved with the code before it."""
    (tmp_path / "a").mkdir()
    (tmp_path / "b").mkdir()
    plain, padded = misaligned(tmp_path / "a", "Os", False, ZEROED), misaligned(tmp_path / "b", "Os", True, ZEROED)
    assert plain[1] == padded[1] == "29"
    assert (plain[0], padded[0]) == (0, 0)


@pytest.mark.parametrize("level", ["O1", "O2"])
def test_two_more_bytes_of_code_misaligned_a_float_constant_its_pool_had_put_on_a_dword_offset(tmp_path, level):
    """A pool entry already on a dword offset asked for no `align`, so its segment stayed word-aligned and the offset was an address
    only by luck: the constant moved with the code before it (sfm16 and nib float cells, `fmul dword` misaligned). Not at -Os, where
    raising the segment costs linked bytes (oversight, 2026-11-29)."""
    (tmp_path / "a").mkdir()
    (tmp_path / "b").mkdir()
    plain, padded = misaligned(tmp_path / "a", level, False, POOLED), misaligned(tmp_path / "b", level, True, POOLED)
    assert plain[1] == padded[1] == "69"
    assert plain[0] == padded[0]  # the runtime's own stack reads are the same in both


def compiled(work: Path, source: str, *flags: str) -> Path:
    (work / "t.c").write_text(source)
    out = work / ("t.s" if "-S" in flags else "t.obj")
    include = ["-I", str(dosbatch.c_include(dosbatch.REAL_MODE, work))]
    command = [str(dosbatch.BIN / "llrm-cc"), "-Os", *llrmbin.c_args(16)[1:], "--target=x86_16-dos", *flags, *include, str(work / "t.c"), "-o", str(out)]
    subprocess.run(command, env={**os.environ, **llrmbin.cc_environment()}, check=True, capture_output=True)
    return out


def test_at_os_a_byte_ahead_of_a_word_padded_the_data(tmp_path):
    """-Os laid the data down in the module's order: a `char` then a `short` stored 4 bytes where widest first stores 3."""
    source = "extern void report(long);\nchar c = 1;\nshort w = 2;\nint main(void){ report(c + w); return 0; }\n"
    obj = compiled(tmp_path, source, "-c")
    assert [one.size for one in sizes.segments(obj) if one.name == "_DATA"] == [3]


def test_at_os_a_float_after_a_word_sat_where_no_free_alignment_could_reach_it(tmp_path):
    """-Os ordered by the alignment an item must take: a `short` and a `float` both state 2, so the float stayed at offset 2, where
    aligning it to 4 is never free. Ordered by the alignment each takes where free, it starts the data."""
    source = "extern void report(long);\nshort s = 1;\nfloat f = 2.5f;\nint main(void){ report(s + (long)f); return 0; }\n"
    text = compiled(tmp_path, source, "-S").read_text()
    assert text.index("_f label") < text.index("_s label")
