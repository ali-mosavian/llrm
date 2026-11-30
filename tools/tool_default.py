#!/usr/bin/env python3
"""A tool from toolchain/tool-defaults: its variable, else its executable on PATH.
`tool_default.py NAME` prints the path, or exits 1 with the environment fault; `--hint NAME` prints how to supply it; `--optional NAME` exits 0 for an optional tool."""
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FAULT = "environment fault:"


def entries() -> dict[str, tuple[str | None, bool]]:
    """Each variable's executable (None for `-`) and whether it is optional."""
    table = {}
    for line in (ROOT / "toolchain/tool-defaults").read_text().splitlines():
        if line and not line.startswith("#"):
            name, exe, need = line.split()
            table[name] = (None if exe == "-" else exe, need == "optional")
    return table


def hint(name: str) -> str:
    exe = entries().get(name, (None, False))[0]
    return f"put {exe} on PATH or set {name}" if exe else f"set {name}"


def resolve(name: str) -> str | None:
    """The variable when set, else the executable on PATH."""
    exe = entries().get(name, (None, False))[0]
    return os.environ.get(name) or (shutil.which(exe) if exe else None)


def require(name: str) -> str:
    found = resolve(name)
    if not found:
        sys.exit(f"{FAULT} {name} is not set and the tool is not on PATH; {hint(name)}")
    return found


if __name__ == "__main__":
    if sys.argv[1] == "--hint":
        print(hint(sys.argv[2]))
    elif sys.argv[1] == "--optional":
        sys.exit(0 if entries().get(sys.argv[2], (None, False))[1] else 1)
    else:
        print(require(sys.argv[1]))
