"""The compilers an external bar column names: the pin's clang and gcc-15, never what PATH calls `clang` or `gcc`.

PATH's clang was Ubuntu 20.1.8 and its gcc 13.4: every "vs clang" and "vs gcc" gap of the x86_64 size and clock matrices read
against those, not the baselines. A compiler that is not the baseline is an environment fault, never a fallback."""
import functools
import os
import subprocess
import sys

import pin_clang
import tool_default

# The bar compiler: baselines name gcc-15 (15.2); plain `gcc` is the distro's 13.4, which does not inline what 15 does (QB arrays.bas ran 2.6x the cycles).
GCC = os.environ.get("QB_GCC", "gcc-15")
ARM64_GCC = os.environ.get("QB_ARM64_GCC", "aarch64-linux-gnu-gcc-15")
GCC_MAJOR = 15


def version_line(compiler) -> str:
    try:
        done = subprocess.run([str(compiler), "--version"], capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return "does not run"
    return done.stdout.splitlines()[0] if done.stdout else "does not run"


def gcc_major(gcc=GCC):
    try:
        return int(subprocess.run([gcc, "-dumpversion"], capture_output=True, text=True).stdout.split(".")[0])
    except (ValueError, OSError):
        return None


@functools.cache
def gcc() -> str:
    """gcc-15 (`QB_GCC` names another), checked: exits with an environment fault when it is not gcc 15."""
    if gcc_major(GCC) != GCC_MAJOR:
        sys.exit(f"{tool_default.FAULT} QB_GCC: {GCC} is not gcc {GCC_MAJOR} ({version_line(GCC)}); install gcc-{GCC_MAJOR} or set QB_GCC")
    return GCC


@functools.cache
def clang() -> str:
    """The pin's clang (`LLRM_PIN_CLANG`), checked: exits with the reason when it is unset or not the pin's commit."""
    return pin_clang.path()


def stamp() -> str:
    """The `# ` header lines saying which compiler each external column ran: a number reads against a stamp."""
    return f"# clang: {clang()}: {version_line(clang())}\n# gcc: {gcc()}: {version_line(gcc())}\n"
