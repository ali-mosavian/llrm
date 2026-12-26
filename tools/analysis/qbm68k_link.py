"""The QB m68k execution harness's link: the repo's `softfloat.s` is the soft-float runtime, never libgcc's.

libgcc's m68k soft-float members (`_double.o`, `_floatex.o`, `fpgnulib.o`, `xfgnulib.o`) are not our `long double` ABI:
a harness that linked them ran QB with `x * 2` as -0 and `(long double) f` as garbage, and 49 of 136 programs differed from
the x86-64 oracle where 0 do with `softfloat.s`.

  qbm68k_link.py map MAP     exit 1 and name the libgcc soft-float members a link map pulled in
"""

import os
import re
import subprocess
import sys

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
SOFTFLOAT_S = os.path.join(REPO, "crates", "target", "llrm-m68k", "runtime", "softfloat.s")
FOREIGN = ("_double.o", "_floatex.o", "fpgnulib.o", "xfgnulib.o")
MEMBER = re.compile(r"libgcc\.a\(([^)]+)\)")


def runtime_object(out):
    """Assemble the repo's runtime into `out`."""
    subprocess.run(["m68k-linux-gnu-as", "-m68020", SOFTFLOAT_S, "-o", out], check=True)
    return out


def link_command(objects, runtime, exe, map_path):
    """The harness link: the runtime ahead of every library, so none of libgcc's soft-float members is needed."""
    return ["m68k-linux-gnu-gcc", "-mcpu=68020", "-msoft-float", "-static", *objects, runtime, "-latomic", "-lm", f"-Wl,-Map={map_path}", "-o", exe]


def foreign_softfloat(map_text):
    """The libgcc soft-float members the link map says were included, in order."""
    included = map_text.split("Discarded input sections")[0]
    return sorted({m for m in MEMBER.findall(included) if m in FOREIGN})


def require_repo_runtime(map_text):
    """A link that pulled in libgcc's soft-float is not a measurement of ours: refuse it."""
    foreign = foreign_softfloat(map_text)
    if foreign:
        sys.exit(f"qbm68k_link: libgcc soft-float members linked ({', '.join(foreign)}): the harness links softfloat.s only")


if __name__ == "__main__" and sys.argv[1:2] == ["map"]:
    require_repo_runtime(open(sys.argv[2]).read())
