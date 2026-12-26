#!/usr/bin/env python3
"""The pin's clang, from one setting (LLRM_PIN_CLANG, default in
toolchain/tool-defaults), or a patched build of it (`path("m68k")`:
LLRM_CLANG_M68K). Prints its path; its --version goes to stderr.
Refuses any build that is not the pin's commit."""
import os
import subprocess
import sys
from pathlib import Path

import tool_default

ROOT = Path(__file__).resolve().parents[1]


def pin(build: str = "") -> str:
    """The pin's sha12: line 1 of toolchain/clang/pin (TOOLCHAIN_PIN names another file, as toolchain/clangbuild.sh reads it), or the line of the patched `build`."""
    file = Path(os.environ.get("TOOLCHAIN_PIN") or ROOT / "toolchain/clang/pin")
    lines = file.read_text().splitlines()
    line = next(line for line in lines if f"# {build}:" in line) if build else lines[0]
    return line.split()[0][:12]


def path(build: str = "") -> str:
    """The pin's clang (or the patched `build` of it), checked: exits with the reason when it does not run or is not the pin's commit. Its --version line goes to stderr."""
    clang = tool_default.require(f"LLRM_CLANG_{build.upper()}" if build else "LLRM_PIN_CLANG")
    try:
        version = subprocess.run([clang, "--version"], capture_output=True, text=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"pin_clang: {clang} does not run: {error}")
    if pin(build) not in version:
        sys.exit(f"pin_clang: {clang} is not the pin ({pin(build)}): {version.splitlines()[0]}")
    print(version.splitlines()[0], file=sys.stderr)
    return clang


def main():
    print(path())


if __name__ == "__main__":
    main()
