"""Where toolchain/clangbuild.sh keeps the clang tree of a kind (pin, m16, m68k): the one place its name is made."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path


def clang(kind: str, root: Path, env: dict[str, str] | None = None) -> Path:
    """The clang of `root`'s pinned tree of `kind` (`clangbuild.sh --print`), built or not."""
    done = subprocess.run(
        ["sh", str(root / "toolchain/clangbuild.sh"), "--print", kind],
        capture_output=True, text=True, check=True, env={**os.environ, **(env or {})},
    )
    return Path(done.stdout.strip()) / "bin/clang"
