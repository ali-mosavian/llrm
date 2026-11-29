#!/usr/bin/env python3
"""A tool's default path from toolchain/tool-defaults: `tools/tool_default.py NAME` prints it, or nothing when NAME has none."""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clangtree  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]


def default(name: str) -> str | None:
    pin = (ROOT / "toolchain/clang/pin").read_text().splitlines()
    for line in (ROOT / "toolchain/tool-defaults").read_text().splitlines():
        key, _, value = line.partition("=")
        if key == name:
            value = value.replace("$HOME", str(Path.home()))
            value = re.sub(r"\{clangbuild:(\w+)\}", lambda found: str(clangtree.clang(found[1], ROOT)), value)
            return re.sub(r"\{pin:(\d+)\}", lambda found: pin[int(found[1]) - 1].split()[0], value)
    return None


if __name__ == "__main__":
    print(default(sys.argv[1]) or "")
