#!/usr/bin/env python3
"""A tool from toolchain/tool-defaults: its variable, else its executable on PATH.
A row ending `target=T` is a clang that must list T in `--print-targets`: one that does not is not that tool.
`tool_default.py NAME` prints the path, or exits 1 with the environment fault; `--hint NAME` prints how to supply it; `--optional NAME` exits 0 for an optional tool."""
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FAULT = "environment fault:"


def entries() -> dict[str, tuple[str | None, bool, str | None]]:
    """Each variable's executable (None for `-`), whether it is optional, and the target its clang must list."""
    table = {}
    for line in (ROOT / "toolchain/tool-defaults").read_text().splitlines():
        if line and not line.startswith("#"):
            name, exe, need, *rest = line.split()
            target = next((word.removeprefix("target=") for word in rest if word.startswith("target=")), None)
            table[name] = (None if exe == "-" else exe, need == "optional", target)
    return table


def hint(name: str) -> str:
    exe, _, target = entries().get(name, (None, False, None))
    how = f"put {exe} on PATH or set {name}" if exe else f"set {name}"
    return f"{how}; it must list {target} in --print-targets" if target else how


def lists(clang: str, target: str) -> bool:
    """Whether `clang --print-targets` registers `target`."""
    try:
        done = subprocess.run([clang, "--print-targets"], capture_output=True, text=True, timeout=30)
    except OSError:
        return False
    return any(line.split()[:1] == [target] for line in done.stdout.splitlines())


def resolve(name: str) -> str | None:
    """The variable when set, else the executable on PATH; a clang that lacks the row's target is no tool."""
    exe, _, target = entries().get(name, (None, False, None))
    found = os.environ.get(name) or (shutil.which(exe) if exe else None)
    return found if found and (target is None or lists(found, target)) else None


def require(name: str) -> str:
    found = resolve(name)
    if not found:
        target = entries().get(name, (None, False, None))[2]
        why = f"it is not set and no clang on PATH lists {target}" if target else "it is not set and the tool is not on PATH"
        sys.exit(f"{FAULT} {name}: {why}; {hint(name)}")
    return found


if __name__ == "__main__":
    if sys.argv[1] == "--hint":
        print(hint(sys.argv[2]))
    elif sys.argv[1] == "--optional":
        sys.exit(0 if entries().get(sys.argv[2], (None, False, None))[1] else 1)
    else:
        print(require(sys.argv[1]))
