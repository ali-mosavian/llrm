"""The tool variables the tools' tests and the root run need (clangs, sysroots), and where the gate finds them.

The landing runner's runner.env carries them; conftest.py scrubs every runner.env key from the tests' environment, so these names are the exception, and the tool-tests stage fills any that
are unset from runner.env itself. Names only are reported: a value is a path on the gate's machine and is never printed.
"""

from __future__ import annotations

import os
import re
from pathlib import Path

TOOL_VARS = ("LLRM_PIN_CLANG", "LLRM_CLANG_M16", "LLRM_CLANG_M68K", "LLRM_CLANG_WASM", "LLRM_ARM64_SYSROOT", "LLRM_ARM64_CLANG", "GCC_M68K", "LLRM_BORLAND_INC", "LLVM_SRC", "LLVM_BUILD")


def runner_env_file(environ=os.environ) -> Path:
    return Path(environ.get("LAND_TMP") or "/tmp/landing") / "runner.env"


def from_runner_env(environ, path: Path | None = None) -> dict[str, str]:
    """`environ` with each unset tool variable read from the `KEY=value` lines of runner.env; a variable already set is kept, and no other key is taken."""
    found = dict(environ)
    path = path or runner_env_file(environ)
    if not path.is_file():
        return found
    for line in path.read_text(errors="replace").splitlines():
        match = re.match(r"^(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)=(.*)$", line.strip())
        if match and match[1] in TOOL_VARS and not found.get(match[1]):
            found[match[1]] = match[2].strip().strip("'\"")
    return found


# The oracle trees a crate's tests/ targets read: variables the machine states in runner.env. An absent one is the gate's environment fault, never a skip.
ORACLE_VARS = {
    "llrm-m68k": ("GCC_M68K",),
    "llrm-dagisel-gen": ("LLVM_SRC", "LLVM_BUILD"),
}


def oracles(environ) -> dict[str, str]:
    """`environ` with the oracle trees the crates' tests read, from runner.env (`from_runner_env`): the machine's layout is stated there and nowhere in the repo."""
    return from_runner_env(environ)


def missing_oracles(environ, package: str) -> list[str]:
    """The oracle variables `package`'s tests/ targets need that `environ` lacks."""
    return [name for name in ORACLE_VARS.get(package, ()) if not environ.get(name)]


def presence(environ) -> str:
    """`tool vars: present A B; missing C` (names only)."""
    have = [name for name in TOOL_VARS if environ.get(name)]
    return f"tool vars: present {' '.join(have) or '-'}; missing {' '.join(name for name in TOOL_VARS if name not in have) or '-'}"


def with_bins_on_path(environ, directory: str | Path | None) -> dict[str, str]:
    """`environ` with the batch's freshly built release bin dir first on PATH, once for the stage: a test that looks for `llrm-cc` finds the batch's, not a missing or stale one."""
    found = dict(environ)
    found["PATH"] = os.pathsep.join(filter(None, [directory and str(directory), found.get("PATH")]))
    return found


if __name__ == "__main__":
    import sys

    if sys.argv[1:] != ["--vars"]:
        raise SystemExit("usage: tool_env.py --vars   (the tool variable names, one line, for shell drivers)")
    print(" ".join(TOOL_VARS))
