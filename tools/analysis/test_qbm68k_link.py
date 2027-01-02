"""A QB m68k harness that linked libgcc's soft-float members instead of softfloat.s read `x * 2` as -0 and 49 of 136 programs as wrong;
the link is refused when its map names one, and the runtime object goes ahead of the libraries."""

import os
import subprocess

import pytest

import qbm68k_link as link

PULLED = """Archive member included to satisfy reference by file (symbol)

/usr/lib/gcc-cross/m68k-linux-gnu/15/libgcc.a(_double.o)
                              s4.o (__extendsfdf2)
/usr/lib/gcc-cross/m68k-linux-gnu/15/libgcc.a(xfgnulib.o)
                              s4.o (__mulxf3)
/usr/lib/gcc-cross/m68k-linux-gnu/15/libgcc.a(_udivdi3.o)
                              /lib/libc.a (__udivdi3)

Discarded input sections
"""
CLEAN = """Archive member included to satisfy reference by file (symbol)

/usr/lib/gcc-cross/m68k-linux-gnu/15/libgcc.a(_udivdi3.o)
                              /lib/libc.a (__udivdi3)

Discarded input sections
 .text          0x0        0x10 /usr/lib/gcc-cross/m68k-linux-gnu/15/libgcc.a(fpgnulib.o)
"""


def test_a_map_naming_libgcc_soft_float_is_refused():
    assert link.foreign_softfloat(PULLED) == ["_double.o", "xfgnulib.o"]
    with pytest.raises(SystemExit, match="_double.o, xfgnulib.o"):
        link.require_repo_runtime(PULLED)


def test_libgcc_members_that_are_not_soft_float_and_discarded_ones_pass():
    assert link.foreign_softfloat(CLEAN) == []
    link.require_repo_runtime(CLEAN)


def test_the_runtime_object_goes_ahead_of_the_libraries():
    command = link.link_command(["a.o", "b.o"], "rt.o", "x.exe", "x.map")
    assert command.index("rt.o") > command.index("b.o") and command.index("rt.o") < command.index("-lm")


def test_the_repo_has_the_runtime_source():
    assert os.path.exists(link.SOFTFLOAT_S)
